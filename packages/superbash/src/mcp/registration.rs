//! 登録処理の記録と、登録 step の応答の検査（資格情報 I/F 5.2・5.4・5.5）。
//!
//! - 記録は memory だけに置く（file へ書かない）。server の再起動で消える。
//! - `context`・state・`credentials` は、ここから UI・log へ出さない。`View` は秘密を持たない。
//! - 登録コマンドの起動と `put` は呼び出し側（server）が行う。ここは状態と検査だけを持つ。

use std::collections::HashMap;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::mcp::exec::BoundedOutcome;
use crate::mcp::registration_events::{
    CALLBACK_PATH, Due, Event, EventError, Events, FORM_PATH_PREFIX, MAX_POST_FIELDS_BYTES, Next,
    PostForm, Wait,
};

/// 登録 step の stdout の JSON 全体の上限（改行を含む）。
pub const STEP_STDOUT_LIMIT: usize = 65536;
/// 登録 step の stderr の上限。超えたら登録失敗。本文は露出しない。
pub const STEP_STDERR_LIMIT: usize = 65536;
/// `context` の UTF-8 の JSON 直列化の上限。
pub const CONTEXT_LIMIT: usize = 32768;
/// 登録処理の期限の既定。
pub const DEFAULT_TTL: Duration = Duration::from_secs(10 * 60);
/// `retryAfterMs` の範囲。承認済みの 1〜30 秒（Board 指示 bb-aydt8q）。
pub const RETRY_AFTER_MIN_MS: u64 = 1_000;
pub const RETRY_AFTER_MAX_MS: u64 = 30_000;
/// 画面の欄の数の上限（実装の仮の値）。
const MAX_FIELDS: usize = 64;
const MAX_URL_LEN: usize = 8192;

/// 結果の固定 code（仕様 5.10 の名前）。
pub mod code {
    pub const INVALID_INPUT: &str = "invalid_input";
    pub const NOT_FOUND: &str = "not_found";
    pub const REGISTRATION_FAILED: &str = "registration_failed";
    pub const SCOPE_INVALID: &str = "scope_invalid";
    pub const SCOPE_UNBOUND: &str = "scope_unbound";
    pub const NOT_REGISTERED: &str = "not_registered";
    pub const STORE_FAILED: &str = "store_failed";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Waiting,
    InputRequired,
    Completed,
    Failed,
    Cancelled,
    Expired,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Waiting => "waiting",
            Status::InputRequired => "input_required",
            Status::Completed => "completed",
            Status::Failed => "failed",
            Status::Cancelled => "cancelled",
            Status::Expired => "expired",
        }
    }

    pub fn is_terminal(self) -> bool {
        !matches!(self, Status::Waiting | Status::InputRequired)
    }
}

// ---- 画面定義 ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Select,
    Multiselect,
    Password,
}

impl FieldKind {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "text" => Some(FieldKind::Text),
            "select" => Some(FieldKind::Select),
            "multiselect" => Some(FieldKind::Multiselect),
            "password" => Some(FieldKind::Password),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FieldKind::Text => "text",
            FieldKind::Select => "select",
            FieldKind::Multiselect => "multiselect",
            FieldKind::Password => "password",
        }
    }
}

/// 選択の欄の表示の形（Issue #230）。宣言が無い時は、共通 App の既定の選択欄。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldDisplay {
    /// 候補を常に並べて出す（`select` は 1 つだけ、`multiselect` は複数を選べる）
    List,
}

impl FieldDisplay {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "list" => Some(FieldDisplay::List),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FieldDisplay::List => "list",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputField {
    pub name: String,
    pub label: String,
    pub kind: FieldKind,
    pub required: bool,
    /// (value, label)。`select`・`multiselect` だけが持つ。
    pub options: Vec<(String, String)>,
    /// `select`・`multiselect` だけが持てる。
    pub display: Option<FieldDisplay>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub title: String,
    pub fields: Vec<InputField>,
    /// 送信の button の文字（Issue #230）。無い時は共通 App の既定。
    pub submit_label: Option<String>,
}

impl Screen {
    pub fn to_json(&self) -> Value {
        let fields: Vec<Value> = self
            .fields
            .iter()
            .map(|f| {
                let mut m = Map::new();
                m.insert("name".into(), json!(f.name));
                m.insert("label".into(), json!(f.label));
                m.insert("type".into(), json!(f.kind.as_str()));
                m.insert("required".into(), json!(f.required));
                if matches!(f.kind, FieldKind::Select | FieldKind::Multiselect) {
                    let options: Vec<Value> = f
                        .options
                        .iter()
                        .map(|(value, label)| json!({ "value": value, "label": label }))
                        .collect();
                    m.insert("options".into(), Value::Array(options));
                }
                if let Some(display) = f.display {
                    m.insert("display".into(), json!(display.as_str()));
                }
                Value::Object(m)
            })
            .collect();
        let mut screen = json!({ "title": self.title, "fields": fields });
        if let Some(label) = &self.submit_label {
            screen["submitLabel"] = json!(label);
        }
        screen
    }
}

fn parse_screen(v: &Value) -> Option<Screen> {
    let o = v.as_object()?;
    let title = o.get("title")?.as_str()?.to_string();
    let submit_label = match o.get("submitLabel") {
        None => None,
        Some(v) => Some(v.as_str().filter(|s| !s.trim().is_empty())?.to_string()),
    };
    let list = o.get("fields")?.as_array()?;
    if list.len() > MAX_FIELDS {
        return None;
    }
    let mut fields: Vec<InputField> = Vec::with_capacity(list.len());
    for item in list {
        let f = item.as_object()?;
        let name = f.get("name")?.as_str()?.to_string();
        if name.is_empty() || fields.iter().any(|x| x.name == name) {
            return None;
        }
        let label = f.get("label")?.as_str()?.to_string();
        let kind = FieldKind::parse(f.get("type")?.as_str()?)?;
        let required = match f.get("required") {
            None => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return None,
        };
        let mut options = Vec::new();
        match f.get("options") {
            None => {}
            Some(Value::Array(items)) => {
                for opt in items {
                    let opt = opt.as_object()?;
                    let value = opt.get("value")?.as_str()?.to_string();
                    let label = opt.get("label")?.as_str()?.to_string();
                    if options.iter().any(|(v, _): &(String, String)| *v == value) {
                        return None;
                    }
                    options.push((value, label));
                }
            }
            Some(_) => return None,
        }
        let choice = matches!(kind, FieldKind::Select | FieldKind::Multiselect);
        if choice == options.is_empty() {
            // 選択の欄は候補が要る。選択で無い欄は候補を持てない。
            return None;
        }
        let display = match f.get("display") {
            None => None,
            // 選択で無い欄は表示の形を持てない。
            Some(_) if !choice => return None,
            Some(v) => Some(FieldDisplay::parse(v.as_str()?)?),
        };
        fields.push(InputField {
            name,
            label,
            kind,
            required,
            options,
            display,
        });
    }
    Some(Screen {
        title,
        fields,
        submit_label,
    })
}

/// 追加入力の値を画面定義で検査する。欄に無い key、型の違い、候補に無い値、必須の欠けは拒否。
pub fn validate_values(screen: &Screen, values: &Map<String, Value>) -> Option<Map<String, Value>> {
    if values
        .keys()
        .any(|k| !screen.fields.iter().any(|f| f.name == *k))
    {
        return None;
    }
    let mut out = Map::new();
    for f in &screen.fields {
        let Some(v) = values.get(&f.name) else {
            if f.required {
                return None;
            }
            continue;
        };
        match f.kind {
            FieldKind::Text | FieldKind::Password => {
                let s = v.as_str()?;
                if f.required && s.is_empty() {
                    return None;
                }
            }
            FieldKind::Select => {
                let s = v.as_str()?;
                if s.is_empty() && !f.required {
                    continue;
                }
                if !f.options.iter().any(|(value, _)| value == s) {
                    return None;
                }
            }
            FieldKind::Multiselect => {
                let items = v.as_array()?;
                let mut seen: Vec<&str> = Vec::new();
                for item in items {
                    let s = item.as_str()?;
                    if seen.contains(&s) || !f.options.iter().any(|(value, _)| value == s) {
                        return None;
                    }
                    seen.push(s);
                }
                if f.required && seen.is_empty() {
                    return None;
                }
            }
        }
        out.insert(f.name.clone(), v.clone());
    }
    Some(out)
}

/// `credentials` の中に、`password` 型で受けた値と同じ文字列があるか（通常の欄の値との一致は見ない）。
fn holds_secret(credentials: &Map<String, Value>, secrets: &[String]) -> bool {
    fn any(v: &Value, secrets: &[String]) -> bool {
        match v {
            Value::String(s) => secrets.iter().any(|x| x == s),
            Value::Array(a) => a.iter().any(|x| any(x, secrets)),
            Value::Object(m) => m.values().any(|x| any(x, secrets)),
            _ => false,
        }
    }
    !secrets.is_empty() && credentials.values().any(|v| any(v, secrets))
}

// ---- step の応答 ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepWait {
    Callback,
    Poll { retry_after_ms: u64 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Input {
        screen: Screen,
        context: Value,
    },
    Interaction {
        url: String,
        wait: StepWait,
        context: Value,
        /// 中継する form の名前と値。無い時は None（従来の open action）。
        post: Option<Vec<(String, String)>>,
        /// 中継する form を自動で送ってよいという葉の宣言（ADR 0008）。`post` が無い時は常に false。
        auto_submit: bool,
    },
    Pending {
        retry_after_ms: u64,
        context: Value,
    },
    Completed {
        target: String,
        credentials: Map<String, Value>,
    },
    /// 個別コマンドの `reason` は持たない（画面・model・log へ出さない）。
    Failed,
}

/// 応答の検査の誤り。秘密を含まない分類だけ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    TimedOut,
    StdoutExceeded,
    StderrExceeded,
    ExitCode,
    NotOneLineJson,
    Kind,
    Shape,
    Screen,
    Url,
    Credentials,
    RetryAfter,
    ContextTooLarge,
    /// `post` の形・件数・合計・待ち方・`https` 以外。値は持たない。
    Post,
    /// 途中保存の `registration` の形・置き場所、または保存の失敗。値は持たない。
    Checkpoint,
}

