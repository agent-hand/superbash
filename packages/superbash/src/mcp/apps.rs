//! MCP Apps の画面の提供（Issue #54）。
//!
//! - 道具 `tools_list`: manifest の command の一覧（名前・概要・利用可否・不可理由。宣言値）を返す。
//!   `register` の宣言の有無で絞らない（Issue #83、仕様 `docs/specs/tools-list.md`）。
//! - 道具 `register_tool`: command の名前を受け取り、画面を取る URI だけを返す。
//! - resource `ui://superbash/register`: 共通 App（公式 App SDK と `mcp-app/register.js`）。
//! - resource `ui://superbash/register?command=<名前>`: command の画面定義から superbash が作る HTML。
//!
//! 画面の HTML は URI の名前だけから作る（直前の tool call は見ない）。認証・保存・送信はしない。

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use rmcp::model::{CallToolResult, ContentBlock, MetaObject, Resource, Tool};
use serde_json::{json, Map, Value};

use super::registration::{FieldKind, Screen as StepScreen};
use crate::config::{resolve, split_seq, Command, FieldType, RegisterDef, Resolved, ScreenDef};
use crate::credential::{is_registered, CredentialError, CredentialManager, ScopeId};

pub const TOOLS_LIST: &str = "tools_list";
pub const REGISTER_TOOL: &str = "register_tool";
/// 画面の送信を受ける道具（app-only。model には見せない）。
pub const REGISTER_SUBMIT: &str = "register_submit";
/// 登録処理の状態を読む道具（app-only）。
pub const REGISTER_STATUS: &str = "register_status";
/// 登録処理を取り消す道具（app-only）。
pub const REGISTER_CANCEL: &str = "register_cancel";
/// 共通 App の固定 URI。
pub const REGISTER_URI: &str = "ui://superbash/register";
/// 設定メニューを開く道具（Issue #219）。
pub const OPEN_SETTINGS: &str = "open_settings";
/// 設定メニュー（コマンド一覧）の App の固定 URI（Issue #219）。
pub const SETTINGS_URI: &str = "ui://superbash/settings";
/// `open_settings` の `credentialStatus` の値（Issue #219）。
pub const CREDENTIAL_REGISTERED: &str = "registered";
pub const CREDENTIAL_UNREGISTERED: &str = "unregistered";
pub const CREDENTIAL_NOT_REQUIRED: &str = "not_required";
/// 読取の失敗・接続元キー無しで、確かめられない（未登録としては扱わない）。
pub const CREDENTIAL_UNKNOWN: &str = "unknown";
/// MCP Apps の HTML の MIME。
pub const APP_MIME: &str = "text/html;profile=mcp-app";
const COMMAND_QUERY: &str = "?command=";
/// 追加入力の画面の URI の query（値は `stepId`）。
const STEP_QUERY: &str = "?step=";

const APP_HTML: &str = include_str!("../../mcp-app/register.html");
const APP_JS: &str = include_str!("../../mcp-app/register.js");
/// 公式 App SDK（@modelcontextprotocol/ext-apps の dist/src/app-with-deps.js。版は mcp-app/vendor/README.md）
const SDK_JS: &str = include_str!("../../mcp-app/vendor/ext-apps-app-with-deps.js");
const SETTINGS_HTML: &str = include_str!("../../mcp-app/settings.html");
const SETTINGS_JS: &str = include_str!("../../mcp-app/settings.js");

/// 共通 App（登録画面）の resource の宣言。`resources/list` と、`open_settings` の結果の `resource_link` で同じ物を使う。
pub fn register_resource() -> Resource {
    Resource::new(REGISTER_URI, "superbash-register")
        .with_description("登録画面を表示する共通 App（MCP Apps）")
        .with_mime_type(APP_MIME)
}

// ---- 道具の定義 ----

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!("object だけを渡す"),
    }
}

pub fn tools_list_tool() -> Tool {
    Tool::new(
        TOOLS_LIST,
        "manifest のコマンド一覧を返す。各要素は name（command の名前。群の下の要素は、親から子までの名前を空白 1 つでつないだ並び）・description（概要）・available（利用できるかの宣言）・unavailable_reason（利用できない理由の宣言）。値は manifest の宣言どおりで、宣言の無い値は null（未定義）。実行も認証の判定もしない。",
        Arc::new(object(json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        }))),
    )
}

pub fn register_tool() -> Tool {
    Tool::new(
        REGISTER_TOOL,
        "command の登録画面を取る URI を返す。command には tools_list の name を渡す。結果は structuredContent.uri（text にも同じ値）だけで、その URI を resources/read に渡すと画面の HTML が返る。登録・認証・保存はしない。",
        Arc::new(object(json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "tools_list が返した command の名前"
                }
            },
            "required": ["command"],
            "additionalProperties": false
        }))),
    )
    .with_meta(MetaObject(object(json!({
        "ui": { "resourceUri": REGISTER_URI },
        // 旧い形の key（公式 SDK の registerAppTool も両方を付ける）
        "ui/resourceUri": REGISTER_URI
    }))))
}

/// 画面の送信を受ける道具。`_meta.ui.visibility` を app だけにし、Host は model へ出さない。
pub fn register_submit_tool() -> Tool {
    Tool::new(
        REGISTER_SUBMIT,
        "登録画面（共通 App）からの送信を受ける。uri には register_tool が返した URI、values には画面の欄の値を渡す。値は宣言された command の stdin だけへ渡し、結果には成否だけを返す。",
        Arc::new(object(json!({
            "type": "object",
            "properties": {
                "uri": { "type": "string" },
                "registrationId": { "type": "string" },
                "stepId": { "type": "string" },
                "values": { "type": "object", "additionalProperties": true }
            },
            "required": ["values"],
            "additionalProperties": false
        }))),
    )
    .with_meta(MetaObject(object(json!({
        "ui": { "resourceUri": REGISTER_URI, "visibility": ["app"] }
    }))))
}

/// 設定メニュー（コマンド一覧の App）を開く道具（Issue #219）。
/// `_meta.ui.entrypoints` の global は、Host が model を経ずに直接開ける事の宣言（MCP Apps の草案）。
pub fn open_settings_tool() -> Tool {
    Tool::new(
        OPEN_SETTINGS,
        "設定メニュー（コマンド一覧の画面）を開く。引数は無い。結果は structuredContent.tools で、各要素は tools_list と同じ name・description・available・unavailable_reason に、credentialStatus（最上位 command の資格情報の登録状態。registered・unregistered・not_required・unknown）を加えた物。資格情報の値・保存場所は返さない。登録・認証・実行はしない。",
        Arc::new(object(json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        }))),
    )
    .with_meta(MetaObject(object(json!({
        "ui": {
            "resourceUri": SETTINGS_URI,
            "entrypoints": [{ "type": "global" }]
        },
        // 旧い形の key（register_tool と同じ）
        "ui/resourceUri": SETTINGS_URI
    }))))
}

