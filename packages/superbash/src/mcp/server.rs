//! MCP server（Streamable HTTP のサービスが包む処理本体）。道具は `superbash-command` 1 つ（設計 6 章）。

use std::fmt::Write as _;
use std::sync::Arc;

use rmcp::ErrorData as McpError;
use rmcp::RoleServer;
use rmcp::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
    ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use serde_json::{Map, Value, json};

use super::apps;
use super::exec::{MAX_BACKGROUND_BYTES, Outcome, ProjectScope, Runner, resolve_timeout};
use crate::config::{Command, PositionalDef, Resolved, resolve, split_seq};
use crate::credential::ScopeId as Scope;

pub const TOOL_NAME: &str = "superbash-command";

#[derive(Clone)]
pub struct SuperbashServer {
    inner: Arc<Inner>,
}

struct Inner {
    /// 実行できる command（toolconfig.json の並び順）
    commands: Vec<Command>,
    runner: Runner,
}

impl SuperbashServer {
    pub fn new(commands: Vec<Command>, runner: Runner) -> Self {
        SuperbashServer {
            inner: Arc::new(Inner { commands, runner }),
        }
    }

    fn tool(&self) -> Tool {
        let schema = json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["execute", "read_background"],
                    "description": "省略時 execute。read_background はこの server が発行した job の出力と状態だけを読む。任意の path は受け取らない"
                },
                "job_id": {"type": "string", "description": "background 起動時に返った id。read_background の時に必須"},
                "offset": {"type": "integer", "minimum": 0, "description": "出力の byte offset。省略時 0。次は next_offset を渡す"},
                "max_bytes": {"type": "integer", "minimum": 1, "maximum": 65536, "description": "読む byte 数の上限。省略時 16384"},
                "name": {
                    "type": "string",
                    "description": "実行する command の名前。サブコマンドは空白で区切った並び（例: \"a b c\"）。呼べるのは葉だけ"
                },
                "args": {
                    "type": "object",
                    "description": "command への引数（JSON の object）。command ごとの in の定義に従う。省略時は {}",
                    "additionalProperties": true
                },
                "timeout": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "foreground の実行の時間の上限（ミリ秒）。省略時は 600000（10 分）。run_in_background の時は使わない（background に上限は無い）"
                },
                "run_in_background": {
                    "type": "boolean",
                    "description": "true なら background で実行する。返された id を action=read_background の job_id に渡して出力と状態を読む"
                }
            },
            "oneOf": [
                {"properties": {"action": {"const": "execute"}}, "required": ["name"]},
                {"properties": {"action": {"const": "read_background"}}, "required": ["action", "job_id"]}
            ]
        });
        let Value::Object(schema) = schema else {
            unreachable!()
        };
        Tool::new(
            TOOL_NAME,
            describe_commands(&self.inner.commands),
            Arc::new(schema),
        )
    }

    fn read_background(&self, args: Map<String, Value>) -> CallToolResult {
        if args
            .keys()
            .any(|key| !matches!(key.as_str(), "action" | "job_id" | "offset" | "max_bytes"))
        {
            return error_result(
                "read_background は action・job_id・offset・max_bytes だけを受け取る（path は不可）",
            );
        }
        let Some(id) = args
            .get("job_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            return error_result("job_id（string）が必要");
        };
        let offset = match args.get("offset") {
            None => 0,
            Some(value) => match value.as_u64() {
                Some(value) => value,
                None => return error_result("offset は 0 以上の整数"),
            },
        };
        let max_bytes = match args.get("max_bytes") {
            None => 16384,
            Some(value) => match value.as_u64() {
                Some(value) if (1..=MAX_BACKGROUND_BYTES as u64).contains(&value) => value as usize,
                _ => return error_result("max_bytes は 1..=65536 の整数"),
            },
        };
        match self.inner.runner.read_background(id, offset, max_bytes) {
            Ok(read) => {
                let data = json!({
                    "id": id,
                    "state": read.status["state"],
                    "exit_code": read.status["exit_code"],
                    "output": read.output,
                    "offset": offset,
                    "next_offset": read.next_offset,
                    "available_bytes": read.available_bytes,
                    "has_more": read.next_offset < read.available_bytes,
                });
                // 出力には秘密が含まれうる。要求した MCP 応答以外には出さない。
                let mut result =
                    CallToolResult::success(vec![ContentBlock::text(data.to_string())]);
                result.structured_content = Some(data);
                result
            }
            Err(_) => error_result(
                "job の読み取り不可。発行元 server・job_id・offset を確認（再起動前の job は対象外）",
            ),
        }
    }

    /// 登録画面の送信（app-only の道具）。入力値は stdin だけで command へ渡し、command の出力は返さない。
    async fn submit(
        &self,
        args: &Map<String, Value>,
        project: &ProjectScope,
        scope: Result<Scope, &'static str>,
    ) -> CallToolResult {
        let plan = match apps::plan_submit(&self.inner.commands, args) {
            Ok(plan) => plan,
            Err(message) => return error_result(&message),
        };
        // `credentialRef` を宣言した登録は、結果を共通の保存へ入れる経路（Issue #96）
        if let Some(credential_ref) = plan.credential_ref.clone() {
            return self
                .submit_credential(&plan, &credential_ref, project, scope)
                .await;
        }
        let run = self
            .inner
            .runner
            .run_scoped_stdin(
                &plan.command,
                &plan.args_json,
                resolve_timeout(None),
                project,
                Some(&plan.stdin),
            )
            .await;
        match run {
            Ok(o) => {
                let ok = !o.timed_out && o.exit_code == Some(0);
                apps::submit_result(ok, json!(o.exit_code), o.timed_out)
            }
            Err(_) => error_result("登録の command を起動できない"),
        }
    }

    /// 登録コマンドを `op: begin` で起こし、`completed` の credentials を共通の保存へ入れる。
    /// 値は結果・誤りの文へ出さない。登録の状態遷移（#47）はここでは扱わない。
    async fn submit_credential(
        &self,
        plan: &apps::Submission,
        credential_ref: &str,
        project: &ProjectScope,
        scope: Result<Scope, &'static str>,
    ) -> CallToolResult {
        fn step(id: &str, status: &str, code: Option<&str>) -> CallToolResult {
            let mut data = json!({ "registrationId": id, "status": status });
            let text = match code {
                Some(c) => {
                    data["code"] = json!(c);
                    format!("登録: {status}（{c}）")
                }
                None => format!("登録: {status}"),
            };
            let mut r = if code.is_some() {
                CallToolResult::error(vec![ContentBlock::text(text)])
            } else {
                CallToolResult::success(vec![ContentBlock::text(text)])
            };
            r.structured_content = Some(data);
            r
        }
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

        let scope = match scope {
            Ok(s) => s,
            Err(code) => return code_result(code, "資格情報の scope を決められない"),
        };
        let Some(manager) = self.inner.runner.credentials().cloned() else {
            return code_result("store_failed", "資格情報の保存が無い");
        };
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let id = format!(
            "reg-{millis}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let mut stdin = json!({
            "op": "begin",
            "input": plan.values,
            "context": { "registrationId": id, "state": null },
        })
        .to_string()
        .into_bytes();
        stdin.push(b'\n');
        let run = self
            .inner
            .runner
            .run_scoped_stdin(
                &plan.command,
                &plan.args_json,
                resolve_timeout(None),
                project,
                Some(&stdin),
            )
            .await;
        let o = match run {
            Ok(o) => o,
            Err(_) => return step(&id, "failed", Some("command_failed")),
        };
        if o.timed_out || o.exit_code != Some(0) {
            return step(&id, "failed", Some("command_failed"));
        }
        let Some((target, credentials)) = completed_step(&o.stdout) else {
            return step(&id, "failed", Some("invalid_step"));
        };
        let target_key = target
            .filter(|t| !t.is_empty())
            .map(|t| crate::credential::normalize_target_key(&t))
            .unwrap_or_else(|| crate::credential::DEFAULT_TARGET_KEY.to_string());
        match manager.put(
            &scope,
            credential_ref,
            &target_key,
            &Value::Object(credentials),
        ) {
            Ok(()) => step(&id, "completed", None),
            Err(e) => step(&id, "failed", Some(e.code())),
        }
    }

    async fn call(
        &self,
        args: Map<String, Value>,
        project: &ProjectScope,
        scope: Result<Scope, &'static str>,
    ) -> CallToolResult {
        match args.get("action") {
            None => {}
            Some(Value::String(action)) if action == "execute" => {}
            Some(Value::String(action)) if action == "read_background" => {
                return self.read_background(args);
            }
            _ => return error_result("action は execute または read_background"),
        }
        let Some(name) = args.get("name").and_then(Value::as_str) else {
            return error_result("name（string）が必要");
        };
        let words = split_seq(name);
        let name = words.join(" ");
        let name = name.as_str();
        let binding = match resolve(&self.inner.commands, &words) {
            Resolved::Leaf { node, .. } => node.target_binding.as_ref(),
            Resolved::Group(g) => {
                return error_result(&format!(
                    "{name} は子を持つ群で、呼べるのは葉だけ。子を指して: [{}]",
                    g.subcommands
                        .iter()
                        .map(|c| c.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            Resolved::NotFound => {
                let mut leaves = Vec::new();
                for c in &self.inner.commands {
                    leaf_sequences(c, "", &mut leaves);
                }
                return error_result(&format!(
                    "実行できない command: {}。実行できる command: [{}]",
                    args.get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim(),
                    leaves.join(", ")
                ));
            }
        };
        let args_json = match args.get("args") {
            None | Some(Value::Null) => "{}".to_string(),
            Some(v @ Value::Object(_)) => v.to_string(),
            Some(_) => return error_result("args は JSON の object"),
        };
        // `targetBinding` のある葉は、起こす前に資格情報を読み、stdin の 1 行の JSON で渡す（Issue #96）。
        // 読めない時は葉を起こさない。argv・env には入れない。
        let stdin: Option<Vec<u8>> = match binding {
            None => None,
            Some(b) => {
                let scope = match scope {
                    Ok(s) => s,
                    Err(code) => return code_result(code, "資格情報の scope を決められない"),
                };
                let target_key = match b.target_arg.as_deref() {
                    None => crate::credential::DEFAULT_TARGET_KEY.to_string(),
                    Some(arg) => match args.get("args").and_then(|a| a.get(arg)) {
                        None | Some(Value::Null) => {
                            crate::credential::DEFAULT_TARGET_KEY.to_string()
                        }
                        Some(Value::String(s)) if !s.is_empty() => {
                            crate::credential::normalize_target_key(s)
                        }
                        Some(_) => {
                            return code_result("invalid_input", "対象の引数は空でない string");
                        }
                    },
                };
                let Some(manager) = self.inner.runner.credentials() else {
                    return code_result("not_registered", "資格情報が登録されていない");
                };
                match manager.get(&scope, &b.credential_ref, &target_key) {
                    Ok(credentials) => {
                        let mut bytes = json!({
                            "credentialRef": b.credential_ref,
                            "credentials": credentials,
                        })
                        .to_string()
                        .into_bytes();
                        bytes.push(b'\n');
                        Some(bytes)
                    }
                    Err(e) => return code_result(e.code(), "資格情報を読めない"),
                }
            }
        };
        let background = args
            .get("run_in_background")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let runner = &self.inner.runner;

        if background {
            return match runner
                .start_background_scoped_stdin(name, &args_json, project, stdin.as_deref())
                .await
            {
                Ok(bg) => {
                    let mut r = CallToolResult::success(vec![ContentBlock::text(format!(
                        "background で起動した。id: {}\n出力: {}\n状態: {}\nMCP で読む: action=read_background, job_id=上記 id（offset は byte 単位）",
                        bg.id,
                        bg.output.display(),
                        bg.status.display()
                    ))]);
                    r.structured_content = Some(json!({
                        "id": bg.id,
                        "output_path": bg.output,
                        "status_path": bg.status,
                    }));
                    r
                }
                Err(e) => error_result(&format!("起動できない: {e:#}")),
            };
        }
        // timeout は foreground の時だけ見る（background の時は検証もしない）
        let timeout = match args.get("timeout") {
            None | Some(Value::Null) => resolve_timeout(None),
            Some(v) => match v.as_u64() {
                Some(ms) => resolve_timeout(Some(ms)),
                None => return error_result("timeout はミリ秒の整数"),
            },
        };
        match runner
            .run_scoped_stdin(name, &args_json, timeout, project, stdin.as_deref())
            .await
        {
            Ok(o) => outcome_result(o),
            Err(e) => error_result(&format!("実行できない: {e:#}")),
        }
    }
}

/// 利用側が project 名を指定する header（HTTP の header 名は小文字で比べる）。
pub const PROJECT_HEADER: &str = "x-superbash-project";

/// request の header から project 名の scope を決める（request ごと。session には覚えない）。
/// HTTP の request で無い時は、header が無い時と同じに扱う。
fn project_scope(context: &RequestContext<RoleServer>) -> ProjectScope {
    let Some(parts) = context.extensions.get::<Parts>() else {
        return ProjectScope::Missing;
    };
    let values: Vec<&[u8]> = parts
        .headers
        .get_all(PROJECT_HEADER)
        .iter()
        .map(|v| v.as_bytes())
        .collect();
    ProjectScope::from_header_values(&values)
}

fn error_result(msg: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(msg)])
}

/// MCP の session の ID を運ぶ header（HTTP の header 名は小文字で比べる）。
const SESSION_HEADER: &str = "mcp-session-id";

/// 資格情報の scope を決める（仕様 5.7）。project の header が正しければ project、
/// 無ければ接続の session。header が不正なら `scope_invalid`、どちらも無ければ `scope_unbound`。
fn credential_scope(
    context: &RequestContext<RoleServer>,
    project: &ProjectScope,
) -> Result<Scope, &'static str> {
    match project {
        ProjectScope::Valid(v) => Ok(Scope::Project(v.to_string())),
        ProjectScope::Missing => context
            .extensions
            .get::<Parts>()
            .and_then(|p| p.headers.get(SESSION_HEADER))
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty())
            .map(|s| Scope::Session(s.to_string()))
            .ok_or("scope_unbound"),
        _ => Err("scope_invalid"),
    }
}

