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
use super::exec::{MAX_BACKGROUND_BYTES, Outcome, Runner, resolve_timeout};
use crate::config::{Command, PositionalDef, Resolved, resolve, split_seq};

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

    async fn call(&self, args: Map<String, Value>) -> CallToolResult {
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
        match resolve(&self.inner.commands, &words) {
            Resolved::Leaf { .. } => {}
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
        }
        let args_json = match args.get("args") {
            None | Some(Value::Null) => "{}".to_string(),
            Some(v @ Value::Object(_)) => v.to_string(),
            Some(_) => return error_result("args は JSON の object"),
        };
        let background = args
            .get("run_in_background")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let runner = &self.inner.runner;

        if background {
            return match runner.start_background(name, &args_json).await {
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
        match runner.run(name, &args_json, timeout).await {
            Ok(o) => outcome_result(o),
            Err(e) => error_result(&format!("実行できない: {e:#}")),
        }
    }
}

fn error_result(msg: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(msg)])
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
        ]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let args = request.arguments.unwrap_or_default();
        let name: &str = &request.name;
        match name {
            TOOL_NAME => Ok(self.call(args).await.into()),
            apps::TOOLS_LIST => Ok(apps::call_tools_list(&self.inner.commands, &args).into()),
            apps::REGISTER_TOOL => Ok(apps::call_register_tool(&self.inner.commands, &args).into()),
            _ => Err(McpError::invalid_params(
                format!("道具が無い: {}", request.name),
                None,
            )),
        }
    }
}