fn registration_id_tool(name: &'static str, description: &'static str) -> Tool {
    Tool::new(
        name,
        description,
        Arc::new(object(json!({
            "type": "object",
            "properties": { "registrationId": { "type": "string" } },
            "required": ["registrationId"],
            "additionalProperties": false
        }))),
    )
    .with_meta(MetaObject(object(json!({
        "ui": { "resourceUri": REGISTER_URI, "visibility": ["app"] }
    }))))
}

pub fn register_status_tool() -> Tool {
    registration_id_tool(
        REGISTER_STATUS,
        "登録処理の現在の状態を返す。registrationId には register_submit が返した値を渡す。結果は状態と画面に出せる値だけで、秘密は返さない。",
    )
}

pub fn register_cancel_tool() -> Tool {
    registration_id_tool(
        REGISTER_CANCEL,
        "登録処理を取り消す。registrationId には register_submit が返した値を渡す。終端の登録処理は変えずに現在の状態を返す。",
    )
}

// ---- 宣言を引く ----

fn collect<'a>(command: &'a Command, prefix: &str, out: &mut Vec<(String, &'a Command)>) {
    let name = if prefix.is_empty() {
        command.name.clone()
    } else {
        format!("{prefix} {}", command.name)
    };
    out.push((name.clone(), command));
    for child in &command.subcommands {
        collect(child, &name, out);
    }
}

/// manifest が定義する全要素（並びの名前・要素）。定義の順の深さ優先で、群も子も各 1 回。
/// `register` の宣言の有無では絞らない。
fn entries(commands: &[Command]) -> Vec<(String, &Command)> {
    let mut out = Vec::new();
    for command in commands {
        collect(command, "", &mut out);
    }
    out
}

/// 名前（空白で区切った並び）から宣言を引く。返す名前は空白を 1 つに揃えた物。
fn find<'a>(commands: &'a [Command], name: &str) -> Option<(String, &'a RegisterDef)> {
    find_node(commands, name).map(|(name, register, _)| (name, register))
}

/// `find` と同じ。宣言した要素も返す。
fn find_node<'a>(
    commands: &'a [Command],
    name: &str,
) -> Option<(String, &'a RegisterDef, &'a Command)> {
    let words = split_seq(name);
    let node = match resolve(commands, &words) {
        Resolved::Leaf { node, .. } => node,
        Resolved::Group(node) => node,
        Resolved::NotFound => return None,
    };
    node.register
        .as_ref()
        .map(|register| (words.join(" "), register, node))
}

// ---- 道具の処理 ----

fn error_result(msg: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(msg)])
}

pub fn call_tools_list(commands: &[Command], args: &Map<String, Value>) -> CallToolResult {
    if !args.is_empty() {
        return error_result("tools_list は引数を受け取らない");
    }
    let tools: Vec<Value> = entries(commands)
        .into_iter()
        .map(|(name, command)| {
            // register を宣言しない要素の利用可否・不可理由は null（未定義。true・false を推定しない）
            let register = command.register.as_ref();
            json!({
                "name": name,
                "description": command.description,
                "available": register.map(|r| r.available),
                "unavailable_reason": register.and_then(|r| r.unavailable_reason.as_deref()),
            })
        })
        .collect();
    let data = json!({ "tools": tools });
    let mut result = CallToolResult::success(vec![ContentBlock::text(data.to_string())]);
    result.structured_content = Some(data);
    result
}

/// 最上位 command の資格情報の登録状態（Issue #219）。既存の保存の軸（接続元キー・最上位 command の名前）で読む。
/// 保存が無い（manager 無し）・接続元キーが無い・読取の失敗は `unknown`（未登録としては扱わない）。
/// 読んだ値は捨て、状態の名前だけを返す。
pub fn credential_status(
    manager: Option<&CredentialManager>,
    project: Option<&str>,
    top_command: &str,
) -> &'static str {
    let (Some(manager), Some(project)) = (manager, project) else {
        return CREDENTIAL_UNKNOWN;
    };
    match manager.get(&ScopeId::Project(project.to_string()), top_command) {
        Ok(record) if is_registered(&record) => CREDENTIAL_REGISTERED,
        // 登録の途中の値だけの record（Issue #230）
        Ok(_) => CREDENTIAL_UNREGISTERED,
        Err(CredentialError::NotRegistered) => CREDENTIAL_UNREGISTERED,
        Err(CredentialError::StoreFailed) => CREDENTIAL_UNKNOWN,
    }
}