/// 資格情報の経路の誤り。`structuredContent.code` に code だけを入れる（値・path は入れない）。
fn code_result(code: &str, msg: &str) -> CallToolResult {
    let mut r = CallToolResult::error(vec![ContentBlock::text(format!("{msg}（{code}）"))]);
    r.structured_content = Some(json!({ "code": code }));
    r
}

/// 登録コマンドの stdout（1 行の JSON の `completed`）から target と credentials を取り出す。
/// 形が違う時は None（内容は誤りの文へ出さない）。
fn completed_step(stdout: &str) -> Option<(Option<String>, Map<String, Value>)> {
    let mut lines = stdout.lines().filter(|l| !l.trim().is_empty());
    let line = lines.next()?;
    if lines.next().is_some() {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    if v.get("kind")?.as_str()? != "completed" {
        return None;
    }
    let credentials = v.get("credentials")?.as_object()?;
    if credentials.is_empty() {
        return None;
    }
    let target = match v.get("target") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return None,
    };
    Some((target, credentials.clone()))
}

fn outcome_result(o: Outcome) -> CallToolResult {
    let mut text = String::new();
    if !o.stdout.is_empty() {
        let _ = write!(text, "stdout:\n{}", ensure_nl(&o.stdout));
    }
    if !o.stderr.is_empty() {
        let _ = write!(text, "stderr:\n{}", ensure_nl(&o.stderr));
    }
    if o.timed_out {
        text.push_str("時間切れ（時間の上限を超えたので止めた。出力はそれまで）\n");
    } else if let Some(code) = o.exit_code {
        let _ = writeln!(text, "終了 code: {code}");
    }
    let structured = json!({
        "stdout": o.stdout,
        "stderr": o.stderr,
        "exit_code": o.exit_code,
        "timed_out": o.timed_out,
    });
    let mut r = if o.timed_out {
        CallToolResult::error(vec![ContentBlock::text(text)])
    } else {
        CallToolResult::success(vec![ContentBlock::text(text)])
    };
    r.structured_content = Some(structured);
    r
}