/// `post.fields`。無い時は None。在る時は object で、値は全部文字列、名前は空でない。
fn take_post(
    o: &Map<String, Value>,
    url: &str,
    wait: StepWait,
) -> Result<Option<Vec<(String, String)>>, StepError> {
    let Some(post) = o.get("post") else {
        return Ok(None);
    };
    let Some(post) = post.as_object() else {
        return Err(StepError::Post);
    };
    if post.len() != 1 || !post.contains_key("fields") {
        return Err(StepError::Post);
    }
    let Some(fields) = post.get("fields").and_then(Value::as_object) else {
        return Err(StepError::Post);
    };
    if fields.len() > MAX_FIELDS {
        return Err(StepError::Post);
    }
    if !matches!(wait, StepWait::Callback) || !url.starts_with("https://") {
        return Err(StepError::Post);
    }
    let mut out = Vec::with_capacity(fields.len());
    let mut bytes = 0usize;
    for (name, value) in fields {
        if name.is_empty() {
            return Err(StepError::Post);
        }
        let Some(s) = value.as_str() else {
            return Err(StepError::Post);
        };
        bytes = bytes.saturating_add(name.len()).saturating_add(s.len());
        if bytes > MAX_POST_FIELDS_BYTES {
            return Err(StepError::Post);
        }
        out.push((name.clone(), s.to_string()));
    }
    Ok(Some(out))
}

/// 中継 page の URL。登録に固定した callback URL と同じ入口（末尾の固定の route を除いた、path の前置きを含む部分）の下に作る
/// （ADR 0004 の 7）。固定の route で終わらない・URL として読めない callback URL では作らない（推測で補わない）。
fn form_url(callback_url: &str, form_id: &str) -> Option<String> {
    let base = callback_url.strip_suffix(CALLBACK_PATH)?;
    valid_url(base).then(|| format!("{base}{FORM_PATH_PREFIX}{form_id}"))
}

fn valid_url(u: &str) -> bool {
    if u.len() > MAX_URL_LEN || u.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let Some(rest) = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    !authority.is_empty() && !authority.contains('@')
}

fn take_context(o: &Map<String, Value>) -> Result<Value, StepError> {
    let context = o.get("context").ok_or(StepError::Shape)?;
    let size = serde_json::to_vec(context)
        .map_err(|_| StepError::Shape)?
        .len();
    if size > CONTEXT_LIMIT {
        return Err(StepError::ContextTooLarge);
    }
    Ok(context.clone())
}

fn take_retry(v: Option<&Value>) -> Result<u64, StepError> {
    let ms = v.and_then(Value::as_u64).ok_or(StepError::RetryAfter)?;
    if !(RETRY_AFTER_MIN_MS..=RETRY_AFTER_MAX_MS).contains(&ms) {
        return Err(StepError::RetryAfter);
    }
    Ok(ms)
}

/// 登録 step の結果を検査して `Step` にする（P-21）。誤りは全て登録失敗として扱う。
pub fn parse_step(o: &BoundedOutcome) -> Result<Step, StepError> {
    if o.timed_out {
        return Err(StepError::TimedOut);
    }
    if o.stdout_exceeded || o.stdout.len() > STEP_STDOUT_LIMIT {
        return Err(StepError::StdoutExceeded);
    }
    if o.stderr_exceeded || o.stderr_bytes > STEP_STDERR_LIMIT {
        return Err(StepError::StderrExceeded);
    }
    if o.exit_code != Some(0) {
        return Err(StepError::ExitCode);
    }
    let text = std::str::from_utf8(&o.stdout).map_err(|_| StepError::NotOneLineJson)?;
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.is_empty() || line.contains('\n') {
        return Err(StepError::NotOneLineJson);
    }
    let value: Value = serde_json::from_str(line).map_err(|_| StepError::NotOneLineJson)?;
    let obj = value.as_object().ok_or(StepError::NotOneLineJson)?;
    let kind = obj
        .get("kind")
        .and_then(Value::as_str)
        .ok_or(StepError::Kind)?;
    match kind {
        "input" => {
            let screen = obj
                .get("screen")
                .and_then(parse_screen)
                .ok_or(StepError::Screen)?;
            Ok(Step::Input {
                screen,
                context: take_context(obj)?,
            })
        }
        "interaction" => {
            let url = obj
                .get("url")
                .and_then(Value::as_str)
                .ok_or(StepError::Url)?;
            if !valid_url(url) {
                return Err(StepError::Url);
            }
            let wait = obj
                .get("wait")
                .and_then(Value::as_object)
                .ok_or(StepError::Shape)?;
            let wait = match wait.get("type").and_then(Value::as_str) {
                Some("callback") => StepWait::Callback,
                Some("poll") => StepWait::Poll {
                    retry_after_ms: take_retry(wait.get("retryAfterMs"))?,
                },
                _ => return Err(StepError::Shape),
            };
            let post = take_post(obj, url, wait)?;
            Ok(Step::Interaction {
                url: url.to_string(),
                wait,
                context: take_context(obj)?,
                auto_submit: post.is_some() && obj.get("autoSubmit") == Some(&Value::Bool(true)),
                post,
            })
        }
        "pending" => Ok(Step::Pending {
            retry_after_ms: take_retry(obj.get("retryAfterMs"))?,
            context: take_context(obj)?,
        }),
        "completed" => {
            let target = obj
                .get("target")
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
                .ok_or(StepError::Shape)?;
            let credentials = obj
                .get("credentials")
                .and_then(Value::as_object)
                .filter(|c| !c.is_empty())
                .ok_or(StepError::Credentials)?;
            Ok(Step::Completed {
                target: target.to_string(),
                credentials: credentials.clone(),
            })
        }
        "failed" => {
            if !obj.get("reason").is_some_and(Value::is_string) {
                return Err(StepError::Shape);
            }
            Ok(Step::Failed)
        }
        _ => Err(StepError::Kind),
    }
}

/// 次へ進む前に保存する登録専用の値（応答の最上位の `registration`。Issue #230）。無い時は None。
/// 続きの在る step（`input`・`interaction`・`pending`）だけが持てる。中身は解釈しない。
/// `parse_step` が受けた応答にだけ使う。
pub fn checkpoint_of(o: &BoundedOutcome) -> Result<Option<Value>, StepError> {
    let value: Value =
        serde_json::from_slice(&o.stdout).map_err(|_| StepError::NotOneLineJson)?;
    let Some(registration) = value.get("registration") else {
        return Ok(None);
    };
    let continues = matches!(
        value.get("kind").and_then(Value::as_str),
        Some("input" | "interaction" | "pending")
    );
    match registration.as_object() {
        Some(m) if continues && !m.is_empty() => Ok(Some(registration.clone())),
        _ => Err(StepError::Checkpoint),
    }
}

// ---- 登録処理の記録 ----