/// `open_settings` の処理（Issue #219）。既存の `call_tools_list` の結果に、各要素の `credentialStatus` を加える。
/// `register.credentialRef` を宣言しない要素は `not_required`。`project` は接続元キー（project 名。無ければ None）。
/// 成功の `content` には、設定メニューから進む登録画面（固定 URI）を MCP 標準の `resource_link` で加える（Issue #231、ADR 0007）。
pub fn call_open_settings(
    commands: &[Command],
    args: &Map<String, Value>,
    manager: Option<&CredentialManager>,
    project: Option<&str>,
) -> CallToolResult {
    if !args.is_empty() {
        return error_result("open_settings は引数を受け取らない");
    }
    let mut list = call_tools_list(commands, args);
    let Some(mut data) = list.structured_content.take() else {
        return list;
    };
    // 一覧と同じ並び（entries と同じ深さ優先）で、credentialRef を宣言した要素の最上位 command の名前を並べる
    let mut tops: Vec<Option<&str>> = Vec::new();
    for top in commands {
        let mut under = Vec::new();
        collect(top, "", &mut under);
        tops.extend(under.into_iter().map(|(_, command)| {
            command
                .register
                .as_ref()
                .is_some_and(|register| register.credential_ref.is_some())
                .then_some(top.name.as_str())
        }));
    }
    // 同じ最上位 command は 1 度だけ読む
    let mut known: Vec<(&str, &'static str)> = Vec::new();
    if let Some(Value::Array(tools)) = data.get_mut("tools") {
        for (tool, top) in tools.iter_mut().zip(tops) {
            let status = match top {
                None => CREDENTIAL_NOT_REQUIRED,
                Some(top) => match known.iter().find(|(name, _)| *name == top) {
                    Some((_, status)) => status,
                    None => {
                        let status = credential_status(manager, project, top);
                        known.push((top, status));
                        status
                    }
                },
            };
            if let Value::Object(tool) = tool {
                tool.insert("credentialStatus".into(), json!(status));
            }
        }
    }
    let mut result = CallToolResult::success(vec![
        ContentBlock::text(data.to_string()),
        ContentBlock::resource_link(register_resource()),
    ]);
    result.structured_content = Some(data);
    result
}

pub fn call_register_tool(commands: &[Command], args: &Map<String, Value>) -> CallToolResult {
    if args.keys().any(|key| key != "command") {
        return error_result("register_tool は command だけを受け取る");
    }
    let Some(name) = args
        .get("command")
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
    else {
        return error_result("command（string）が必要");
    };
    let Some((name, _)) = find(commands, name) else {
        let names: Vec<String> = entries(commands)
            .into_iter()
            .filter(|(_, command)| command.register.is_some())
            .map(|(name, _)| name)
            .collect();
        return error_result(&format!(
            "登録画面の無い command: {}。登録画面を持つ command: [{}]",
            name.trim(),
            names.join(", ")
        ));
    };
    let uri = screen_uri(&name);
    let mut result = CallToolResult::success(vec![ContentBlock::text(uri.clone())]);
    result.structured_content = Some(json!({ "uri": uri }));
    result
}

// ---- 画面の送信 ----

/// 送信の実行計画（どの葉を、どの固定引数で起動し、stdin に何を渡すか）。
pub struct Submission {
    pub command: String,
    pub args_json: String,
    pub stdin: Vec<u8>,
    /// 検査済みの初期入力（登録処理の `begin` の `input`）。
    pub input: Map<String, Value>,
    /// `register.credentialRef` の宣言。無い時は登録処理（v12）を作らない。
    pub credential_ref: Option<String>,
    /// 登録を宣言した要素の `autoSubmitOrigin`（ADR 0008）
    pub auto_submit_origin: Option<String>,
    /// 登録を宣言した要素の、解決済みの最上位 command の名前（共通の保存の軸。ADR 0001）
    pub top_command: String,
}

/// `register_submit` の引数を確かめ、実行計画を作る。誤りの文に入力値は入れない。
pub fn plan_submit(commands: &[Command], args: &Map<String, Value>) -> Result<Submission, String> {
    if args
        .keys()
        .any(|key| !matches!(key.as_str(), "uri" | "values"))
    {
        return Err("register_submit は uri と values だけを受け取る".into());
    }
    let Some(uri) = args.get("uri").and_then(Value::as_str) else {
        return Err("uri（string）が必要".into());
    };
    let Some(Target::Screen(name)) = parse_uri(uri) else {
        return Err("画面の URI では無い".into());
    };
    let (register, node) = match find_node(commands, &name) {
        Some((canonical, register, node)) if canonical == name => (register, node),
        _ => return Err("登録画面の無い command".into()),
    };
    let Some(submit) = &register.submit else {
        return Err("この画面は送信を宣言していない".into());
    };
    let Some(Value::Object(values)) = args.get("values") else {
        return Err("values（object）が必要".into());
    };
    let fields = &register.screen.fields;
    for (key, value) in values {
        let Some(field) = fields.iter().find(|field| &field.name == key) else {
            return Err("values に画面に無い欄がある".into());
        };
        let Some(text) = value.as_str() else {
            return Err("values の値は string".into());
        };
        // 選択の欄（#182）は候補の value だけを受ける。空は「選んでいない」で、必須の検査が下で拒む
        // （追加入力の画面の `validate_values` の select と同じ意味）。誤りの文に値は入れない。
        if field.ty == FieldType::Select
            && !text.is_empty()
            && !field.options.iter().any(|option| option.value == text)
        {
            return Err("values に候補に無い値がある".into());
        }
    }
    for field in fields.iter().filter(|field| field.required) {
        let filled = values
            .get(&field.name)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty());
        if !filled {
            return Err(format!("必須の欄が空: {}", field.name));
        }
    }
    let words = split_seq(&submit.command);
    let Resolved::Leaf { top, .. } = resolve(commands, &words) else {
        return Err("送信先の command が葉では無い".into());
    };
    // 保存の軸は解決で実際に通った最上位 command の名前（ADR 0001）。
    // 資格情報を保存する登録は、宣言した要素と送信先が同じ最上位に属する時だけ受ける。
    let top_command = top.name.clone();
    if register.credential_ref.is_some()
        && split_seq(&name).first().copied() != Some(top_command.as_str())
    {
        return Err("送信先の command が別の最上位 command に属する".into());
    }
    let mut stdin =
        serde_json::to_vec(values).map_err(|_| "values を直列化できない".to_string())?;
    stdin.push(b'\n');
    Ok(Submission {
        command: words.join(" "),
        args_json: Value::Object(submit.args.clone()).to_string(),
        stdin,
        input: values.clone(),
        credential_ref: register.credential_ref.clone(),
        auto_submit_origin: node.auto_submit_origin.clone(),
        top_command,
    })
}

/// `register.credentialRef` を宣言した command が 1 つでもあるか（登録処理の道具を一覧に出す条件）。
pub fn has_credential_ref(commands: &[Command]) -> bool {
    entries(commands).into_iter().any(|(_, node)| {
        node.register
            .as_ref()
            .is_some_and(|register| register.credential_ref.is_some())
    })
}

/// 送信先の command（空白 1 つでつないだ並び）の固定引数。宣言が無ければ `{}`。
pub fn submit_args_json(commands: &[Command], command: &str) -> String {
    entries(commands)
        .into_iter()
        .filter_map(|(_, node)| node.register.as_ref()?.submit.as_ref())
        .find(|submit| split_seq(&submit.command).join(" ") == command)
        .map(|submit| Value::Object(submit.args.clone()).to_string())
        .unwrap_or_else(|| "{}".to_string())
}

/// 送信の結果。成否と終了 code だけを返す（command の出力は返さない）。
pub fn submit_result(ok: bool, exit_code: Value, timed_out: bool) -> CallToolResult {
    let data = json!({ "ok": ok, "exit_code": exit_code, "timed_out": timed_out });
    let text = if ok {
        "登録した"
    } else if timed_out {
        "登録できなかった（時間切れ）"
    } else {
        "登録できなかった"
    };
    let mut result = if ok {
        CallToolResult::success(vec![ContentBlock::text(text)])
    } else {
        CallToolResult::error(vec![ContentBlock::text(text)])
    };
    result.structured_content = Some(data);
    result
}