fn ensure_nl(s: &str) -> String {
    if s.ends_with('\n') {
        s.to_string()
    } else {
        format!("{s}\n")
    }
}

/// 葉の並びの名前を集める。
fn leaf_sequences(c: &Command, prefix: &str, out: &mut Vec<String>) {
    let seq = if prefix.is_empty() {
        c.name.clone()
    } else {
        format!("{prefix} {}", c.name)
    };
    if c.is_group() {
        for s in &c.subcommands {
            leaf_sequences(s, &seq, out);
        }
    } else {
        out.push(seq);
    }
}

/// 道具の説明。実行できる command を木の形で並べる（設計 6 章）。
/// 葉は name・description・usage・in を全部、out は短く（stdout.format と終了 code の意味だけ）。
pub fn describe_commands(commands: &[Command]) -> String {
    let mut s = String::from(
        r#"superbash-command は command の実行と background job の出力取得を行う単一の MCP ツール。read_background は別ツールではなく、このツールの action に指定する。

実行: action は省略時 execute。name に下記の葉の名前（サブコマンドは空白区切り）、args にその葉の in に従う JSON object を渡す。
background 起動例（<葉の名前> と args は下記の定義に置き換える）: {"action":"execute","name":"<葉の名前>","args":{},"run_in_background":true}
起動応答の structuredContent.id（text にも id として表示）を job_id に使う。起動成功は command の完了・成功を意味しない。
出力取得例（同じ接続先の superbash-command を呼ぶ）: {"action":"read_background","job_id":"<起動応答の id>","offset":0,"max_bytes":16384}
read_background では action・job_id・offset・max_bytes だけを渡す。name・args・run_in_background・timeout・path は渡さない。output_path/status_path を resources/read や任意ファイル読み取りで開く必要はない。
読み取り応答: output は stdout/stderr 混合。state・exit_code は job の状態。offset・next_offset・available_bytes は byte 単位。次回は返った next_offset を offset に渡す（文字数から計算しない）。
has_more=true なら未読分を続けて読む。has_more=false は現時点の未読分が無いだけで、state=running なら完了ではない。必要な途中出力がまだ無ければ、短い間隔を空けて同じ job_id と next_offset で再取得する。分割された行は結合して読む。
終了確認は state が running でなくなり、未読出力も読み切ってから exit_code を確認する。read_background 自体の成功は command の成功を意味しない。
入力待ち・受信待ちの command は、必要な途中出力を取得して相手側の送信などへ進む。command の終了や終了時 JSON を先に待つと進めなくなる場合がある。
job は発行元の同じ稼働中 server だけで読める。別接続先・再起動前の job は対象外。入力定義に action=read_background が無い旧 server では利用できないため、定義を再取得し、対応する接続先を確認する。
出力には token・一時認証 URL などの秘密が含まれうる。必要な操作にだけ使い、利用者向けの報告や別のログに転載しない。
"#,
    );
    if commands.is_empty() {
        s.push_str("\n実行できる command は無い。\n");
        return s;
    }
    s.push_str("\n実行できる command（木の形。呼べるのは葉だけ）:\n");
    for c in commands {
        write_node(&mut s, c, "", 0);
    }
    s
}