/// 推測の難しい値（256 bit の hex）。
fn random_hex() -> io::Result<String> {
    use std::io::Read;
    let mut buf = [0u8; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waiting {
    /// 登録コマンドを起こしている（二重実行の防止）
    Running,
    Input,
    Callback,
    /// `interaction` の poll と `pending`
    Poll,
    /// 終端
    None,
}

struct Record {
    owner: String,
    scope_id: String,
    command: String,
    /// 登録を宣言した要素の最上位 command の名前（保存の軸。ADR 0001）
    top_command: String,
    credential_ref: String,
    /// 中継 form を自動で送ってよい宛先の origin（toolset の静的な宣言。ADR 0008）
    auto_submit_origin: Option<String>,
    input: Map<String, Value>,
    /// この登録の callback URL。登録開始の時に決めて固定する（後の要求では作り直さない。Issue #177）。
    /// 無い登録の callback 待ちは登録失敗。
    callback_url: Option<String>,
    /// 起こした登録コマンドへ渡した state（`Events::prepare_state` の値）。
    /// 応答が callback 待ちの時だけ `Events` へ渡して有効にする。有効な state は `Events` だけが持つ。
    candidate_state: Option<String>,
    /// 走行中の step が `Events::take_due` の再開か（終わりに `finish_resume` を呼ぶ）
    resumed: bool,
    step_id: Option<String>,
    screen: Option<Screen>,
    action_url: Option<String>,
    retry_after_ms: Option<u64>,
    context: Value,
    waiting: Waiting,
    expires_at: Instant,
    status: Status,
    code: Option<&'static str>,
    /// `password` 型の欄で受けた値。`completed` の `credentials` との照合にだけ使い、終端で捨てる。
    secrets: Vec<String>,
}

impl Record {
    fn terminate(&mut self, status: Status, code: Option<&'static str>) {
        self.status = status;
        self.code = code;
        self.waiting = Waiting::None;
        self.candidate_state = None;
        self.resumed = false;
        self.step_id = None;
        self.screen = None;
        self.action_url = None;
        self.retry_after_ms = None;
        self.context = Value::Null;
        self.input = Map::new();
        self.secrets = Vec::new();
    }

    /// 外部の event を待つ間（callback・poll）の期限は `Events` が決める。ここは他の間だけを見る。
    fn touch(&mut self, now: Instant) {
        let waits_event = matches!(self.waiting, Waiting::Callback | Waiting::Poll);
        if !self.status.is_terminal() && !waits_event && now >= self.expires_at {
            self.terminate(Status::Expired, None);
        }
    }

    fn view(&self, id: &str) -> View {
        View {
            registration_id: id.to_string(),
            status: self.status,
            code: self.code,
            step_id: self.step_id.clone(),
            screen: self.screen.clone(),
            action_url: self.action_url.clone(),
            retry_after_ms: self.retry_after_ms,
        }
    }

    /// `Events` の誤りで終える（取消・期限はその状態、他は登録失敗）。
    fn end_for(&mut self, e: EventError) {
        match e {
            EventError::Cancelled => self.terminate(Status::Cancelled, None),
            EventError::Expired => self.terminate(Status::Expired, None),
            _ => self.terminate(Status::Failed, Some(code::REGISTRATION_FAILED)),
        }
    }

    /// `resume` の要求を作り、起動中にする。state は `Events` から取り、callback URL は登録開始の時に
    /// 記録へ固定した値を渡す（この要求の Host からは作り直さない）。URL の無い登録には `start` を渡さない。
    fn resume(&mut self, id: &str, event: Value, events: &Events) -> Result<Job, EventError> {
        let mut request = Map::new();
        request.insert("op".into(), json!("resume"));
        request.insert("event".into(), event);
        request.insert("context".into(), self.context.clone());
        self.candidate_state = None;
        if let Some(url) = self.callback_url.clone() {
            let state = events.issue_state()?;
            request.insert(
                "start".into(),
                json!({ "registrationId": id, "state": state, "callbackUrl": url }),
            );
            self.candidate_state = Some(state);
        }
        self.waiting = Waiting::Running;
        self.status = Status::Waiting;
        self.step_id = None;
        self.screen = None;
        self.retry_after_ms = None;
        Ok(Job {
            registration_id: id.to_string(),
            command: self.command.clone(),
            scope_id: self.scope_id.clone(),
            top_command: self.top_command.clone(),
            request: Value::Object(request),
        })
    }
}

/// UI へ返せる状態。秘密（`context`・state・`credentials`・`reason`）を持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub registration_id: String,
    pub status: Status,
    pub code: Option<&'static str>,
    pub step_id: Option<String>,
    pub screen: Option<Screen>,
    pub action_url: Option<String>,
    pub retry_after_ms: Option<u64>,
}

impl View {
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("registrationId".into(), json!(self.registration_id));
        m.insert("status".into(), json!(self.status.as_str()));
        if let Some(code) = self.code {
            m.insert("code".into(), json!(code));
        }
        if let Some(step_id) = &self.step_id {
            m.insert("stepId".into(), json!(step_id));
        }
        if let Some(screen) = &self.screen {
            m.insert("screen".into(), screen.to_json());
        }
        if let Some(url) = &self.action_url {
            m.insert("action".into(), json!({ "type": "open", "url": url }));
        }
        if let Some(ms) = self.retry_after_ms {
            m.insert("retryAfterMs".into(), json!(ms));
        }
        Value::Object(m)
    }
}

/// 登録コマンドの 1 回の起動。`request` は stdin へだけ渡す。
#[derive(Debug, Clone)]
pub struct Job {
    pub registration_id: String,
    pub command: String,
    /// 途中保存の軸（接続元キーの scope と最上位 command の名前。ADR 0001）
    pub scope_id: String,
    pub top_command: String,
    request: Value,
}

impl Job {
    /// stdin の内容（1 行の JSON と改行 1 つ）。
    pub fn stdin(&self) -> Vec<u8> {
        let mut bytes = serde_json::to_vec(&self.request).unwrap_or_default();
        bytes.push(b'\n');
        bytes
    }
}

/// 宛先の origin が、静的に許した origin と完全に一致するか。許しが無い・origin を作れない時は false。
fn origin_allowed(allowed: Option<&str>, action: &str) -> bool {
    allowed.is_some_and(|a| super::relay_form::https_origin(action).as_deref() == Some(a))
}

/// 新しい登録処理の材料。`input` は検査済みの初期入力。
pub struct NewRegistration {
    pub owner: String,
    pub scope_id: String,
    pub command: String,
    /// 登録を宣言した要素の最上位 command の名前（保存の軸。ADR 0001）
    pub top_command: String,
    pub credential_ref: String,
    /// 登録を宣言した要素の `autoSubmitOrigin`（ADR 0008）
    pub auto_submit_origin: Option<String>,
    pub input: Map<String, Value>,
    /// 登録開始の要求の接続先 Host から作った callback URL（直接 HTTP の時。Issue #177）。
    /// `Events` に server 単位の明示の値が在る時は、そちらを使う。
    pub callback_url: Option<String>,
}

/// `completed` の後に呼び出し側が行う保存の材料。
pub struct StoreJob {
    pub registration_id: String,
    pub scope_id: String,
    pub credential_ref: String,
    pub command: String,
    /// 保存の軸に使う最上位 command の名前（ADR 0001）
    pub top_command: String,
    pub input: Map<String, Value>,
    /// `completed.target`。保存キーには使わない
    pub target: String,
    pub credentials: Map<String, Value>,
}

pub enum Applied {
    /// 状態が決まった（step の結果を捨てた時も含む）
    View(View),
    /// `completed`。呼び出し側が target を確かめて保存し、`finish_store` を呼ぶ。
    Store(Box<StoreJob>),
    /// 記録が無い
    Gone,
}

pub enum Polled {
    /// 起こし直す条件が成立した
    Job(Job),
    /// まだ起こさない（現在の状態）
    View(View),
}

pub struct Registry {
    ttl: Duration,
    records: Mutex<HashMap<String, Record>>,
    /// state・callback / poll の相関・待ちの期限の正本（#50）。callback の route と同じ物を持つ。
    events: Events,
    /// 試験用の clock のずれ（`advance` で進める）。通常 build には無い。
    #[cfg(test)]
    skew: Mutex<Duration>,
}

impl Default for Registry {
    fn default() -> Self {
        Registry::new(DEFAULT_TTL)
    }
}

impl Registry {
    pub fn new(ttl: Duration) -> Self {
        Registry {
            ttl,
            records: Mutex::new(HashMap::new()),
            events: Events::new(None).with_deadline(ttl),
            #[cfg(test)]
            skew: Mutex::new(Duration::ZERO),
        }
    }