// ---- URI ----

fn is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if is_unreserved(byte) {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// `encode` が作る形だけを戻す（それ以外の形は None）。
fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let high = hex(*bytes.get(i + 1)?)?;
                let low = hex(*bytes.get(i + 2)?)?;
                let byte = high * 16 + low;
                if is_unreserved(byte) {
                    return None;
                }
                out.push(byte);
                i += 3;
            }
            byte if is_unreserved(byte) => {
                out.push(byte);
                i += 1;
            }
            _ => return None,
        }
    }
    String::from_utf8(out).ok()
}

/// command の画面を取る URI。
pub fn screen_uri(name: &str) -> String {
    format!("{REGISTER_URI}{COMMAND_QUERY}{}", encode(name))
}

/// 追加入力の画面を取る URI（`stepId` だけから作る。画面定義・`context` は入れない）。
pub fn step_uri(step_id: &str) -> String {
    format!("{REGISTER_URI}{STEP_QUERY}{}", encode(step_id))
}

/// 追加入力の画面の URI なら `stepId` を返す（`step_uri` が作る形だけ）。
pub fn step_of(uri: &str) -> Option<String> {
    let value = uri.strip_prefix(REGISTER_URI)?.strip_prefix(STEP_QUERY)?;
    let step_id = decode(value)?;
    (!step_id.is_empty()).then_some(step_id)
}

/// 登録コマンドが返した画面定義から、追加入力の HTML を作る（全 command で共通。command ごとの分岐は無い）。
/// 定義の文字列はすべて `esc` を通し、script は入れない。形は `screen_html` と同じで、
/// 選択の欄は `<select name>`（複数は `multiple`）と `<option value>` にする。
/// 表示の宣言（Issue #230）は、在る時だけ `data-display`・`data-submit-label` として足す。
pub fn step_html(screen: &StepScreen) -> String {
    let mut h = String::new();
    h.push_str("<!doctype html>\n<html lang=\"ja\">\n<head>\n<meta charset=\"utf-8\">\n");
    h.push_str("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">\n");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = writeln!(h, "<title>{}</title>", esc(&screen.title));
    h.push_str("<style>\nbody { margin: 12px; font-family: system-ui, sans-serif; font-size: 14px; }\nh1 { font-size: 18px; margin: 0 0 8px; }\n.field { margin: 12px 0; }\nlabel { display: block; font-weight: 600; margin-bottom: 4px; }\ninput, select { box-sizing: border-box; width: 100%; padding: 6px; }\n</style>\n</head>\n<body>\n");
    let _ = writeln!(h, "<h1 id=\"title\">{}</h1>", esc(&screen.title));
    h.push_str("<form id=\"fields\" autocomplete=\"off\" data-submit=\"1\"");
    if let Some(label) = &screen.submit_label {
        let _ = write!(h, " data-submit-label=\"{}\"", esc(label));
    }
    h.push_str(">\n");
    for (i, field) in screen.fields.iter().enumerate() {
        let required = if field.required { " required" } else { "" };
        h.push_str("<div class=\"field\">\n");
        let _ = writeln!(h, "<label for=\"field-{i}\">{}</label>", esc(&field.label));
        match field.kind {
            FieldKind::Select | FieldKind::Multiselect => {
                let multiple = if field.kind == FieldKind::Multiselect {
                    " multiple"
                } else {
                    ""
                };
                let display = match field.display {
                    Some(display) => format!(" data-display=\"{}\"", display.as_str()),
                    None => String::new(),
                };
                let _ = writeln!(
                    h,
                    "<select id=\"field-{i}\" name=\"{}\"{multiple}{required}{display}>",
                    esc(&field.name)
                );
                for (value, label) in &field.options {
                    let _ = writeln!(
                        h,
                        "<option value=\"{}\">{}</option>",
                        esc(value),
                        esc(label)
                    );
                }
                h.push_str("</select>\n");
            }
            FieldKind::Text | FieldKind::Password => {
                let ty = if field.kind == FieldKind::Password {
                    "password"
                } else {
                    "text"
                };
                let _ = writeln!(
                    h,
                    "<input id=\"field-{i}\" name=\"{}\" type=\"{ty}\"{required}>",
                    esc(&field.name)
                );
            }
        }
        h.push_str("</div>\n");
    }
    h.push_str("</form>\n</body>\n</html>\n");
    h
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    App,
    Screen(String),
}

fn parse_uri(uri: &str) -> Option<Target> {
    let rest = uri.strip_prefix(REGISTER_URI)?;
    if rest.is_empty() {
        return Some(Target::App);
    }
    let value = rest.strip_prefix(COMMAND_QUERY)?;
    let name = decode(value)?;
    (!name.is_empty()).then_some(Target::Screen(name))
}

/// `resources/read` の本体。URI が指す HTML を返す。知らない URI は None。
pub fn read(commands: &[Command], uri: &str) -> Option<String> {
    if uri == SETTINGS_URI {
        return Some(settings_html().to_string());
    }
    match parse_uri(uri)? {
        Target::App => Some(app_html().to_string()),
        Target::Screen(name) => {
            let (canonical, register) = find(commands, &name)?;
            // register_tool が返す形（空白を揃えた名前）だけを受ける
            (canonical == name).then(|| {
                if register.submit.is_some() {
                    screen_html_with(&register.screen, true)
                } else {
                    screen_html(&register.screen)
                }
            })
        }
    }
}

// ---- 共通 App ----

/// 公式 SDK の末尾の `export{...}` を外し、`App` class の（minify 後の）名前を返す。
/// inline の module に置くので export は要らず、同じ module の中から名前で使う。
fn split_sdk_export(sdk: &str) -> Option<(String, String)> {
    let start = sdk.rfind("export{")?;
    let end = start + sdk[start..].find('}')? + 1;
    let list = &sdk[start + "export{".len()..end - 1];
    let app = list.split(',').map(str::trim).find_map(|item| {
        if item == "App" {
            Some(item)
        } else {
            item.strip_suffix(" as App")
        }
    })?;
    let app = app.trim();
    let valid = !app.is_empty()
        && app
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    valid.then(|| (format!("{}{}", &sdk[..start], &sdk[end..]), app.to_string()))
}

/// 公式 SDK の末尾の `export{...}` から、公開名 `public` の（minify 後の）名前を返す。
fn sdk_export_name(sdk: &str, public: &str) -> Option<String> {
    let start = sdk.rfind("export{")?;
    let end = start + sdk[start..].find('}')?;
    let suffix = format!(" as {public}");
    let name = sdk[start + "export{".len()..end]
        .split(',')
        .map(str::trim)
        .find_map(|item| {
            if item == public {
                Some(item)
            } else {
                item.strip_suffix(suffix.as_str())
            }
        })?
        .trim();
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    valid.then(|| name.to_string())
}

/// 共通 App の処理へ渡す SDK の定数。`app_const` = App class、
/// `SuperbashSdkTheme` = Host のテーマを当てる標準の helper（Issue #226。SDK は編集せず、export の名前だけを使う）。
fn sdk_bindings(app_const: &str, app_class: &str) -> String {
    let helper = |public: &str| {
        sdk_export_name(SDK_JS, public)
            .unwrap_or_else(|| panic!("同梱した App SDK に {public} の export が無い"))
    };
    format!(
        "const {app_const} = {app_class};\nconst SuperbashSdkTheme = {{ applyDocumentTheme: {}, applyHostStyleVariables: {} }};\n",
        helper("applyDocumentTheme"),
        helper("applyHostStyleVariables")
    )
}

fn build_app_html() -> String {
    let (sdk, app_class) =
        split_sdk_export(SDK_JS).expect("同梱した App SDK に App の export が無い");
    let js = APP_JS.replace("__SUPERBASH_VERSION__", env!("CARGO_PKG_VERSION"));
    // 共通 App の処理は block に入れ、SDK の（minify 後の）名前とぶつからないようにする
    let bindings = sdk_bindings("SuperbashSdkApp", &app_class);
    let module = format!("{sdk}\n{{\n{bindings}{js}}}\n");
    APP_HTML.replace("__SUPERBASH_APP_MODULE__", &module)
}

fn build_settings_html() -> String {
    let (sdk, app_class) =
        split_sdk_export(SDK_JS).expect("同梱した App SDK に App の export が無い");
    let js = APP_JS.replace("__SUPERBASH_VERSION__", env!("CARGO_PKG_VERSION"));
    // SDK の定数（App class とテーマの helper）は外の block に置く（内の block の register.js からも見える）
    let bindings = sdk_bindings("SuperbashBaseApp", &app_class);
    // 外の block: 設定メニューの処理（SuperbashSdkApp を定義する）。
    // 内の block: 共通 App の処理（register.js。変えずに置く。外の SuperbashSdkApp を使う）。
    let module = format!("{sdk}\n{{\n{bindings}{SETTINGS_JS}\n{{\n{js}}}\n}}\n");
    SETTINGS_HTML.replace("__SUPERBASH_APP_MODULE__", &module)
}

/// 設定メニューの App の HTML（Issue #219。公式 SDK・設定メニューの処理・共通 App の処理を入れた 1 枚）。
pub fn settings_html() -> &'static str {
    static HTML: OnceLock<String> = OnceLock::new();
    HTML.get_or_init(build_settings_html)
}