fn write_node(s: &mut String, c: &Command, prefix: &str, depth: usize) {
    let seq = if prefix.is_empty() {
        c.name.clone()
    } else {
        format!("{prefix} {}", c.name)
    };
    let ind = " ".repeat(depth * 4);
    let _ = write!(s, "\n{ind}- name: {}", c.name);
    if depth > 0 && !c.is_group() {
        let _ = write!(s, "（呼ぶ name: \"{seq}\"）");
    }
    s.push('\n');
    if let Some(d) = &c.description {
        let _ = writeln!(s, "{ind}  description: {d}");
    }
    if c.is_group() {
        for sub in &c.subcommands {
            write_node(s, sub, &seq, depth + 1);
        }
        return;
    }
    let Some(spec) = &c.spec else { return };
    if let Some(u) = &spec.usage {
        let _ = writeln!(s, "{ind}  usage: {u}");
    }
    let input = &spec.input;
    if input.options.is_empty() && input.positionals.is_empty() {
        let _ = writeln!(s, "{ind}  in: 引数無し（args は {{}}）");
    } else {
        let _ = writeln!(s, "{ind}  in:");
        for (key, o) in input.options.iter() {
            let _ = writeln!(
                s,
                "{ind}    {key} ({:?} option {}){}",
                o.ty,
                o.flag,
                desc_suffix(o.description.as_deref())
            );
        }
        for p in &input.positionals {
            let _ = writeln!(s, "{ind}    {}", positional_line(p));
        }
    }
    if let Some(out) = short_out(spec.out.as_ref()) {
        let _ = writeln!(s, "{ind}  out: {out}");
    }
}