    /// callback の route と共有する `Events` を渡す（無ければ callback URL 無しの空の物）。
    pub fn with_events(mut self, events: Events) -> Self {
        self.events = events;
        self
    }

    pub fn events(&self) -> &Events {
        &self.events
    }

    /// 記録が使う現在の時刻。通常 build は実時刻そのまま。
    #[cfg(not(test))]
    fn now(&self) -> Instant {
        Instant::now()
    }

    /// 試験 build では、`advance` で進めた分だけ先の時刻を返す。
    #[cfg(test)]
    fn now(&self) -> Instant {
        Instant::now() + *self.skew.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 試験用の clock を進める（`#[cfg(test)]` の内部 fixture。期限の試験用）。
    #[cfg(test)]
    pub(crate) fn advance(&self, by: Duration) {
        *self.skew.lock().unwrap_or_else(PoisonError::into_inner) += by;
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Record>> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 登録処理を作り、`begin` の起動を返す。state と callback URL は `Events` だけから取る
    /// （state は必ず渡す。callback URL は設定が在る時だけ渡す）。
    pub fn create(&self, new: NewRegistration) -> io::Result<Job> {
        self.create_with_existing(new, None)
    }

    /// `create` と同じ。`registration` が在る時だけ、`begin` の要求に `existing: { registration }` を足す
    /// （Issue #194、仕様 6.4 規則 2）。値の中身は解釈しない。記録には残さず、`resume` の要求には出ない。
    pub fn create_with_existing(
        &self,
        new: NewRegistration,
        registration: Option<Value>,
    ) -> io::Result<Job> {
        let id = random_hex()?;
        let state = self
            .events
            .issue_state()
            .map_err(|e| io::Error::other(e.code()))?;
        let now = self.now();
        // `StartContext`: registrationId と state は必須、callbackUrl だけ任意。
        let mut start = Map::new();
        start.insert("registrationId".into(), json!(id));
        start.insert("state".into(), json!(state));
        // 明示の server 単位の値が在ればそれ、無ければ登録開始の要求から作った値。ここで決めて記録に固定する。
        let callback_url = self
            .events
            .callback_url()
            .map(str::to_string)
            .or(new.callback_url);
        if let Some(url) = &callback_url {
            start.insert("callbackUrl".into(), json!(url));
        }
        let mut request = json!({ "op": "begin", "input": new.input, "context": start });
        if let Some(registration) = registration {
            request["existing"] = json!({ "registration": registration });
        }
        let job = Job {
            registration_id: id.clone(),
            command: new.command.clone(),
            scope_id: new.scope_id.clone(),
            top_command: new.top_command.clone(),
            request,
        };
        let record = Record {
            owner: new.owner,
            scope_id: new.scope_id,
            command: new.command,
            top_command: new.top_command,
            credential_ref: new.credential_ref,
            auto_submit_origin: new.auto_submit_origin,
            input: new.input,
            callback_url,
            candidate_state: Some(state),
            resumed: false,
            step_id: None,
            screen: None,
            action_url: None,
            retry_after_ms: None,
            context: Value::Null,
            waiting: Waiting::Running,
            expires_at: now + self.ttl,
            status: Status::Waiting,
            code: None,
            secrets: Vec::new(),
        };
        let mut records = self.lock();
        // 終端に成って期限をさらに 1 回分過ぎた記録を捨てる。
        let ttl = self.ttl;
        records.retain(|_, r| !(r.status.is_terminal() && now >= r.expires_at + ttl));
        records.insert(id, record);
        Ok(job)
    }

    /// 途中保存の値に、`password` 型の欄で受けた値が入っているか（入っていれば保存しない）。
    pub fn checkpoint_holds_secret(&self, id: &str, registration: &Value) -> bool {
        let records = self.lock();
        match (records.get(id), registration.as_object()) {
            (Some(rec), Some(m)) => holds_secret(m, &rec.secrets),
            _ => false,
        }
    }

    /// callback 待ちへ入れた後に中継 form を結び、画面の action を中継 URL に差し替える。
    /// 失敗した時は待ちを消し、action は残さない（呼ぶ側が終端にする）。
    fn bind_form(
        &self,
        id: &str,
        owner: &str,
        rec: &mut Record,
        (form, auto_submit): (PostForm, bool),
        resumed: bool,
        now: Instant,
    ) -> Result<(), EventError> {
        let url = self
            .events
            .attach_form_with(id, owner, form, auto_submit, now)
            .ok()
            .and_then(|form_id| form_url(rec.callback_url.as_deref()?, &form_id));
        match url {
            Some(url) => {
                rec.action_url = Some(url);
                Ok(())
            }
            None => self
                .close_events(id, owner, resumed, now)
                .and(Err(EventError::Internal)),
        }
    }

    /// step が待ちを返した時。`take_due` の再開なら `finish_resume`、他は `open`。
    fn enter_wait(
        &self,
        id: &str,
        owner: &str,
        resumed: bool,
        wait: Wait,
        now: Instant,
    ) -> Result<(), EventError> {
        if resumed {
            self.events.finish_resume(id, Next::Wait(wait), now)
        } else {
            self.events.open(id, owner, wait, now)
        }
    }

    /// step が終端を返した時。走行中に取消・期限切れに成っていれば、その誤りを返す。
    fn close_events(
        &self,
        id: &str,
        owner: &str,
        resumed: bool,
        now: Instant,
    ) -> Result<(), EventError> {
        if resumed {
            self.events.finish_resume(id, Next::Terminal, now)
        } else {
            // 入力待ちから起こした step。残っている相関が在れば閉じる（無ければ何もしない）。
            let _ = self.events.cancel(id, owner, now);
            Ok(())
        }
    }

    /// 起こした登録コマンドの結果を記録へ反映する。
    pub fn apply(&self, id: &str, result: Result<Step, StepError>) -> Applied {
        let now = self.now();
        let mut records = self.lock();
        let Some(rec) = records.get_mut(id) else {
            return Applied::Gone;
        };
        rec.touch(now);
        if rec.waiting != Waiting::Running {
            // 取消・期限の後に届いた結果は捨てる。
            return Applied::View(rec.view(id));
        }
        let resumed = std::mem::take(&mut rec.resumed);
        // この起動に渡した state。callback 待ちの時だけ `Events` へ渡し、他は捨てる。
        let state = rec.candidate_state.take();
        let owner = rec.owner.clone();
        let outcome: Result<(), EventError> = match result {
            Err(_) | Ok(Step::Failed) => self
                .close_events(id, &owner, resumed, now)
                .and(Err(EventError::Internal)),
            Ok(Step::Input { screen, context }) => match random_hex() {
                Ok(step_id) => {
                    rec.context = context;
                    rec.step_id = Some(step_id);
                    rec.screen = Some(screen);
                    rec.action_url = None;
                    rec.waiting = Waiting::Input;
                    rec.status = Status::InputRequired;
                    if resumed {
                        self.events.finish_resume(id, Next::Idle, now)
                    } else {
                        Ok(())
                    }
                }
                Err(_) => self
                    .close_events(id, &owner, resumed, now)
                    .and(Err(EventError::Internal)),
            },
            Ok(Step::Interaction {
                url,
                wait,
                context,
                post,
                auto_submit,
            }) => {
                rec.context = context;
                rec.status = Status::Waiting;
                // 中継する時は、元の url を記録へ残さない。成功した時だけ中継 URL を入れる。
                rec.action_url = if post.is_none() {
                    Some(url.clone())
                } else {
                    None
                };
                match wait {
                    StepWait::Callback => {
                        rec.waiting = Waiting::Callback;
                        // callback 待ちへ入れるのは、callback URL を固定した登録だけ。
                        match state.filter(|_| rec.callback_url.is_some()) {
                            Some(state) => {
                                let entered = self.enter_wait(
                                    id,
                                    &owner,
                                    resumed,
                                    Wait::Callback { state },
                                    now,
                                );
                                match (entered, post) {
                                    (Ok(()), None) => Ok(()),
                                    (Ok(()), Some(fields)) => {
                                        let form = PostForm {
                                            action: url,
                                            fields,
                                        };
                                        // 自動で送ってよいのは、画面の送信（register_submit）から
                                        // 直接起こした step の form で、宛先の origin が静的な宣言と
                                        // 一致する物だけ（ADR 0008）。葉の応答だけでは自動にしない
                                        let allowed = auto_submit
                                            && !resumed
                                            && origin_allowed(
                                                rec.auto_submit_origin.as_deref(),
                                                &form.action,
                                            );
                                        let form = (form, allowed);
                                        self.bind_form(id, &owner, rec, form, resumed, now)
                                    }
                                    (Err(e), _) => Err(e),
                                }
                            }
                            // callback URL が無い登録（無設定、または Host から作れなかった）。callback 型は登録失敗。
                            None => self
                                .close_events(id, &owner, resumed, now)
                                .and(Err(EventError::NoCallbackUrl)),
                        }
                    }
                    StepWait::Poll { retry_after_ms } => {
                        rec.retry_after_ms = Some(retry_after_ms);
                        rec.waiting = Waiting::Poll;
                        rec.action_url = Some(url);
                        self.enter_wait(id, &owner, resumed, Wait::Poll { retry_after_ms }, now)
                    }
                }
            }
            Ok(Step::Pending {
                retry_after_ms,
                context,
            }) => {
                rec.context = context;
                rec.action_url = None;
                rec.retry_after_ms = Some(retry_after_ms);
                rec.waiting = Waiting::Poll;
                rec.status = Status::Waiting;
                self.enter_wait(id, &owner, resumed, Wait::Poll { retry_after_ms }, now)
            }
            Ok(Step::Completed {
                target,
                credentials,
            }) => {
                // `password` 型で受けた値をそのまま `credentials` に入れた応答は登録失敗（保存しない）。
                let closed = self.close_events(id, &owner, resumed, now);
                if holds_secret(&credentials, &rec.secrets) {
                    closed.and(Err(EventError::Internal))
                } else if let Err(e) = closed {
                    // 走行中に取消・期限切れ。保存しない。
                    Err(e)
                } else {
                    rec.context = Value::Null;
                    return Applied::Store(Box::new(StoreJob {
                        registration_id: id.to_string(),
                        scope_id: rec.scope_id.clone(),
                        credential_ref: rec.credential_ref.clone(),
                        command: rec.command.clone(),
                        top_command: rec.top_command.clone(),
                        input: rec.input.clone(),
                        target,
                        credentials,
                    }));
                }
            }
        };
        if let Err(e) = outcome {
            rec.end_for(e);
        }
        Applied::View(rec.view(id))
    }

    /// 保存の結果で登録処理を終える。`failure` が None なら `completed`。
    pub fn finish_store(&self, id: &str, failure: Option<&'static str>) -> Option<View> {
        let mut records = self.lock();
        let rec = records.get_mut(id)?;
        if rec.waiting == Waiting::Running {
            match failure {
                None => rec.terminate(Status::Completed, None),
                Some(code) => rec.terminate(Status::Failed, Some(code)),
            }
        }
        Some(rec.view(id))
    }

    /// 追加入力の画面定義。入力待ちの `stepId` を、開始した接続が指した時だけ返す。
    /// 無い step・終った step・他の接続の step は区別しない（どれも None）。記録は変えない（期限の反映だけ）。
    pub fn step_screen(&self, step_id: &str, owner: &str) -> Option<Screen> {
        let now = self.now();
        let mut records = self.lock();
        records.values_mut().find_map(|rec| {
            if rec.owner != owner {
                return None;
            }
            rec.touch(now);
            if rec.waiting != Waiting::Input || rec.step_id.as_deref() != Some(step_id) {
                return None;
            }
            rec.screen.clone()
        })
    }

    fn owned<'a>(
        records: &'a mut HashMap<String, Record>,
        id: &str,
        owner: &str,
        now: Instant,
    ) -> Result<&'a mut Record, &'static str> {
        // 無い ID と他の接続の ID は区別しない。
        match records.get_mut(id) {
            Some(rec) if rec.owner == owner => {
                rec.touch(now);
                Ok(rec)
            }
            _ => Err(code::NOT_FOUND),
        }
    }

    pub fn view(&self, id: &str, owner: &str) -> Result<View, &'static str> {
        let mut records = self.lock();
        Ok(Self::owned(&mut records, id, owner, self.now())?.view(id))
    }