/// 共通 App の HTML（公式 SDK と共通の処理を inline の module に入れた 1 枚）。
pub fn app_html() -> &'static str {
    static HTML: OnceLock<String> = OnceLock::new();
    HTML.get_or_init(build_app_html)
}

// ---- 画面の HTML ----

/// HTML の文字と属性値に入れる文字列を無害にする。
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// 画面定義から HTML を作る（全 command で共通の処理。command ごとの分岐は無い）。
/// 定義の文字列はすべて `esc` を通し、script は入れない。CSP でも script と送信を止める。
pub fn screen_html(screen: &ScreenDef) -> String {
    screen_html_with(screen, false)
}

/// `screen_html` と同じ。`submit` が true なら form に送信できる印（`data-submit`）を付ける。
fn screen_html_with(screen: &ScreenDef, submit: bool) -> String {
    let mut h = String::new();
    h.push_str("<!doctype html>\n<html lang=\"ja\">\n<head>\n<meta charset=\"utf-8\">\n");
    h.push_str("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">\n");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = writeln!(h, "<title>{}</title>", esc(&screen.title));
    h.push_str("<style>\nbody { margin: 12px; font-family: system-ui, sans-serif; font-size: 14px; }\nh1 { font-size: 18px; margin: 0 0 8px; }\n.field { margin: 12px 0; }\nlabel { display: block; font-weight: 600; margin-bottom: 4px; }\ninput { box-sizing: border-box; width: 100%; padding: 6px; }\n.hint { margin: 4px 0 0; color: #555; }\n</style>\n</head>\n<body>\n");
    let _ = writeln!(h, "<h1 id=\"title\">{}</h1>", esc(&screen.title));
    if let Some(description) = &screen.description {
        let _ = writeln!(h, "<p id=\"description\">{}</p>", esc(description));
    }
    if submit {
        h.push_str("<form id=\"fields\" autocomplete=\"off\" data-submit=\"1\">\n");
    } else {
        h.push_str("<form id=\"fields\" autocomplete=\"off\">\n");
    }
    for (i, field) in screen.fields.iter().enumerate() {
        h.push_str("<div class=\"field\">\n");
        let _ = writeln!(h, "<label for=\"field-{i}\">{}</label>", esc(&field.label));
        let required = if field.required { " required" } else { "" };
        match field.ty {
            // 単一選択（#182）。形は追加入力の画面（`step_html`）の select と同じ
            FieldType::Select => {
                let _ = writeln!(
                    h,
                    "<select id=\"field-{i}\" name=\"{}\"{required}>",
                    esc(&field.name)
                );
                for option in &field.options {
                    let _ = writeln!(
                        h,
                        "<option value=\"{}\">{}</option>",
                        esc(&option.value),
                        esc(&option.label)
                    );
                }
                h.push_str("</select>\n");
            }
            FieldType::Text | FieldType::Password => {
                let ty = if field.ty == FieldType::Password {
                    "password"
                } else {
                    "text"
                };
                let _ = writeln!(
                    h,
                    "<input id=\"field-{i}\" name=\"{}\" type=\"{ty}\"{required}>",
                    esc(&field.name)
                );
            }
        }
        if let Some(description) = &field.description {
            let _ = writeln!(h, "<p class=\"hint\">{}</p>", esc(description));
        }
        h.push_str("</div>\n");
    }
    h.push_str("</form>\n</body>\n</html>\n");
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commands() -> Vec<Command> {
        serde_json::from_value(json!([
            {
                "name": "alpha",
                "description": "A",
                "tool": "t",
                "spec": { "usage": "t alpha" },
                "register": {
                    "available": false,
                    "unavailable_reason": "未登録",
                    "screen": {
                        "title": "<script>alert(1)</script> & \"x\"",
                        "description": "a < b",
                        "fields": [
                            { "name": "to\"ken", "label": "<b>Token</b>", "type": "password", "required": true, "description": "'q'" },
                            { "name": "user", "label": "User" }
                        ]
                    }
                }
            },
            {
                "name": "grp",
                "tool": "t",
                "subcommands": [
                    {
                        "name": "leaf",
                        "spec": { "usage": "t grp leaf" },
                        "register": { "available": true, "screen": { "title": "葉" } }
                    }
                ]
            },
            { "name": "plain", "tool": "t", "spec": { "usage": "t plain" } }
        ]))
        .unwrap()
    }

    #[test]
    fn app_html_embeds_sdk_and_passes_uri_as_is() {
        let html = app_html();
        assert!(!html.contains("__SUPERBASH_"), "置き換え残り");
        assert!(html.contains("const SuperbashSdkApp = "));
        assert!(html.contains("app.readServerResource({ uri })"));
        assert!(html.contains("addEventListener(\"toolresult\""));
        // 欄は外側の文書へ DOM API で作る。内側の iframe と allow-same-origin は使わない。
        assert!(!html.contains("<iframe"));
        assert!(!html.contains("allow-same-origin"));
        assert!(!html.contains("innerHTML"));
        assert!(html.contains("new DOMParser().parseFromString(htmlText, \"text/html\")"));
        assert!(html.contains("http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'"));
        // module は 1 つで、中に script の終わりは無い
        assert_eq!(html.matches("</script").count(), 1);
        assert_eq!(html.matches("<script").count(), 1);
        let (sdk, app) = split_sdk_export(SDK_JS).unwrap();
        assert!(!sdk.contains("export{"));
        assert!(!app.is_empty());
    }

    #[test]
    fn sdk_export_forms() {
        assert_eq!(
            split_sdk_export("var a=1;export{b as B,a as App};"),
            Some(("var a=1;;".to_string(), "a".to_string()))
        );
        assert_eq!(
            split_sdk_export("class App{}export{App}").map(|r| r.1),
            Some("App".to_string())
        );
        assert_eq!(split_sdk_export("var a=1;export{a as B}"), None);
        assert_eq!(split_sdk_export("var a=1;"), None);
    }

    /// Issue #226: 両方の App が、公式 SDK の標準の helper で Host のテーマ（色）を当てる。書体は変えない。
    #[test]
    fn host_theme_bindings_226() {
        assert_eq!(
            sdk_export_name(
                "var a=1;export{b as B,a as applyDocumentTheme};",
                "applyDocumentTheme"
            ),
            Some("a".to_string())
        );
        assert_eq!(
            sdk_export_name("export{applyDocumentTheme}", "applyDocumentTheme"),
            Some("applyDocumentTheme".to_string())
        );
        assert_eq!(
            sdk_export_name("export{a as XapplyDocumentTheme}", "applyDocumentTheme"),
            None
        );
        assert_eq!(sdk_export_name("var a=1;", "applyDocumentTheme"), None);
        // 同梱した SDK に、使う helper の export がある
        assert!(sdk_export_name(SDK_JS, "applyDocumentTheme").is_some());
        assert!(sdk_export_name(SDK_JS, "applyHostStyleVariables").is_some());
        for html in [app_html(), settings_html()] {
            assert!(html.contains("const SuperbashSdkTheme = { applyDocumentTheme: "));
            assert!(html.contains("SuperbashSdkTheme.applyDocumentTheme(context.theme)"));
            assert!(html.contains("SuperbashSdkTheme.applyHostStyleVariables(variables)"));
            assert!(html.contains("app.addEventListener(\"hostcontextchanged\""));
            assert!(html.contains("connected.then(() => applyHostTheme(app.getHostContext()))"));
            assert!(html.contains("var(--color-background-primary, var(--sb-bg))"));
            assert!(html.contains("var(--color-text-primary, var(--sb-text))"));
            assert!(html.contains("var(--color-border-primary, var(--sb-border))"));
            assert!(html.contains("@media (prefers-color-scheme: dark)"));
            assert!(html.contains(":root[data-theme=\"dark\"]"));
            assert_eq!(html.matches("</script").count(), 1);
        }
        // 書体は対象外: 既存の指定のままで、書体の変数は使わない
        for src in [APP_HTML, SETTINGS_HTML] {
            assert!(src.contains("font-family: system-ui, sans-serif;"));
            assert!(!src.contains("--font-"));
        }
        assert!(!APP_JS.contains("applyHostFonts"));
        // 設定メニューの表の色は、標準の変数を使う
        assert!(SETTINGS_HTML.contains("var(--color-background-tertiary, var(--sb-bg-3))"));
        assert!(SETTINGS_HTML.contains("var(--color-border-secondary, var(--sb-border))"));
    }

    #[test]
    fn step_uri_and_html() {
        use crate::mcp::registration::{FieldDisplay, FieldKind, InputField, Screen};
        let uri = step_uri("ab12");
        assert_eq!(uri, "ui://superbash/register?step=ab12");
        assert_eq!(step_of(&uri).as_deref(), Some("ab12"));
        // command の画面の URI としては読まない
        assert_eq!(parse_uri(&uri), None);
        for bad in [
            REGISTER_URI,
            "ui://superbash/register?step=",
            "ui://superbash/register?step=a&x=1",
            "ui://superbash/register?step=%2f",
            "ui://superbash/register?command=a",
            "ui://superbash/other?step=a",
        ] {
            assert_eq!(step_of(bad), None, "{bad}");
        }
        let field =
            |name: &str, label: &str, kind, required, options: &[(&str, &str)]| InputField {
                name: name.into(),
                label: label.into(),
                kind,
                required,
                options: options
                    .iter()
                    .map(|(v, l)| (v.to_string(), l.to_string()))
                    .collect(),
                display: None,
            };
        let mut screen = Screen {
            title: "<script>alert(1)</script>".into(),
            fields: vec![
                field(
                    "perm",
                    "<b>権限</b>",
                    FieldKind::Select,
                    true,
                    &[("p\"1", "<i>読取</i>"), ("p2", "書込")],
                ),
                field(
                    "scopes",
                    "範囲",
                    FieldKind::Multiselect,
                    false,
                    &[("s1", "S1"), ("s2", "S2")],
                ),
                field("note", "メモ", FieldKind::Text, false, &[]),
                field("pw", "パスワード", FieldKind::Password, true, &[]),
            ],
            submit_label: None,
        };
        let html = step_html(&screen);
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("<b>"), "{html}");
        assert!(!html.contains("<i>"), "{html}");
        assert!(html.contains("<h1 id=\"title\">&lt;script&gt;alert(1)&lt;/script&gt;</h1>"));
        assert!(html.contains("<form id=\"fields\" autocomplete=\"off\" data-submit=\"1\">"));
        assert!(html.contains("<label for=\"field-0\">&lt;b&gt;権限&lt;/b&gt;</label>"));
        assert!(
            html.contains("<select id=\"field-0\" name=\"perm\" required>"),
            "{html}"
        );
        assert!(html.contains("<option value=\"p&quot;1\">&lt;i&gt;読取&lt;/i&gt;</option>"));
        assert!(html.contains("<option value=\"p2\">書込</option>"));
        assert!(
            html.contains("<select id=\"field-1\" name=\"scopes\" multiple>"),
            "{html}"
        );
        assert!(html.contains("<option value=\"s2\">S2</option>"));
        assert!(html.contains("<input id=\"field-2\" name=\"note\" type=\"text\">"));
        assert!(html.contains("<input id=\"field-3\" name=\"pw\" type=\"password\" required>"));
        assert_eq!(html.matches("<div class=\"field\">").count(), 4);
        // 表示の宣言（Issue #230）: 無い時は属性を出さない。在る時は属性だけが増える
        assert!(!html.contains("data-display") && !html.contains("data-submit-label"));
        screen.fields[0].display = Some(FieldDisplay::List);
        screen.fields[1].display = Some(FieldDisplay::List);
        screen.submit_label = Some("次へ\"<b>".into());
        let listed = step_html(&screen);
        assert!(
            listed.contains("<select id=\"field-0\" name=\"perm\" required data-display=\"list\">"),
            "{listed}"
        );
        assert!(
            listed
                .contains("<select id=\"field-1\" name=\"scopes\" multiple data-display=\"list\">"),
            "{listed}"
        );
        assert!(listed.contains(" data-submit-label=\"次へ&quot;&lt;b&gt;\">"));
        assert_eq!(
            listed
                .replace(" data-display=\"list\"", "")
                .replace(" data-submit-label=\"次へ&quot;&lt;b&gt;\"", ""),
            html
        );
    }

    #[test]
    fn uri_round_trip_and_rejects() {
        let uri = screen_uri("grp leaf");
        assert_eq!(uri, "ui://superbash/register?command=grp%20leaf");
        assert_eq!(parse_uri(&uri), Some(Target::Screen("grp leaf".into())));
        assert_eq!(parse_uri(REGISTER_URI), Some(Target::App));
        let name = "日本 a&b=c#d";
        assert_eq!(
            parse_uri(&screen_uri(name)),
            Some(Target::Screen(name.into()))
        );
        for bad in [
            "ui://superbash/other",
            "ui://superbash/register/",
            "ui://superbash/register?",
            "ui://superbash/register?command=",
            "ui://superbash/register?command=a&x=1",
            "ui://superbash/register?command=a b",
            "ui://superbash/register?command=%2",
            "ui://superbash/register?command=%zz",
            "ui://superbash/register?command=%2f",
            "ui://superbash/register?command=%41",
            "ui://superbash/register?command=%FF",
            "ui://superbash/register?x=alpha",
            "https://superbash/register",
        ] {
            assert_eq!(parse_uri(bad), None, "{bad}");
        }
    }

    #[test]
    fn list_register_and_read() {
        let cs = commands();
        let list = call_tools_list(&cs, &Map::new());
        assert_eq!(
            list.structured_content.unwrap(),
            json!({ "tools": [
                { "name": "alpha", "description": "A", "available": false, "unavailable_reason": "未登録" },
                { "name": "grp", "description": null, "available": null, "unavailable_reason": null },
                { "name": "grp leaf", "description": null, "available": true, "unavailable_reason": null },
                { "name": "plain", "description": null, "available": null, "unavailable_reason": null }
            ]})
        );

        let args = |v: Value| object(v);
        let ok = call_register_tool(&cs, &args(json!({ "command": " grp  leaf " })));
        assert_eq!(
            ok.structured_content.unwrap(),
            json!({ "uri": "ui://superbash/register?command=grp%20leaf" })
        );
        for bad in [
            json!({}),
            json!({ "command": "" }),
            json!({ "command": 1 }),
            json!({ "command": "plain" }),
            json!({ "command": "nope" }),
            json!({ "command": "alpha", "extra": 1 }),
        ] {
            let r = call_register_tool(&cs, &args(bad.clone()));
            assert_eq!(r.is_error, Some(true), "{bad}");
            assert!(r.structured_content.is_none(), "{bad}");
        }

        assert_eq!(read(&cs, REGISTER_URI).as_deref(), Some(app_html()));
        assert!(read(&cs, &screen_uri("grp leaf"))
            .unwrap()
            .contains("<h1 id=\"title\">葉</h1>"));
        assert!(read(&cs, &screen_uri("plain")).is_none());
        assert!(read(&cs, &screen_uri("nope")).is_none());
        assert!(read(&cs, &screen_uri("grp  leaf")).is_none());
    }

    #[test]
    fn screen_html_escapes_definition_strings() {
        let cs = commands();
        let html = read(&cs, &screen_uri("alpha")).unwrap();
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("<b>"), "{html}");
        assert!(html
            .contains("<title>&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;x&quot;</title>"));
        assert!(html.contains("<p id=\"description\">a &lt; b</p>"));
        assert!(html.contains("<label for=\"field-0\">&lt;b&gt;Token&lt;/b&gt;</label>"));
        assert!(
            html.contains("<input id=\"field-0\" name=\"to&quot;ken\" type=\"password\" required>")
        );
        assert!(html.contains("<p class=\"hint\">&#39;q&#39;</p>"));
        assert!(html.contains("<input id=\"field-1\" name=\"user\" type=\"text\">"));
        assert!(html.contains("default-src 'none'"));
    }

    /// 資格情報を保存する登録は、宣言した要素と送信先が同じ最上位 command の時だけ受ける（ADR 0001）。
    #[test]
    fn submit_top_command_is_resolved_top_and_other_top_is_refused() {
        let cs: Vec<Command> = serde_json::from_value(json!([
            {
                "name": "one",
                "tool": "t",
                "register": {
                    "available": true,
                    "credentialRef": "one",
                    "screen": { "title": "1" },
                    "submit": { "command": "one reg" }
                },
                "subcommands": [ { "name": "reg", "spec": { "usage": "t one reg" } } ]
            },
            {
                "name": "two",
                "tool": "t",
                "register": {
                    "available": true,
                    "credentialRef": "two",
                    "screen": { "title": "2" },
                    "submit": { "command": "one reg" }
                },
                "subcommands": [ { "name": "leaf", "spec": { "usage": "t two leaf" } } ]
            },
            {
                "name": "three",
                "tool": "t",
                "register": {
                    "available": true,
                    "screen": { "title": "3" },
                    "submit": { "command": "one reg" }
                },
                "subcommands": [ { "name": "leaf", "spec": { "usage": "t three leaf" } } ]
            }
        ]))
        .unwrap();
        let plan = |name: &str| {
            plan_submit(
                &cs,
                &object(json!({ "uri": screen_uri(name), "values": {} })),
            )
        };

        // 同じ最上位: 保存の軸は解決で通った最上位の名前
        assert_eq!(
            plan("one").ok().map(|s| (s.top_command, s.command)),
            Some(("one".to_string(), "one reg".to_string()))
        );
        // credentialRef を宣言した登録が別の最上位の葉へ送る事は拒否する
        assert_eq!(
            plan("two").err().as_deref(),
            Some("送信先の command が別の最上位 command に属する")
        );
        // credentialRef の無い登録（保存しない経路）は従来のまま
        assert_eq!(
            plan("three").ok().map(|s| (s.credential_ref, s.command)),
            Some((None, "one reg".to_string()))
        );
    }
}