/// out の短い形（stdout.format と終了 code の意味だけ）。
fn short_out(out: Option<&Value>) -> Option<String> {
    let out = out?;
    let mut parts = Vec::new();
    if let Some(f) = out.pointer("/stdout/format").and_then(Value::as_str) {
        parts.push(format!("stdout={f}"));
    }
    if let Some(codes) = out.get("exitCodes").and_then(Value::as_object) {
        // serde_json の preserve_order に依らず、code の辞書順で並べる（従来の並び）
        let mut codes: Vec<(&String, &Value)> = codes.iter().collect();
        codes.sort_by(|a, b| a.0.cmp(b.0));
        let list: Vec<String> = codes
            .iter()
            .map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default()))
            .collect();
        if !list.is_empty() {
            parts.push(format!("exit {}", list.join(", ")));
        }
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}

fn positional_line(p: &PositionalDef) -> String {
    format!(
        "{} ({:?} positional{}){}",
        p.name,
        p.ty,
        if p.optional { ", optional" } else { "" },
        desc_suffix(p.description.as_deref())
    )
}

fn desc_suffix(d: Option<&str>) -> String {
    d.map(|d| format!(": {d}")).unwrap_or_default()
}

impl ServerHandler for SuperbashServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("superbash", env!("CARGO_PKG_VERSION")))
    }

    /// 共通 App（固定 URI）だけを並べる。command ごとの画面は register_tool が返す URI で読む。
    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult::with_all_items(vec![
            Resource::new(apps::REGISTER_URI, "superbash-register")
                .with_description("登録画面を表示する共通 App（MCP Apps）")
                .with_mime_type(apps::APP_MIME),
        ]))
    }

    /// URI だけから HTML を決める（直前の tool call は見ない）。
    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        match apps::read(&self.inner.commands, &request.uri) {
            Some(html) => Ok(ReadResourceResult::new(vec![
                ResourceContents::text(html, request.uri).with_mime_type(apps::APP_MIME),
            ])
            .into()),
            None => Err(McpError::resource_not_found(
                format!("resource が無い: {}", request.uri),
                None,
            )),
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(vec![
            self.tool(),
            apps::tools_list_tool(),
            apps::register_tool(),
            apps::register_submit_tool(),
        ]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let args = request.arguments.unwrap_or_default();
        let name: &str = &request.name;
        if name == apps::REGISTER_SUBMIT {
            let project = project_scope(&context);
            let scope = credential_scope(&context, &project);
            return Ok(self.submit(&args, &project, scope).await.into());
        }
        match name {
            TOOL_NAME => {
                let project = project_scope(&context);
                let scope = credential_scope(&context, &project);
                Ok(self.call(args, &project, scope).await.into())
            }
            apps::TOOLS_LIST => Ok(apps::call_tools_list(&self.inner.commands, &args).into()),
            apps::REGISTER_TOOL => Ok(apps::call_register_tool(&self.inner.commands, &args).into()),
            _ => Err(McpError::invalid_params(
                format!("道具が無い: {}", request.name),
                None,
            )),
        }
    }
}