    /// 取消。終端の記録は変えずに現在の状態を返す。`Events` の待ちも取消す（state は無効になる）。
    pub fn cancel(&self, id: &str, owner: &str) -> Result<View, &'static str> {
        let now = self.now();
        let mut records = self.lock();
        let rec = Self::owned(&mut records, id, owner, now)?;
        if !rec.status.is_terminal() {
            let _ = self.events.cancel(id, owner, now);
            rec.terminate(Status::Cancelled, None);
        }
        Ok(rec.view(id))
    }

    /// 追加入力。登録 ID・`stepId`・値の検査に通った時だけ `resume` を返す。合わない時は記録を変えない。
    pub fn resume_input(
        &self,
        id: &str,
        owner: &str,
        step_id: &str,
        values: &Map<String, Value>,
    ) -> Result<Job, &'static str> {
        let now = self.now();
        let mut records = self.lock();
        let rec = Self::owned(&mut records, id, owner, now)?;
        if rec.waiting != Waiting::Input || rec.step_id.as_deref() != Some(step_id) {
            return Err(code::INVALID_INPUT);
        }
        let screen = rec.screen.as_ref().ok_or(code::INVALID_INPUT)?;
        let checked = validate_values(screen, values).ok_or(code::INVALID_INPUT)?;
        let secrets: Vec<String> = screen
            .fields
            .iter()
            .filter(|f| f.kind == FieldKind::Password)
            .filter_map(|f| checked.get(&f.name).and_then(Value::as_str))
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        rec.secrets.extend(secrets);
        match rec.resume(
            id,
            json!({ "type": "input", "values": checked }),
            &self.events,
        ) {
            Ok(job) => Ok(job),
            Err(_) => {
                let _ = self.events.cancel(id, owner, now);
                rec.terminate(Status::Failed, Some(code::REGISTRATION_FAILED));
                Err(code::REGISTRATION_FAILED)
            }
        }
    }

    /// `register_status`。外部の event を待つ間は、先頭で `Events::take_due` を呼ぶ。
    /// callback が届いている、または照会の時刻を過ぎていれば `resume` を返し、他は現在の状態を返す。
    /// 再開を得るのは 1 つの呼出しだけ（同時の呼出しは現在の状態を得る）。
    pub fn poll(&self, id: &str, owner: &str) -> Result<Polled, &'static str> {
        let now = self.now();
        let mut records = self.lock();
        let rec = Self::owned(&mut records, id, owner, now)?;
        if !matches!(rec.waiting, Waiting::Callback | Waiting::Poll) {
            return Ok(Polled::View(rec.view(id)));
        }
        let event = match self.events.take_due(id, owner, now) {
            Due::Resume(Event::Poll) => json!({ "type": "poll" }),
            Due::Resume(Event::Callback { params }) => {
                let params: Map<String, Value> =
                    params.into_iter().map(|(k, v)| (k, json!(v))).collect();
                json!({ "type": "callback", "params": params })
            }
            Due::Waiting => return Ok(Polled::View(rec.view(id))),
            Due::Expired => {
                rec.terminate(Status::Expired, None);
                return Ok(Polled::View(rec.view(id)));
            }
            Due::Cancelled => {
                rec.terminate(Status::Cancelled, None);
                return Ok(Polled::View(rec.view(id)));
            }
            // 待っている記録に相関が無い（起きない筈の食い違い）。登録失敗で閉じる。
            Due::NotFound | Due::Finished => {
                rec.terminate(Status::Failed, Some(code::REGISTRATION_FAILED));
                return Ok(Polled::View(rec.view(id)));
            }
        };
        match rec.resume(id, event, &self.events) {
            Ok(job) => {
                rec.resumed = true;
                Ok(Polled::Job(job))
            }
            Err(_) => {
                let _ = self.events.finish_resume(id, Next::Terminal, now);
                rec.terminate(Status::Failed, Some(code::REGISTRATION_FAILED));
                Ok(Polled::View(rec.view(id)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clock_expires_a_waiting_registration() {
        let reg = Registry::new(Duration::from_secs(60));
        let job = reg.create(new_reg()).unwrap();
        let id = job.registration_id.clone();
        assert_eq!(reg.view(&id, "conn-a").unwrap().status, Status::Waiting);
        reg.advance(Duration::from_secs(59));
        assert_eq!(reg.view(&id, "conn-a").unwrap().status, Status::Waiting);
        reg.advance(Duration::from_secs(1));
        assert_eq!(reg.view(&id, "conn-a").unwrap().status, Status::Expired);
    }

    #[test]
    fn retry_after_is_limited_to_one_to_thirty_seconds() {
        for ms in [1_000u64, 30_000] {
            assert_eq!(take_retry(Some(&json!(ms))).ok(), Some(ms));
        }
        for ms in [0u64, 1, 999, 30_001, 600_000] {
            assert!(take_retry(Some(&json!(ms))).is_err(), "{ms}");
        }
        assert!(take_retry(None).is_err());
    }

    /// 表示の宣言（Issue #230）: 省略時は前と同じ形、宣言した時だけ `display`・`submitLabel` を持つ。
    #[test]
    fn screen_display_declarations_are_optional_and_checked() {
        let options = json!([{ "value": "a", "label": "A" }, { "value": "b", "label": "B" }]);
        let plain = json!({ "title": "t", "fields": [
            { "name": "s", "label": "S", "type": "select", "required": true, "options": options },
            { "name": "m", "label": "M", "type": "multiselect", "required": false, "options": options },
            { "name": "x", "label": "X", "type": "text", "required": false },
        ] });
        let screen = parse_screen(&plain).unwrap();
        assert!(screen.fields.iter().all(|f| f.display.is_none()));
        assert_eq!(screen.submit_label, None);
        assert_eq!(screen.to_json(), plain);

        let mut declared = plain.clone();
        declared["submitLabel"] = json!("次へ");
        declared["fields"][0]["display"] = json!("list");
        declared["fields"][1]["display"] = json!("list");
        let listed = parse_screen(&declared).unwrap();
        assert_eq!(listed.to_json(), declared);
        // 値の検査は表示の宣言に依らない
        for (values, ok) in [
            (json!({ "s": "a", "m": ["a", "b"] }), true),
            (json!({ "s": "z" }), false),
            (json!({ "s": "a", "m": ["z"] }), false),
            (json!({ "m": ["a"] }), false),
        ] {
            let values = values.as_object().unwrap();
            assert_eq!(validate_values(&listed, values).is_some(), ok, "{values:?}");
            assert_eq!(validate_values(&screen, values).is_some(), ok, "{values:?}");
        }

        for bad in [json!("grid"), json!(""), json!(true), json!(null)] {
            let mut v = plain.clone();
            v["fields"][0]["display"] = bad.clone();
            assert!(parse_screen(&v).is_none(), "display: {bad}");
        }
        for ty in ["text", "password"] {
            let mut v = plain.clone();
            v["fields"][2]["type"] = json!(ty);
            v["fields"][2]["display"] = json!("list");
            assert!(parse_screen(&v).is_none(), "{ty}");
        }
        for bad in [json!(""), json!("  "), json!(1), json!(null)] {
            let mut v = plain.clone();
            v["submitLabel"] = bad.clone();
            assert!(parse_screen(&v).is_none(), "submitLabel: {bad}");
        }
    }

    #[test]
    fn view_action_is_an_open_action_with_the_url() {
        let view = View {
            registration_id: "r1".into(),
            status: Status::Waiting,
            code: None,
            step_id: None,
            screen: None,
            action_url: Some("https://example.test/a".into()),
            retry_after_ms: None,
        };
        let v = serde_json::to_value(view.to_json()).unwrap();
        assert_eq!(
            v["action"],
            json!({ "type": "open", "url": "https://example.test/a" })
        );
    }

    fn outcome(stdout: &str) -> BoundedOutcome {
        BoundedOutcome {
            stdout: stdout.as_bytes().to_vec(),
            stderr_bytes: 0,
            stdout_exceeded: false,
            stderr_exceeded: false,
            exit_code: Some(0),
            timed_out: false,
        }
    }

    fn new_reg() -> NewRegistration {
        let mut input = Map::new();
        input.insert("target".into(), json!("t1"));
        NewRegistration {
            owner: "conn-a".into(),
            scope_id: "project:p".into(),
            command: "probe reg".into(),
            top_command: "probe".into(),
            credential_ref: "probe".into(),
            auto_submit_origin: None,
            input,
            callback_url: None,
        }
    }

    /// `Record.secrets`（`password` 型の欄で受けた値）が、失敗・取消・期限・完了の終端で空に成る事を直接確かめる。
    #[test]
    fn terminal_states_discard_record_secrets() {
        fn seeded() -> Record {
            let reg = Registry::new(Duration::from_secs(60));
            let job = reg.create(new_reg()).unwrap();
            let mut rec = reg.lock().remove(&job.registration_id).unwrap();
            rec.secrets.push("SYNTH-PW-secrets".into());
            assert_eq!(rec.secrets.len(), 1);
            assert!(!rec.status.is_terminal());
            rec
        }
        fn assert_discarded(what: &str, rec: &Record, status: Status) {
            assert_eq!(rec.status, status, "{what}");
            assert!(rec.status.is_terminal(), "{what}");
            assert!(rec.secrets.is_empty(), "{what}: secrets が残っている");
            assert!(rec.input.is_empty(), "{what}: input が残っている");
        }

        let mut rec = seeded();
        rec.terminate(Status::Failed, Some(code::REGISTRATION_FAILED));
        assert_discarded("failed", &rec, Status::Failed);

        let mut rec = seeded();
        rec.end_for(EventError::Cancelled);
        assert_discarded("cancelled", &rec, Status::Cancelled);

        let mut rec = seeded();
        rec.end_for(EventError::Expired);
        assert_discarded("expired（Events）", &rec, Status::Expired);

        let mut rec = seeded();
        let at = rec.expires_at;
        rec.touch(at);
        assert_discarded("expired（touch）", &rec, Status::Expired);

        let mut rec = seeded();
        rec.terminate(Status::Completed, None);
        assert_discarded("completed", &rec, Status::Completed);

        // `Registry` 越しの期限: 記録が map に在るまま、clock を期限へ進めて `view` で終端にする。
        let reg = Registry::new(Duration::from_secs(60));
        let id = reg.create(new_reg()).unwrap().registration_id;
        reg.lock()
            .get_mut(&id)
            .unwrap()
            .secrets
            .push("SYNTH-PW-secrets".into());
        reg.advance(Duration::from_secs(60));
        assert_eq!(reg.view(&id, "conn-a").unwrap().status, Status::Expired);
        assert!(reg.lock().get(&id).unwrap().secrets.is_empty());
    }

    #[test]
    fn parse_rejects_bad_outputs() {
        let ok = r#"{"kind":"completed","target":"t1","credentials":{"secret":"x"}}"#;
        assert!(matches!(
            parse_step(&outcome(&format!("{ok}\n"))),
            Ok(Step::Completed { .. })
        ));
        assert_eq!(
            parse_step(&outcome(&format!("{ok}\n{ok}\n"))),
            Err(StepError::NotOneLineJson)
        );
        assert_eq!(
            parse_step(&outcome("this line is not json\n")),
            Err(StepError::NotOneLineJson)
        );
        assert_eq!(
            parse_step(&outcome("{\"kind\":\"mystery\"}\n")),
            Err(StepError::Kind)
        );
        assert_eq!(
            parse_step(&outcome("{\"kind\":\"completed\",\"target\":\"t1\"}\n")),
            Err(StepError::Credentials)
        );
        assert_eq!(
            parse_step(&outcome(
                r#"{"kind":"input","screen":{"title":42,"fields":"x"},"context":{}}"#
            )),
            Err(StepError::Screen)
        );
        assert_eq!(
            parse_step(&outcome(
                r#"{"kind":"interaction","url":"ftp://h/x","wait":{"type":"callback"},"context":{}}"#
            )),
            Err(StepError::Url)
        );
        let mut bad = outcome(&format!("{ok}\n"));
        bad.exit_code = Some(3);
        assert_eq!(parse_step(&bad), Err(StepError::ExitCode));
        let mut bad = outcome("");
        bad.timed_out = true;
        assert_eq!(parse_step(&bad), Err(StepError::TimedOut));
    }

    #[test]
    fn callback_wait_needs_callback_url() {
        let step = || {
            parse_step(&outcome(
                r#"{"kind":"interaction","url":"http://127.0.0.1:9/a","wait":{"type":"callback"},"context":{"m":1}}"#,
            ))
        };
        let reg = Registry::default();
        let job = reg.create(new_reg()).unwrap();
        let Applied::View(v) = reg.apply(&job.registration_id, step()) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Failed);
        assert_eq!(v.code, Some(code::REGISTRATION_FAILED));

        // callback URL は `Events` の明示の値だけ（内部 fixture で設定する）。
        let events = Events::new(Some("http://127.0.0.1:1/credential/callback".to_string()));
        let reg = Registry::default().with_events(events.clone());
        let job = reg.create(new_reg()).unwrap();
        let id = job.registration_id.clone();
        let Applied::View(v) = reg.apply(&id, step()) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Waiting);
        assert!(v.action_url.is_some());
        assert!(!v.to_json().to_string().contains("\"m\""));
        // 他の接続からは見えない。
        assert_eq!(reg.view(&id, "conn-b"), Err(code::NOT_FOUND));
        // 取消の後の callback は起こさない。
        let state = job.request["context"]["state"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(reg.cancel(&id, "conn-a").unwrap().status, Status::Cancelled);
        assert_eq!(
            events.deliver_callback(&state, Vec::new(), Instant::now()),
            crate::mcp::registration_events::Delivered::Ignored
        );
    }

    /// callback URL は登録開始の時に記録へ固定し、`resume` は同じ値を渡す（Issue #177）。
    #[test]
    fn callback_url_is_fixed_per_registration() {
        const URL: &str = "http://192.168.1.203:3000/credential/callback";
        let callback = || {
            parse_step(&outcome(
                r#"{"kind":"interaction","url":"http://127.0.0.1:9/a","wait":{"type":"callback"},"context":{"m":1}}"#,
            ))
        };
        let input = || {
            parse_step(&outcome(
                r#"{"kind":"input","screen":{"title":"t","fields":[{"name":"perm","label":"p","type":"select","required":true,"options":[{"value":"ro","label":"RO"}]}]},"context":{}}"#,
            ))
        };

        // 直接 HTTP: `Events` は server 単位の URL を持たない。登録が持つ値を使う。
        let reg = Registry::default().with_events(Events::direct_http(3000));
        assert_eq!(reg.events().callback_url(), None);
        let mut new = new_reg();
        new.callback_url = Some(URL.to_string());
        let job = reg.create(new).unwrap();
        let id = job.registration_id.clone();
        assert_eq!(job.request["context"]["callbackUrl"], URL);
        let Applied::View(v) = reg.apply(&id, input()) else {
            panic!("view で無い");
        };
        let step_id = v.step_id.unwrap();
        let mut values = Map::new();
        values.insert("perm".into(), json!("ro"));
        let job = reg.resume_input(&id, "conn-a", &step_id, &values).unwrap();
        assert_eq!(job.request["start"]["callbackUrl"], URL);
        assert_eq!(job.request["start"]["registrationId"], id.as_str());
        assert!(job.request["start"]["state"].is_string());
        let Applied::View(v) = reg.apply(&id, callback()) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Waiting);

        // 直接 HTTP でも、URL を作れなかった登録の callback 待ちは登録失敗（推測で補わない）。
        let reg = Registry::default().with_events(Events::direct_http(3000));
        let job = reg.create(new_reg()).unwrap();
        assert!(job.request["context"].get("callbackUrl").is_none());
        let Applied::View(v) = reg.apply(&job.registration_id, callback()) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Failed);
        assert_eq!(v.code, Some(code::REGISTRATION_FAILED));

        // 明示の server 単位の値が在る時は、要求から作った値より優先する。
        const BASE: &str = "https://sb.example.com/tools/credential/callback";
        let reg = Registry::default().with_events(Events::new(Some(BASE.to_string())));
        let mut new = new_reg();
        new.callback_url = Some(URL.to_string());
        let job = reg.create(new).unwrap();
        assert_eq!(job.request["context"]["callbackUrl"], BASE);
    }

    #[test]
    fn input_step_checks_step_id_and_values() {
        let reg = Registry::default();
        let job = reg.create(new_reg()).unwrap();
        let id = job.registration_id.clone();
        let step = parse_step(&outcome(
            r#"{"kind":"input","screen":{"title":"t","fields":[{"name":"perm","label":"p","type":"select","required":true,"options":[{"value":"ro","label":"RO"}]}]},"context":{}}"#,
        ));
        let Applied::View(v) = reg.apply(&id, step) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::InputRequired);
        let step_id = v.step_id.unwrap();
        let mut values = Map::new();
        values.insert("perm".into(), json!("rw"));
        assert_eq!(
            reg.resume_input(&id, "conn-a", &step_id, &values).err(),
            Some(code::INVALID_INPUT)
        );
        values.insert("perm".into(), json!("ro"));
        assert_eq!(
            reg.resume_input(&id, "conn-a", "other", &values).err(),
            Some(code::INVALID_INPUT)
        );
        let job = reg.resume_input(&id, "conn-a", &step_id, &values).unwrap();
        assert_eq!(job.request["op"], "resume");
        assert_eq!(job.request["event"]["values"]["perm"], "ro");
        assert!(job.request.get("start").is_none());
        // 起動中の二重の送信は通らない。
        assert!(reg.resume_input(&id, "conn-a", &step_id, &values).is_err());
    }

    /// 中継 page と callback は、同じ外部の入口（path の前置きを含む）の下に在る（Issue #240）。
    #[test]
    fn form_url_shares_the_entry_of_the_callback_url() {
        for base in [
            "http://127.0.0.1:7391",
            "http://[::1]:7391",
            "https://sb.example.com",
            "https://sb.example.com/tools",
            "https://sb.example.com/api/mcp-auth/x-1",
            // 前置きの中に固定の route と同じ文字が在っても、除くのは末尾の 1 つだけ
            "https://sb.example.com/credential/callback",
        ] {
            assert_eq!(
                form_url(&format!("{base}{CALLBACK_PATH}"), "id1").as_deref(),
                Some(format!("{base}/credential/form/id1").as_str()),
                "{base}"
            );
        }
        for bad in [
            "",
            "https://sb.example.com",
            "https://sb.example.com/tools",
            "https://sb.example.com/credential/callback/",
            "https://sb.example.com/credential/callback?a=1",
            "ftp://sb.example.com/credential/callback",
            "https:///credential/callback",
            "https://u:p@sb.example.com/credential/callback",
            "/credential/callback",
        ] {
            assert_eq!(form_url(bad, "id1"), None, "{bad}");
        }
    }

    #[test]
    fn interaction_without_post_is_unchanged() {
        let step = parse_step(&outcome(
            r#"{"kind":"interaction","url":"http://127.0.0.1:9/a","wait":{"type":"callback"},"context":{}}"#,
        ))
        .unwrap();
        let Step::Interaction {
            url, wait, post, ..
        } = step
        else {
            panic!("interaction で無い");
        };
        assert_eq!(url, "http://127.0.0.1:9/a");
        assert_eq!(wait, StepWait::Callback);
        assert_eq!(post, None);
    }

    /// 途中保存の値（Issue #230）: 続きの在る step だけが持て、空でない object だけを受ける。
    #[test]
    fn checkpoint_is_read_only_from_continuing_steps() {
        let of = |body: &str| checkpoint_of(&outcome(body));
        let input = |extra: &str| {
            format!(r#"{{"kind":"input","screen":{{"title":"t","fields":[]}},"context":{{}}{extra}}}"#)
        };
        assert_eq!(of(&input("")), Ok(None));
        assert_eq!(
            of(&input(r#","registration":{"a":{"b":1}}"#)),
            Ok(Some(json!({ "a": { "b": 1 } })))
        );
        for kind in [
            r#"{"kind":"interaction","url":"https://e.test/a","wait":{"type":"callback"},"context":{},"registration":{"a":1}}"#,
            r#"{"kind":"pending","retryAfterMs":1000,"context":{},"registration":{"a":1}}"#,
        ] {
            assert_eq!(of(kind), Ok(Some(json!({ "a": 1 }))), "{kind}");
        }
        for bad in ["{}", "null", "[]", "1", "\"x\""] {
            assert_eq!(
                of(&input(&format!(r#","registration":{bad}"#))),
                Err(StepError::Checkpoint),
                "{bad}"
            );
        }
        for end in [
            r#"{"kind":"failed","reason":"x","registration":{"a":1}}"#,
            r#"{"kind":"completed","target":"t","credentials":{"a":1},"registration":{"a":1}}"#,
        ] {
            assert_eq!(of(end), Err(StepError::Checkpoint), "{end}");
        }
    }

    #[test]
    fn interaction_post_is_read_in_order() {
        let step = parse_step(&outcome(
            r#"{"kind":"interaction","url":"https://login.example/submit","wait":{"type":"callback"},"context":{},"post":{"fields":{"login":"a","token":"b"}}}"#,
        ))
        .unwrap();
        let Step::Interaction {
            post: Some(fields), ..
        } = step
        else {
            panic!("post が無い");
        };
        assert_eq!(
            fields,
            vec![
                ("login".to_string(), "a".to_string()),
                ("token".to_string(), "b".to_string())
            ]
        );
    }

    #[test]
    fn interaction_post_rejects_bad_shapes() {
        fn err(body: &str) -> StepError {
            parse_step(&outcome(body)).unwrap_err()
        }
        assert_eq!(
            err(
                r#"{"kind":"interaction","url":"ftp://h/x","wait":{"type":"callback"},"context":{},"post":{"fields":{"a":"b"}}}"#
            ),
            StepError::Url
        );
        for body in [
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":{"fields":{"a":1}}}"#,
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":{"fields":{"":"x"}}}"#,
            r#"{"kind":"interaction","url":"http://login.example/s","wait":{"type":"callback"},"context":{},"post":{"fields":{"a":"b"}}}"#,
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"poll","retryAfterMs":1000},"context":{},"post":{"fields":{"a":"b"}}}"#,
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":[]}"#,
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":{}}"#,
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":{"fields":{"a":"b"},"extra":1}}"#,
        ] {
            assert_eq!(err(body), StepError::Post, "{body}");
        }
        let mut fields = String::from("{");
        for i in 0..65 {
            if i > 0 {
                fields.push(',');
            }
            fields.push_str(&format!(r#""f{i}":"x""#));
        }
        fields.push('}');
        let too_many = format!(
            r#"{{"kind":"interaction","url":"https://login.example/s","wait":{{"type":"callback"}},"context":{{}},"post":{{"fields":{fields}}}}}"#
        );
        assert_eq!(err(&too_many), StepError::Post);
        let big = "a".repeat(MAX_POST_FIELDS_BYTES);
        let too_big = format!(
            r#"{{"kind":"interaction","url":"https://login.example/s","wait":{{"type":"callback"}},"context":{{}},"post":{{"fields":{{"n":"{big}"}}}}}}"#
        );
        assert_eq!(err(&too_big), StepError::Post);
    }

    #[test]
    fn post_rewrites_action_and_hides_fields() {
        const SECRET: &str = "SYNTH-POST-VALUE";
        const ACTION: &str = "https://login.example/submit";
        let step = parse_step(&outcome(&format!(
            r#"{{"kind":"interaction","url":"{ACTION}","wait":{{"type":"callback"}},"context":{{"m":1}},"post":{{"fields":{{"login":"{SECRET}"}}}}}}"#
        )));
        let events = Events::new(Some("http://127.0.0.1:1/credential/callback".to_string()));
        let reg = Registry::default().with_events(events);
        let job = reg.create(new_reg()).unwrap();
        let id = job.registration_id.clone();
        let Applied::View(v) = reg.apply(&id, step) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Waiting);
        let action = v.action_url.clone().unwrap();
        let form_id = action
            .strip_prefix("http://127.0.0.1:1/credential/form/")
            .unwrap();
        assert_eq!(form_id.len(), 64);
        assert!(form_id.chars().all(|c| c.is_ascii_hexdigit()));
        let text = v.to_json().to_string();
        assert!(!text.contains(SECRET), "{text}");
        assert!(!text.contains(ACTION), "{text}");
        assert!(!text.contains("login"), "{text}");
        assert!(!format!("{v:?}").contains(SECRET));
        let got = reg.events().take_form(form_id, Instant::now()).unwrap();
        assert_eq!(got.action, ACTION);
        assert_eq!(got.fields, vec![("login".to_string(), SECRET.to_string())]);
        assert_eq!(reg.events().take_form(form_id, Instant::now()), None);
    }

    #[test]
    fn origin_must_match_the_static_declaration_exactly() {
        const A: Option<&str> = Some("https://provider.example");
        for ok in ["", "/", "/apps/new?state=s", "?q", "#f"] {
            assert!(origin_allowed(A, &format!("https://provider.example{ok}")));
        }
        for bad in [
            "https://other.example/apps/new",
            "https://provider.example.other.example/",
            "https://sub.provider.example/",
            "https://provider.example:443/",
            "https://provider.example:8443/",
            "https://provider.example@other.example/",
            "https://provider.example\\@other.example/",
            "https://provider.example\t.other.example/",
            "https://PROVIDER.example/",
            "http://provider.example/",
            "https:///provider.example/",
            "not a url",
        ] {
            assert!(!origin_allowed(A, bad), "{bad}");
        }
        assert!(!origin_allowed(None, "https://provider.example/"));
        assert!(!origin_allowed(None, "not a url"));
    }

    #[test]
    fn auto_submit_needs_true_and_post() {
        let auto = |extra: &str| {
            let step = parse_step(&outcome(&format!(
                r#"{{"kind":"interaction","url":"https://login.example/s","wait":{{"type":"callback"}},"context":{{}}{extra}}}"#
            )));
            let Ok(Step::Interaction { auto_submit, .. }) = step else {
                panic!("interaction で無い: {extra}");
            };
            auto_submit
        };
        const POST: &str = r#","post":{"fields":{"a":"b"}}"#;
        assert!(auto(&format!(r#"{POST},"autoSubmit":true"#)));
        assert!(!auto(POST));
        assert!(!auto(r#","autoSubmit":true"#));
        for v in ["false", "null", "1", r#""true""#, "{}"] {
            assert!(!auto(&format!(r#"{POST},"autoSubmit":{v}"#)), "{v}");
        }
    }

    #[test]
    fn post_without_callback_url_fails_registration() {
        let step = parse_step(&outcome(
            r#"{"kind":"interaction","url":"https://login.example/s","wait":{"type":"callback"},"context":{},"post":{"fields":{"a":"b"}}}"#,
        ));
        let reg = Registry::default();
        let job = reg.create(new_reg()).unwrap();
        let Applied::View(v) = reg.apply(&job.registration_id, step) else {
            panic!("view で無い");
        };
        assert_eq!(v.status, Status::Failed);
        assert_eq!(v.code, Some(code::REGISTRATION_FAILED));
        assert!(v.action_url.is_none());
    }

    fn begin_keys(request: &Value) -> Vec<String> {
        let mut keys: Vec<String> = request.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    }

    /// `begin` だけが `existing` を受け、`resume` の要求には出ない（Issue #194）。
    #[test]
    fn begin_existing_is_stdin_only_and_resume_has_none() {
        let reg = Registry::default();
        let plain = reg.create(new_reg()).unwrap();
        assert_eq!(
            begin_keys(&plain.request),
            vec!["context".to_string(), "input".to_string(), "op".to_string()]
        );
        assert!(plain.request.get("existing").is_none());
        assert_eq!(plain.request["op"], "begin");
        let stdin = String::from_utf8(plain.stdin()).unwrap();
        assert!(stdin.ends_with('\n'));
        assert!(stdin.trim_end().find("existing").is_none());

        let reg = Registry::default();
        let none = reg.create_with_existing(new_reg(), None).unwrap();
        assert_eq!(begin_keys(&none.request), begin_keys(&plain.request));
        assert!(none.request.get("existing").is_none());

        let registration = json!({
            "opaque": [1, { "k": "v" }, null],
            "nested": { "registration": "inner-is-not-lifted" }
        });
        let reg = Registry::default();
        let job = reg
            .create_with_existing(new_reg(), Some(registration.clone()))
            .unwrap();
        assert_eq!(job.request["op"], "begin");
        assert_eq!(
            begin_keys(&job.request),
            vec![
                "context".to_string(),
                "existing".to_string(),
                "input".to_string(),
                "op".to_string()
            ]
        );
        let existing = job.request.get("existing").unwrap().as_object().unwrap();
        assert_eq!(existing.len(), 1);
        assert_eq!(existing.get("registration"), Some(&registration));
        // 中身は解釈しない。内側の registration を持ち上げない。
        assert_eq!(
            job.request["existing"]["registration"]["nested"]["registration"],
            "inner-is-not-lifted"
        );
        let view = job.request.to_string();
        assert!(!view.contains("SYNTH-should-not-appear-in-view"));

        // resume は existing を引数に持たず、begin で渡した値も要求に残さない。
        let step = parse_step(&outcome(
            r#"{"kind":"input","screen":{"title":"t","fields":[{"name":"perm","label":"p","type":"select","required":true,"options":[{"value":"ro","label":"RO"}]}]},"context":{"m":1}}"#,
        ));
        let id = job.registration_id.clone();
        let Applied::View(v) = reg.apply(&id, step) else {
            panic!("view で無い");
        };
        assert!(!v.to_json().to_string().contains("opaque"));
        assert!(!v.to_json().to_string().contains("existing"));
        let mut values = Map::new();
        values.insert("perm".into(), json!("ro"));
        let resumed = reg
            .resume_input(&id, "conn-a", v.step_id.as_deref().unwrap(), &values)
            .unwrap();
        assert_eq!(resumed.request["op"], "resume");
        assert!(resumed.request.get("existing").is_none());
        let mut resume_keys: Vec<_> = resumed
            .request
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        resume_keys.sort();
        assert_eq!(
            resume_keys,
            vec!["context".to_string(), "event".to_string(), "op".to_string()]
        );
        assert!(
            !String::from_utf8(resumed.stdin())
                .unwrap()
                .contains("existing")
        );
    }
}