/// 初期画面の選択の欄（#182）: HTML と `register_submit` の値の検査。
#[cfg(test)]
mod initial_select_182_tests {
    use super::*;

    fn commands() -> Vec<Command> {
        serde_json::from_value(json!([
            {
                "name": "pick",
                "tool": "t",
                "register": {
                    "available": true,
                    "screen": {
                        "title": "選択",
                        "fields": [
                            {
                                "name": "registryType", "label": "<b>種別</b>", "type": "select",
                                "required": true, "description": "'h'",
                                "options": [
                                    { "value": "npmjs", "label": "npmjs" },
                                    { "value": "private-registry", "label": "Private <i>Registry</i>" },
                                    { "value": "q\"x", "label": "Q" }
                                ]
                            },
                            { "name": "registry", "label": "URL" },
                            { "name": "opt", "label": "任意", "type": "select", "options": [{ "value": "a", "label": "A" }] },
                            { "name": "pw", "label": "PW", "type": "password" }
                        ]
                    },
                    "submit": { "command": "pick reg" }
                },
                "subcommands": [ { "name": "reg", "spec": { "usage": "t pick reg" } } ]
            }
        ]))
        .unwrap()
    }

    fn plan(values: Value) -> Result<Submission, String> {
        let args = json!({ "uri": screen_uri("pick"), "values": values });
        plan_submit(&commands(), args.as_object().unwrap())
    }