// ---- 接続単位の toolset 選択（docs/exec-contract.md 6 章。#38） ----

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use axum::http::Uri;
use axum::http::request::Parts;
use rmcp::model::{InitializeRequestParams, InitializeResult};

use crate::prepared::{Prepare, PreparedToolset, REPO_QUERY, ToolsetRef};

/// 準備済みの toolset から `Runner` を作る関数（起動側が渡す。実行の中身は #35）。
/// key ごとに 1 度だけ呼ぶ。
pub type RunnerFactory = Arc<dyn Fn(&Arc<PreparedToolset>) -> anyhow::Result<Runner> + Send + Sync>;

/// query の 1 片の percent-encoding を解く。`+` は文字のまま（空白にしない）。
fn decode(s: &str) -> Result<String, String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes
                .get(i + 1..i + 3)
                .and_then(|h| std::str::from_utf8(h).ok())
                .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            let Some(b) = hex else {
                return Err("接続 URL の query の % の後が 16 進 2 桁で無い".to_string());
            };
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "接続 URL の query が UTF-8 で無い".to_string())
}

/// 接続 URL の検査（契約 1 章）。query は `repo` の 1 つだけで、値は新記法だけ。
/// 誤りの文面に、`repo` 以外の query の名前・値は入れない（秘密が混ざっていても写さない）。
pub fn repo_from_uri(uri: &Uri) -> Result<ToolsetRef, String> {
    let mut pairs = uri
        .query()
        .unwrap_or("")
        .split('&')
        .filter(|p| !p.is_empty());
    let Some(pair) = pairs.next() else {
        return Err(format!(
            "接続 URL に {REPO_QUERY} が無い（例: /mcp?{REPO_QUERY}=owner@repo）"
        ));
    };
    if pairs.next().is_some() {
        return Err(format!("接続 URL の query は {REPO_QUERY} の 1 つだけ"));
    }
    let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
    if decode(name)? != REPO_QUERY {
        return Err(format!("接続 URL の query は {REPO_QUERY} だけを受ける"));
    }
    ToolsetRef::parse(&decode(value)?).map_err(|e| format!("{e:#}"))
}

