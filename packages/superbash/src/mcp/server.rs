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
use super::registration::{
    Applied, Job, NewRegistration, Polled, Registry as Registrations, STEP_STDERR_LIMIT,
    STEP_STDOUT_LIMIT, StepError, StoreJob, View, checkpoint_of, code, parse_step,
};
use super::registration_events::Events;
use crate::config::{Command, PositionalDef, Resolved, resolve, split_seq};
use crate::credential::{ScopeId as Scope, is_registered, registration_of, without_registration};

pub const TOOL_NAME: &str = "superbash-command";

#[derive(Clone)]
pub struct SuperbashServer {
    inner: Arc<Inner>,
}

struct Inner {
    /// 実行できる command（toolconfig.json の並び順）
    commands: Vec<Command>,
    runner: Runner,
    /// 登録処理の記録（memory だけ）
    registry: Registrations,
    /// 登録 step 1 回の実行の上限
    step_timeout: std::time::Duration,
}

/// 登録 step 1 回の実行の上限の既定（10 分）。
pub const DEFAULT_STEP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// 登録の道具を呼んだ側。owner は接続、scope_id は資格情報の scope。
struct Caller {
    owner: String,
    scope_id: String,
    /// 要求の接続先 Host（HTTP の要求で無い時は None）。登録開始の時の callback URL の導出にだけ使う（Issue #177）
    host: Option<String>,
}

impl SuperbashServer {
    pub fn new(commands: Vec<Command>, runner: Runner) -> Self {
        SuperbashServer {
            inner: Arc::new(Inner {
                commands,
                runner,
                registry: Registrations::default(),
                step_timeout: DEFAULT_STEP_TIMEOUT,
            }),
        }
    }