    #[test]
    fn initial_screen_renders_single_select_with_escaped_options() {
        let html = read(&commands(), &screen_uri("pick")).unwrap();
        for want in [
            "<form id=\"fields\" autocomplete=\"off\" data-submit=\"1\">",
            "<label for=\"field-0\">&lt;b&gt;種別&lt;/b&gt;</label>",
            "<select id=\"field-0\" name=\"registryType\" required>",
            "<option value=\"npmjs\">npmjs</option>",
            "<option value=\"private-registry\">Private &lt;i&gt;Registry&lt;/i&gt;</option>",
            "<option value=\"q&quot;x\">Q</option>",
            "</select>\n<p class=\"hint\">&#39;h&#39;</p>",
            "<input id=\"field-1\" name=\"registry\" type=\"text\">",
            "<select id=\"field-2\" name=\"opt\">",
            "<input id=\"field-3\" name=\"pw\" type=\"password\">",
            "content=\"default-src 'none'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\"",
        ] {
            assert!(html.contains(want), "{want} が無い:\n{html}");
        }
        for banned in ["<script", "<b>", "<i>", "multiple", "field-4"] {
            assert!(!html.contains(banned), "{banned} がある:\n{html}");
        }
        assert_eq!(html.matches("<option ").count(), 4);
    }