fn shown(t: &ToolsetRef) -> String {
    match &t.version {
        Some(v) => format!("{}@{}@{v}", t.owner, t.repo),
        None => format!("{}@{}", t.owner, t.repo),
    }
}

#[derive(Default)]
struct Servers {
    /// 解いた指定（成功だけ。失敗は覚えない）
    by_ref: HashMap<ToolsetRef, SuperbashServer>,
    /// key ごとに 1 つ（同じ key は `Runner` と job の名前空間を共有する）
    by_key: HashMap<String, SuperbashServer>,
}

struct Registry {
    prepare: Arc<dyn Prepare>,
    runner: RunnerFactory,
    servers: Mutex<Servers>,
}

impl Registry {
    async fn server_for(&self, target: ToolsetRef) -> Result<SuperbashServer, McpError> {
        let hit = self
            .servers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .by_ref
            .get(&target)
            .cloned();
        if let Some(server) = hit {
            return Ok(server);
        }
        let prepare = self.prepare.clone();
        let t = target.clone();
        // 準備は block する（取得・依存の導入）。同じ key の排他は Prepare の側（契約 4.3）
        let prepared = tokio::task::spawn_blocking(move || prepare.prepare(&t))
            .await
            .map_err(|e| {
                McpError::internal_error(
                    format!("toolset の準備が中断した（{}）: {e}", shown(&target)),
                    None,
                )
            })?
            .map_err(|e| {
                McpError::internal_error(
                    format!("toolset を準備できない（{}）: {e:#}", shown(&target)),
                    None,
                )
            })?;
        let mut servers = self.servers.lock().unwrap_or_else(PoisonError::into_inner);
        let server = match servers.by_key.get(&prepared.key) {
            Some(server) => server.clone(),
            None => {
                let runner = (self.runner)(&prepared).map_err(|e| {
                    McpError::internal_error(
                        format!("toolset を実行に渡せない（{}）: {e:#}", shown(&target)),
                        None,
                    )
                })?;
                let server = SuperbashServer::new(prepared.commands().to_vec(), runner);
                servers.by_key.insert(prepared.key.clone(), server.clone());
                server
            }
        };
        servers.by_ref.insert(target, server.clone());
        Ok(server)
    }
}