    /// callback の route と同じ `Events` を登録の記録へ渡す（Issue #50）。共有の前にだけ効く。
    pub fn with_events(mut self, events: Events) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.registry = Registrations::default().with_events(events);
        }
        self
    }

    /// 登録 step の実行の上限を変える（試験用の内部の入口。公開設定では無い）。共有の前にだけ効く。
    pub fn with_step_timeout(mut self, timeout: std::time::Duration) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.step_timeout = timeout;
        }
        self
    }

    /// 登録処理の期限を変える（`#[cfg(test)]` の内部 fixture。#82 の crate 内試験用）。共有の前にだけ効く。
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn with_registration_ttl(mut self, ttl: std::time::Duration) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.registry = Registrations::new(ttl);
        }
        self
    }

    /// 登録処理の記録が見る clock を進める（`#[cfg(test)]` の内部 fixture。#82 の crate 内試験用）。
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn advance_registration_clock(&self, by: std::time::Duration) {
        self.inner.registry.advance(by);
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

    /// 登録画面の送信（app-only の道具）。初期の送信（uri・values）と追加入力（registrationId・stepId・values）を受ける。
    /// 入力値は stdin だけで登録コマンドへ渡し、登録コマンドの出力は返さない。
    async fn submit(
        &self,
        args: &Map<String, Value>,
        project: &ProjectScope,
        caller: &Caller,
    ) -> CallToolResult {
        let registry = &self.inner.registry;
        if args.contains_key("registrationId") {
            if args
                .keys()
                .any(|k| !matches!(k.as_str(), "registrationId" | "stepId" | "values"))
            {
                return code_result(code::INVALID_INPUT);
            }
            let (Some(id), Some(step_id), Some(Value::Object(values))) = (
                args.get("registrationId").and_then(Value::as_str),
                args.get("stepId").and_then(Value::as_str),
                args.get("values"),
            ) else {
                return code_result(code::INVALID_INPUT);
            };
            return match registry.resume_input(id, &caller.owner, step_id, values) {
                Ok(job) => self.run_step(job, project).await,
                Err(code) => code_result(code),
            };
        }
        let plan = match apps::plan_submit(&self.inner.commands, args) {
            Ok(plan) => plan,
            // 仮: credentialRef を宣言した command の無い toolset では、従来の形（文だけ。structuredContent 無し）で断る
            // （既存の試験 tests/apps.rs と #82 の assert_refused の両立。仕様の確認が要る）。
            Err(message) if !apps::has_credential_ref(&self.inner.commands) => {
                return error_result(&message);
            }
            Err(message) => return rejected(code::INVALID_INPUT, &message),
        };
        if let Some(credential_ref) = plan.credential_ref.clone() {
            // 仕様 6.4 規則 2（Issue #194）: 葉を起こす前に既存の record を読み、`registration` だけを渡す。
            // record 無し以外の読取りの失敗は、登録の開始を失敗にする（葉を起こさない）。
            let existing = match self.existing_registration(&caller.scope_id, &plan.top_command) {
                Ok(existing) => existing,
                Err(code) => return code_result(code),
            };
            let new = NewRegistration {
                owner: caller.owner.clone(),
                scope_id: caller.scope_id.clone(),
                command: plan.command,
                top_command: plan.top_command,
                credential_ref,
                auto_submit_origin: plan.auto_submit_origin,
                input: plan.input,
                // 直接 HTTP の時だけ、登録開始の要求の接続先 Host から作る（Issue #177）。作れない時は None のまま。
                callback_url: registry.events().direct_port().and_then(|port| {
                    caller
                        .host
                        .as_deref()
                        .and_then(|host| super::http::host_callback_url(host, port))
                }),
            };
            return match registry.create_with_existing(new, existing) {
                Ok(job) => self.run_step(job, project).await,
                Err(_) => code_result(code::REGISTRATION_FAILED),
            };
        }
        // credentialRef の宣言が無い画面は、従来の送信（成否だけを返す）のまま。
        self.submit_plain(&plan, project).await
    }

    /// 登録の開始で葉へ渡す、既存の record の最上位の `registration`（Issue #194、仕様 6.4 規則 2）。
    /// record 無し・`registration` の無い旧 record は None（現行の `begin`）。token 等の他の欄は返さない。
    /// record 無し以外の読取りの失敗（壊れた file 等）は誤りの code を返す。
    /// 保存の実体・接続元キーが無い時は None のまま進める（保存の段で従来どおり `store_failed` になる）。
    fn existing_registration(
        &self,
        scope_id: &str,
        top_command: &str,
    ) -> Result<Option<Value>, &'static str> {
        let (Some(manager), Some(name)) = (
            self.inner.runner.credentials(),
            scope_id.strip_prefix("project:"),
        ) else {
            return Ok(None);
        };
        match manager.get(&Scope::Project(name.to_string()), top_command) {
            Ok(record) => Ok(registration_of(&record)),
            Err(crate::credential::CredentialError::NotRegistered) => Ok(None),
            Err(e) => Err(e.code()),
        }
    }

    /// 接続元キー（header）が無い接続からの `register_submit`。
    /// 登録処理（追加入力の再送・credentialRef を宣言した画面）は `scope_unbound` で断る。
    /// credentialRef を宣言しない画面の従来の送信は、接続元キーを使わないので通す。
    async fn submit_unbound(
        &self,
        args: &Map<String, Value>,
        project: &ProjectScope,
    ) -> CallToolResult {
        if args.contains_key("registrationId") {
            return code_result(code::SCOPE_UNBOUND);
        }
        match apps::plan_submit(&self.inner.commands, args) {
            Ok(plan) if plan.credential_ref.is_none() => self.submit_plain(&plan, project).await,
            Err(message) if !apps::has_credential_ref(&self.inner.commands) => {
                error_result(&message)
            }
            _ => code_result(code::SCOPE_UNBOUND),
        }
    }

    /// 従来の送信（credentialRef の宣言が無い画面）。成否と終了 code だけを返す。
    async fn submit_plain(
        &self,
        plan: &apps::Submission,
        project: &ProjectScope,
    ) -> CallToolResult {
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

    /// 登録コマンドを 1 回起こし、結果を記録へ反映する。出力は返さない。
    async fn run_step(&self, job: Job, project: &ProjectScope) -> CallToolResult {
        let registry = &self.inner.registry;
        let args_json = apps::submit_args_json(&self.inner.commands, &job.command);
        let run = self
            .inner
            .runner
            .run_registration_bounded(
                &job.command,
                &args_json,
                self.inner.step_timeout,
                project,
                &job.stdin(),
                STEP_STDOUT_LIMIT,
                STEP_STDERR_LIMIT,
            )
            .await;
        let step = match run {
            // 途中保存の値が在れば、次の段を記録・画面へ出す前に保存する。失敗は登録失敗（Issue #230）。
            Ok(outcome) => parse_step(&outcome).and_then(|step| {
                if let Some(registration) = checkpoint_of(&outcome)? {
                    self.checkpoint(&job, &registration)?;
                }
                Ok(step)
            }),
            Err(_) => Err(StepError::ExitCode),
        };
        match registry.apply(&job.registration_id, step) {
            Applied::View(view) => view_result(&view),
            Applied::Gone => code_result(code::NOT_FOUND),
            Applied::Store(store) => {
                let failure = self.store(&store).err();
                match registry.finish_store(&store.registration_id, failure) {
                    Some(view) => view_result(&view),
                    None => code_result(code::NOT_FOUND),
                }
            }
        }
    }

    /// 登録の途中の、登録専用の値だけの保存（Issue #230）。token 等の他の欄は変えない。
    /// 走行中に取り消されていても保存する（provider の側に作った物を、次の登録で使い続けるため）。
    fn checkpoint(&self, job: &Job, registration: &Value) -> Result<(), StepError> {
        let (Some(manager), Some(name)) = (
            self.inner.runner.credentials(),
            job.scope_id.strip_prefix("project:"),
        ) else {
            return Err(StepError::Checkpoint);
        };
        if self
            .inner
            .registry
            .checkpoint_holds_secret(&job.registration_id, registration)
        {
            return Err(StepError::Checkpoint);
        }
        manager
            .put_registration(
                &Scope::Project(name.to_string()),
                &job.top_command,
                registration,
            )
            .map_err(|_| StepError::Checkpoint)
    }

    /// `completed` の target を確かめて保存する。保存は 1 回だけ、ここからだけ呼ぶ。
    fn store(&self, job: &StoreJob) -> Result<(), &'static str> {
        // 仮: 初期入力の `target` と応答の target が違えば登録失敗（照合する欄の決め方は仕様の確認が要る）。
        let mismatch = job
            .input
            .get("target")
            .and_then(Value::as_str)
            .is_some_and(|want| want != job.target);
        if mismatch {
            return Err(code::REGISTRATION_FAILED);
        }
        // 保存の実体は server の共通の CredentialManager（#96）。scope は登録の開始の時に決めた物を使う。
        let Some(manager) = self.inner.runner.credentials() else {
            return Err(code::STORE_FAILED);
        };
        // 保存の軸は接続元キーと、登録を宣言した要素の最上位 command 名だけ（ADR 0001）。
        // `completed.target` は保存キーに使わない。MCP セッションは scope にしない。
        let Some(name) = job.scope_id.strip_prefix("project:") else {
            return Err(code::STORE_FAILED);
        };
        let scope = Scope::Project(name.to_string());
        manager
            .put(
                &scope,
                &job.top_command,
                &Value::Object(job.credentials.clone()),
            )
            .map_err(|e| e.code())
    }

    /// `register_status`。poll の時刻に達していれば登録コマンドを起こす。
    async fn status(
        &self,
        args: &Map<String, Value>,
        project: &ProjectScope,
        caller: &Caller,
    ) -> CallToolResult {
        let Some(id) = only_registration_id(args) else {
            return code_result(code::INVALID_INPUT);
        };
        match self.inner.registry.poll(id, &caller.owner) {
            Ok(Polled::View(view)) => view_result(&view),
            Ok(Polled::Job(job)) => self.run_step(job, project).await,
            Err(code) => code_result(code),
        }
    }

    /// `register_cancel`。
    fn cancel(&self, args: &Map<String, Value>, caller: &Caller) -> CallToolResult {
        let Some(id) = only_registration_id(args) else {
            return code_result(code::INVALID_INPUT);
        };
        match self.inner.registry.cancel(id, &caller.owner) {
            Ok(view) => view_result(&view),
            Err(code) => code_result(code),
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
        let (binding, top_name) = match resolve(&self.inner.commands, &words) {
            Resolved::Leaf { top, node, .. } => (node.target_binding.as_ref(), top.name.as_str()),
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
                    Err(code) => return credential_error(code, "資格情報の scope を決められない"),
                };
                let Some(manager) = self.inner.runner.credentials() else {
                    return credential_error("not_registered", "資格情報が登録されていない");
                };
                // 保存の軸は接続元キーと最上位 command 名だけ（ADR 0001）。実行引数は使わない。
                match manager.get(&scope, top_name) {
                    Ok(credentials) if !is_registered(&credentials) => {
                        return credential_error("not_registered", "資格情報が登録されていない");
                    }
                    Ok(credentials) => {
                        let mut bytes = json!({
                            "credentialRef": b.credential_ref,
                            // 登録専用の欄（最上位の `registration`）は通常の実行の葉へ渡さない（Issue #194、仕様 6.4 規則 1）。
                            "credentials": without_registration(credentials),
                        })
                        .to_string()
                        .into_bytes();
                        bytes.push(b'\n');
                        Some(bytes)
                    }
                    Err(e) => return credential_error(e.code(), "資格情報を読めない"),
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

/// 登録の道具を呼んだ側を決める。header が型に合わなければ `scope_invalid`、
/// header が無ければ `scope_unbound`（MCP セッションの有無に依らない。ADR 0001）。
/// owner は登録状態の相関に使う接続（MCP セッション。無ければ scope）で、保存の scope には使わない。
fn caller(
    context: &RequestContext<RoleServer>,
    project: &ProjectScope,
) -> Result<Caller, &'static str> {
    let session = context
        .extensions
        .get::<Parts>()
        .and_then(|parts| parts.headers.get("mcp-session-id"))
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let scope_id = match project {
        ProjectScope::Invalid => return Err(code::SCOPE_INVALID),
        ProjectScope::Valid(name) => format!("project:{name}"),
        // 接続元キーは接続の時に指定する header だけ（ADR 0001）。MCP セッションへは落とさない。
        ProjectScope::Missing => return Err(code::SCOPE_UNBOUND),
    };
    let owner = session.unwrap_or_else(|| scope_id.clone());
    let host = context.extensions.get::<Parts>().and_then(request_host);
    Ok(Caller {
        owner,
        scope_id,
        host,
    })
}

/// 要求の接続先 Host。Host header（1 個だけの時）を使い、無ければ URI の authority（rmcp の Host の確かめと同じ順）。
/// `Forwarded`・`X-Forwarded-*` は読まない。Host header が複数・読めない時は None。
fn request_host(parts: &Parts) -> Option<String> {
    let mut hosts = parts.headers.get_all(axum::http::header::HOST).iter();
    match (hosts.next(), hosts.next()) {
        (Some(host), None) => host.to_str().ok().map(str::to_string),
        (None, _) => parts.uri.authority().map(|a| a.as_str().to_string()),
        _ => None,
    }
}

fn only_registration_id(args: &Map<String, Value>) -> Option<&str> {
    if args.len() != 1 {
        return None;
    }
    args.get("registrationId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
}

/// 登録処理の状態の結果。秘密を持たない `View` だけから作る。
fn view_result(view: &View) -> CallToolResult {
    let mut result = CallToolResult::success(vec![ContentBlock::text(view.status.as_str())]);
    let mut body = view.to_json();
    if let (Some(step_id), Value::Object(m)) = (&view.step_id, &mut body) {
        // 入力待ちの結果は {registrationId, status, stepId, uri}（P-HK-39）。
        // 画面定義は結果へ載せず、URI の HTML（resources/read）で渡す。
        m.remove("screen");
        m.insert("uri".into(), json!(apps::step_uri(step_id)));
    }
    result.structured_content = Some(body);
    result
}

/// 断る時の結果。固定 code だけを返す。
fn code_result(code: &'static str) -> CallToolResult {
    rejected(code, "")
}

fn rejected(code: &'static str, detail: &str) -> CallToolResult {
    let text = if detail.is_empty() {
        code.to_string()
    } else {
        format!("{code}: {detail}")
    };
    let mut result = CallToolResult::error(vec![ContentBlock::text(text)]);
    result.structured_content = Some(json!({ "code": code }));
    result
}

/// 資格情報の scope を決める（ADR 0001）。接続元キーは project の header だけ。
/// header が無ければ `scope_unbound`、不正なら `scope_invalid`。MCP の session の ID へは落とさない。
fn credential_scope(project: &ProjectScope) -> Result<Scope, &'static str> {
    match project {
        ProjectScope::Valid(v) => Ok(Scope::Project(v.to_string())),
        ProjectScope::Missing => Err("scope_unbound"),
        _ => Err("scope_invalid"),
    }
}

/// 実行の時の資格情報の受渡し（#96）の誤り。`structuredContent.code` に code だけを入れる（値・path は入れない）。
fn credential_error(code: &str, msg: &str) -> CallToolResult {
    let mut r = CallToolResult::error(vec![ContentBlock::text(format!("{msg}（{code}）"))]);
    r.structured_content = Some(json!({ "code": code }));
    r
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
            apps::register_resource(),
            Resource::new(apps::SETTINGS_URI, "superbash-settings")
                .with_description("設定メニュー（コマンド一覧）を表示する App（MCP Apps）")
                .with_mime_type(apps::APP_MIME),
        ]))
    }

    /// URI だけから HTML を決める（直前の tool call は見ない）。
    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        // 追加入力の画面は、入力待ちの stepId を開始した接続が読む時だけ返す（他は知らない URI と同じ扱い）。
        let step_html = apps::step_of(&request.uri).and_then(|step_id| {
            let project = project_scope(&context);
            let caller = caller(&context, &project).ok()?;
            let screen = self.inner.registry.step_screen(&step_id, &caller.owner)?;
            Some(apps::step_html(&screen))
        });
        match step_html.or_else(|| apps::read(&self.inner.commands, &request.uri)) {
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
        let mut tools = vec![
            self.tool(),
            apps::tools_list_tool(),
            apps::register_tool(),
            apps::register_submit_tool(),
            // 設定メニューを開く入口（Issue #219）
            apps::open_settings_tool(),
        ];
        // 仮: 登録処理の道具は、credentialRef を宣言した command がある toolset の時だけ出す
        // （基点の 4 つだけを見る既存の試験と T-49 の両立。仕様の確認が要る）。
        if apps::has_credential_ref(&self.inner.commands) {
            tools.push(apps::register_status_tool());
            tools.push(apps::register_cancel_tool());
        }
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let args = request.arguments.unwrap_or_default();
        let name: &str = &request.name;
        if matches!(
            name,
            apps::REGISTER_SUBMIT | apps::REGISTER_STATUS | apps::REGISTER_CANCEL
        ) {
            let project = project_scope(&context);
            let caller = match caller(&context, &project) {
                Ok(caller) => caller,
                // header が無い時も、接続元キーを使わない従来の送信だけは通す（登録処理は中で scope_unbound）。
                Err(c) if c == code::SCOPE_UNBOUND && name == apps::REGISTER_SUBMIT => {
                    return Ok(self.submit_unbound(&args, &project).await.into());
                }
                Err(code) => return Ok(code_result(code).into()),
            };
            let result = match name {
                apps::REGISTER_SUBMIT => self.submit(&args, &project, &caller).await,
                apps::REGISTER_STATUS => self.status(&args, &project, &caller).await,
                _ => self.cancel(&args, &caller),
            };
            return Ok(result.into());
        }
        match name {
            TOOL_NAME => {
                let project = project_scope(&context);
                let scope = credential_scope(&project);
                Ok(self.call(args, &project, scope).await.into())
            }
            apps::TOOLS_LIST => Ok(apps::call_tools_list(&self.inner.commands, &args).into()),
            apps::REGISTER_TOOL => Ok(apps::call_register_tool(&self.inner.commands, &args).into()),
            // 設定メニュー（Issue #219）: 一覧に、接続元キーの資格情報の登録状態を加える。読むだけで、登録・実行はしない
            apps::OPEN_SETTINGS => {
                let project = match project_scope(&context) {
                    ProjectScope::Valid(name) => Some(name.to_string()),
                    _ => None,
                };
                Ok(apps::call_open_settings(
                    &self.inner.commands,
                    &args,
                    self.inner.runner.credentials().map(|manager| &**manager),
                    project.as_deref(),
                )
                .into())
            }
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
    /// 外部認可イベントの相関（全 toolset で 1 つ。callback の route と同じ物）
    events: Events,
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
                let server = SuperbashServer::new(prepared.commands().to_vec(), runner)
                    .with_events(self.events.clone());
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
                events: Events::new(None),
            }),
            pinned: Arc::default(),
        }
    }

    /// 外部認可イベントの相関を差し替える（`Bound::with_events` と同じ物を渡す。Issue #50）。
    /// 共有の前にだけ効く。既定は callback URL 無し（callback を待つ登録は失敗に成る）。
    pub fn with_events(mut self, events: Events) -> Self {
        if let Some(registry) = Arc::get_mut(&mut self.registry) {
            registry.events = events;
        }
        self
    }

    pub fn events(&self) -> &Events {
        &self.registry.events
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

/// #82 の独立試験のうち、crate の内側でしか観測できない物（put の回数など）。本体は #82 が書く。
#[cfg(test)]
#[path = "register_v12_internal_tests.rs"]
mod register_v12_internal_tests;

/// #95 の独立試験のうち、crate の内側でしか組めない物（同じ `Events` の共有と callback URL の明示注入）。
#[cfg(test)]
#[path = "registration_events_internal_tests.rs"]
mod registration_events_internal_tests;

/// #95 の期限の独立試験（T-22・T-25・T-26。試験用の clock と期限の内部 fixture）。
#[cfg(test)]
#[path = "registration_expiry_internal_tests.rs"]
mod registration_expiry_internal_tests;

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