    #[test]
    fn submit_accepts_only_declared_option_values() {
        // 候補の値は、他の欄と同じ形（string）のまま stdin と input へ入る
        let values = json!({ "registryType": "private-registry", "registry": "https://r.example" });
        let Ok(ok) = plan(values.clone()) else {
            panic!("候補の値が拒まれた");
        };
        assert_eq!(Value::Object(ok.input.clone()), values);
        assert_eq!(ok.stdin.last(), Some(&b'\n'));
        assert_eq!(serde_json::from_slice::<Value>(&ok.stdin).unwrap(), values);
        assert!(plan(json!({ "registryType": "npmjs" })).is_ok());
        assert!(plan(json!({ "registryType": "q\"x" })).is_ok());
        // 必須で無い選択の欄は、空（選んでいない）と候補の値を受ける
        assert!(plan(json!({ "registryType": "npmjs", "opt": "" })).is_ok());
        assert!(plan(json!({ "registryType": "npmjs", "opt": "a" })).is_ok());

        let err = |values: Value| plan(values).err();
        // 候補に無い値（文に値は出ない）
        for bad in [
            json!({ "registryType": "SYNTH-other" }),
            json!({ "registryType": "NPMJS" }),
            json!({ "registryType": "npmjs " }),
            json!({ "registryType": "npmjs", "opt": "SYNTH-z" }),
        ] {
            let e = err(bad.clone()).unwrap_or_else(|| panic!("{bad} が通った"));
            assert_eq!(e, "values に候補に無い値がある", "{bad}");
        }
        // 配列・数は string で無い
        for bad in [
            json!({ "registryType": ["npmjs"] }),
            json!({ "registryType": 1 }),
            json!({ "registryType": null }),
        ] {
            assert_eq!(
                err(bad.clone()).as_deref(),
                Some("values の値は string"),
                "{bad}"
            );
        }
        // 必須の選択の欄の欠け・空
        for bad in [
            json!({}),
            json!({ "registryType": "" }),
            json!({ "registry": "x" }),
        ] {
            assert_eq!(
                err(bad.clone()).as_deref(),
                Some("必須の欄が空: registryType"),
                "{bad}"
            );
        }
        // 画面に無い欄は今までどおり
        assert_eq!(
            err(json!({ "registryType": "npmjs", "other": "x" })).as_deref(),
            Some("values に画面に無い欄がある")
        );
    }
}