/// 接続 URL の `repo` で toolset を選ぶ server。
///
/// 指定は request ごとに URL から解く（session の有無に頼らない）。session がある時は、
/// 最初に使った指定を覚え、別の指定の request を拒む（接続の間のすり替えをさせない）。
#[derive(Clone)]
pub struct ConnectionServer {
    registry: Arc<Registry>,
    /// この session の指定（`initialize` の URL。`initialize` の無い流れでは最初の request の URL）
    pinned: Arc<OnceLock<ToolsetRef>>,
}

impl ConnectionServer {
    pub fn new(prepare: Arc<dyn Prepare>, runner: RunnerFactory) -> Self {
        ConnectionServer {
            registry: Arc::new(Registry {
                prepare,
                runner,
                servers: Mutex::new(Servers::default()),
            }),
            pinned: Arc::default(),
        }
    }

    /// 新しい session 用（準備済みの物は共有し、覚えた指定は持ち越さない）。
    pub fn for_session(&self) -> Self {
        ConnectionServer {
            registry: self.registry.clone(),
            pinned: Arc::default(),
        }
    }

    /// request の URL から指定を解き、この session の指定として覚える（準備はしない）。
    /// 既に覚えた指定と違えば拒む。
    fn pin(&self, context: &RequestContext<RoleServer>) -> Result<ToolsetRef, McpError> {
        let Some(parts) = context.extensions.get::<Parts>() else {
            return Err(McpError::invalid_request(
                "接続 URL を読めない（HTTP の request で無い）",
                None,
            ));
        };
        let target = repo_from_uri(&parts.uri).map_err(|e| McpError::invalid_request(e, None))?;
        let pinned = self.pinned.get_or_init(|| target.clone());
        if *pinned != target {
            return Err(McpError::invalid_request(
                format!(
                    "この session は {} で始まった。別の指定（{}）には使えない（繋ぎ直す）",
                    shown(pinned),
                    shown(&target)
                ),
                None,
            ));
        }
        Ok(target)
    }

    async fn select(
        &self,
        context: &RequestContext<RoleServer>,
    ) -> Result<SuperbashServer, McpError> {
        let target = self.pin(context)?;
        self.registry.server_for(target).await
    }
}

impl ServerHandler for ConnectionServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("superbash", env!("CARGO_PKG_VERSION")))
    }

    /// session の指定を `initialize` の URL で決める（準備は最初の tools/list 等まで行わない）。
    async fn initialize(
        &self,
        request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, McpError> {
        self.pin(&context)?;
        context.peer.set_peer_info(request.clone());
        self.negotiate_initialize(&request)
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let server = self.select(&context).await?;
        server.list_resources(request, context).await
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let server = self.select(&context).await?;
        server.read_resource(request, context).await
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let server = self.select(&context).await?;
        server.list_tools(request, context).await
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let server = self.select(&context).await?;
        server.call_tool(request, context).await
    }
}

#[cfg(test)]
mod connection_tests {
    use super::*;

    fn uri(s: &str) -> Uri {
        s.parse().unwrap()
    }

    #[test]
    fn repo_query_is_read() {
        let t = repo_from_uri(&uri("/mcp?repo=acme@tools")).unwrap();
        assert_eq!(
            (t.owner.as_str(), t.repo.as_str(), t.version),
            ("acme", "tools", None)
        );
        let t = repo_from_uri(&uri("/mcp?repo=acme%40tools%400.1.1")).unwrap();
        assert_eq!(t.version.as_deref(), Some("0.1.1"));
    }

    #[test]
    fn bad_query_is_rejected_without_echoing_other_values() {
        for s in [
            "/mcp",
            "/mcp?",
            "/mcp?repo=",
            "/mcp?repo",
            "/mcp?repo=acme/tools",
            "/mcp?repo=acme@tools&repo=acme@other",
            "/mcp?repo=acme@tools&token=SECRETVALUE",
            "/mcp?token=SECRETVALUE",
            "/mcp?repo=acme%4",
            "/mcp?repo=%ff",
        ] {
            let e = repo_from_uri(&uri(s)).unwrap_err();
            assert!(
                !e.contains("SECRETVALUE") && !e.contains("token"),
                "{s}: {e}"
            );
        }
    }
}
