//! repo 直下の `.superbash.json`（version ごとの toolset の定義）の読み込み・version の選択・
//! 既存の `ToolConfig` への正規化（agent-hand/superbash#25 の共通契約、#26）。
//! 形は superbash.schema.json と対応する。
//!
//! - 最上位は配列。1 要素が 1 version の定義で、`toolset` は tool の配列（名前付きの階層は無い）。
//! - version は定義を選ぶ key で、Git の tag を checkout する物ではない（code の固定は tool の `sha`）。
//! - file 全体を検査する。選ばれない version の誤りも失敗にする。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::config::{Command, SandboxDef, ToolConfig, ToolDef};
use crate::generate::WRAPPER_BIN;

pub const MANIFEST_PATH: &str = ".superbash.json";

/// bin の直後の予約の語（設計 3.4・6.9）。
const HELP: &str = "help";

/// 失敗の種類（試験と呼び出し側が文言に頼らず見分ける）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Read,
    Parse,
    UnknownField,
    EmptyManifest,
    EmptyToolset,
    EmptyCommands,
    InvalidVersion,
    DuplicateVersion,
    VersionNotFound,
    NoDefaultVersion,
    InvalidToolName,
    DuplicateTool,
    InvalidPath,
    InvalidSandbox,
    InvalidSha,
    ToolMismatch,
    DuplicateCommand,
    InvalidCommand,
    ReservedHelp,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Read => "read",
            ErrorCode::Parse => "parse",
            ErrorCode::UnknownField => "unknown-field",
            ErrorCode::EmptyManifest => "empty-manifest",
            ErrorCode::EmptyToolset => "empty-toolset",
            ErrorCode::EmptyCommands => "empty-commands",
            ErrorCode::InvalidVersion => "invalid-version",
            ErrorCode::DuplicateVersion => "duplicate-version",
            ErrorCode::VersionNotFound => "version-not-found",
            ErrorCode::NoDefaultVersion => "no-default-version",
            ErrorCode::InvalidToolName => "invalid-tool-name",
            ErrorCode::DuplicateTool => "duplicate-tool",
            ErrorCode::InvalidPath => "invalid-path",
            ErrorCode::InvalidSandbox => "invalid-sandbox",
            ErrorCode::InvalidSha => "invalid-sha",
            ErrorCode::ToolMismatch => "tool-mismatch",
            ErrorCode::DuplicateCommand => "duplicate-command",
            ErrorCode::InvalidCommand => "invalid-command",
            ErrorCode::ReservedHelp => "reserved-help",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ManifestError {
    pub code: ErrorCode,
    pub message: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            ".superbash.json: {} [{}]",
            self.message,
            self.code.as_str()
        )
    }
}

impl std::error::Error for ManifestError {}

type R<T> = Result<T, ManifestError>;

fn fail<T>(code: ErrorCode, message: impl Into<String>) -> R<T> {
    Err(ManifestError {
        code,
        message: message.into(),
    })
}

/// 1 version の定義。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionDef {
    /// 定義を選ぶ key（Git の tag ではない）
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub owner: Option<Value>,
    /// tool の配列（1 version に 1 つの集合。名前は付けない）
    pub toolset: Vec<ToolEntry>,
}

/// `toolset[]` の 1 つ。`name` が `tools/<name>/` と bin の名前になり、commands の tool の参照先になる。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolEntry {
    pub name: String,
    pub entry: String,
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub sandbox: Option<SandboxDef>,
    /// 任意。この tool だけを同じ repo の指定 commit から取る時の、完全な Git commit SHA
    #[serde(default)]
    pub sha: Option<String>,
    pub commands: Vec<Command>,
}

/// 検査済みの `.superbash.json`。
#[derive(Debug, Clone)]
pub struct Manifest {
    versions: Vec<VersionDef>,
}

/// 選んだ 1 version を既存の形へ直した物。
#[derive(Debug, Clone)]
pub struct Normalized {
    /// 選ばれた version（file に書いてある値のまま）
    pub version: String,
    /// 既存の wrapper・generate が読む形（検査済み）
    pub config: ToolConfig,
    /// sha を持つ tool だけ。key は tool の名前、値は検査済みの完全な SHA（取得層へ渡す）
    pub shas: BTreeMap<String, String>,
}

impl Normalized {
    /// 生成用の内部 `.manifest/toolconfig.json` の中身（sha は入らない。options は書いた順）。
    pub fn toolconfig_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(&self.config)
    }
}

impl Manifest {
    /// `<dir>/.superbash.json` を読む。
    pub fn load(dir: &Path) -> R<Self> {
        Self::load_file(&dir.join(MANIFEST_PATH))
    }

    /// 指定の file を読む。symlink と通常の file でない物は読まない（置き場の外へ出ない為）。
    pub fn load_file(path: &Path) -> R<Self> {
        let read_err = |e: std::io::Error| ManifestError {
            code: ErrorCode::Read,
            message: format!("{} を読めない: {e}", path.display()),
        };
        let meta = std::fs::symlink_metadata(path).map_err(read_err)?;
        if !meta.file_type().is_file() {
            return fail(
                ErrorCode::Read,
                format!(
                    "{} は通常の file ではない（symlink は読まない）",
                    path.display()
                ),
            );
        }
        let text = std::fs::read_to_string(path).map_err(read_err)?;
        Self::parse(&text).map_err(|e| ManifestError {
            code: e.code,
            message: format!("{}: {}", path.display(), e.message),
        })
    }

    /// 文字列から読み、file 全体を検査する。
    pub fn parse(text: &str) -> R<Self> {
        let raw: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(e) => return fail(ErrorCode::Parse, format!("JSON として読めない: {e}")),
        };
        let Some(items) = raw.as_array() else {
            return fail(ErrorCode::Parse, "最上位は配列");
        };
        if items.is_empty() {
            return fail(ErrorCode::EmptyManifest, "version の定義が 1 つも無い");
        }
        check_unknown_fields(items)?;
        // options の書いた順を保つ為、Value からではなく文字列から型へ読む。
        let versions: Vec<VersionDef> = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(e) => return fail(ErrorCode::Parse, format!("形が不正: {e}")),
        };
        let m = Manifest { versions };
        m.validate()?;
        Ok(m)
    }

    /// 書いてある version（書いた順）。
    pub fn versions(&self) -> impl Iterator<Item = &str> {
        self.versions.iter().map(|d| d.version.as_str())
    }

    fn validate(&self) -> R<()> {
        let mut keys = BTreeSet::new();
        for d in &self.versions {
            let v = d.version.as_str();
            if v.is_empty() || v.chars().any(char::is_whitespace) {
                return fail(
                    ErrorCode::InvalidVersion,
                    format!("version が空か、空白を含む: {v:?}"),
                );
            }
            if !keys.insert(version_key(v)) {
                return fail(
                    ErrorCode::DuplicateVersion,
                    format!("version が重複（先頭の v の有無だけの違いも同じ版）: {v}"),
                );
            }
        }
        for d in &self.versions {
            check_version(d)?;
        }
        Ok(())
    }

    /// version を選ぶ。
    /// 明示: 先頭の `v` を 1 つ外すのは残りが SemVer の時だけ（`v0.1.1` と `0.1.1` は同じ版。`vnext` と `next` は別）。
    /// 省略: SemVer の版の最新。安定版を優先し、安定版が無ければ最新の prerelease。
    /// SemVer でない版は明示でしか選べない。build metadata だけが違う版が候補にあれば重複で失敗にする。
    pub fn select(&self, want: Option<&str>) -> R<&VersionDef> {
        select_version(&self.versions, want)
    }

    /// version を選び、既存の `ToolConfig` へ正規化する。`name` は toolset の名前（生成する package の名前の元）。
    /// commands は toolset の並び順、その中は各 tool の commands の並び順で連結し、
    /// 上の要素の `tool` は所属する tool の名前にする。sha は `ToolConfig` に入れず `shas` で返す。
    pub fn normalize(&self, name: &str, want: Option<&str>) -> R<Normalized> {
        let def = self.select(want)?;
        let mut tools = BTreeMap::new();
        let mut shas = BTreeMap::new();
        let mut commands = Vec::new();
        for t in &def.toolset {
            tools.insert(
                t.name.clone(),
                ToolDef {
                    entry: t.entry.clone(),
                    module: t.module.clone(),
                    sandbox: t.sandbox.clone(),
                },
            );
            if let Some(sha) = &t.sha {
                shas.insert(t.name.clone(), sha.to_ascii_lowercase());
            }
            for c in &t.commands {
                let mut c = c.clone();
                c.tool = Some(t.name.clone());
                commands.push(c);
            }
        }
        let config = ToolConfig {
            schema: None,
            name: name.to_string(),
            description: def.description.clone(),
            owner: def.owner.clone(),
            tools,
            commands,
        };
        // 既存の検査も通す（旧形式と同じ規則で読める事の保証）。
        if let Err(e) = config.validate() {
            return fail(ErrorCode::InvalidCommand, format!("{e:#}"));
        }
        Ok(Normalized {
            version: def.version.clone(),
            config,
            shas,
        })
    }
}

/// version で選べる要素（定義の `.superbash.json` と、利用側の参照が同じ規則で選ぶ）。
pub trait Versioned {
    fn version(&self) -> &str;
}

impl Versioned for VersionDef {
    fn version(&self) -> &str {
        &self.version
    }
}

/// version の選択の本体（規則は [`Manifest::select`] の説明のとおり）。
pub fn select_version<'a, T: Versioned>(items: &'a [T], want: Option<&str>) -> R<&'a T> {
    if let Some(w) = want {
        let key = version_key(w);
        return match items.iter().find(|d| version_key(d.version()) == key) {
            Some(d) => Ok(d),
            None => fail(
                ErrorCode::VersionNotFound,
                format!(
                    "version {w} が無い（ある版: {}）",
                    items
                        .iter()
                        .map(|d| d.version())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        };
    }
    let sem: Vec<(SemVer, &T)> = items
        .iter()
        .filter_map(|d| SemVer::parse(version_key(d.version())).map(|s| (s, d)))
        .collect();
    // build metadata だけが違う版は順位が同じなので、重複として誤り（契約 3.1）。
    for (i, (a, da)) in sem.iter().enumerate() {
        if let Some((_, db)) = sem[i + 1..]
            .iter()
            .find(|(b, _)| a.precedence(b) == Ordering::Equal)
        {
            return fail(
                ErrorCode::DuplicateVersion,
                format!(
                    "version が build metadata だけの違いで重複（省略では選べない。明示する）: {} と {}",
                    da.version(),
                    db.version()
                ),
            );
        }
    }
    let stable = sem.iter().any(|(s, _)| s.is_stable());
    match sem
        .iter()
        .filter(|(s, _)| s.is_stable() == stable)
        .max_by(|a, b| a.0.precedence(&b.0))
    {
        Some((_, d)) => Ok(d),
        None => fail(
            ErrorCode::NoDefaultVersion,
            "SemVer の version が無いので、version の省略では選べない（明示する）",
        ),
    }
}

/// 選択と正規化の結果（契約 6 章の I/F。取得・生成の層へ渡す形）。
#[derive(Debug, Clone)]
pub struct Selected {
    /// 選んだ要素の version（記載のまま）
    pub version: String,
    /// 正規化した内部の toolconfig（生成 package の .manifest/toolconfig.json に書く内容）
    pub toolconfig: Value,
    /// 検査済みの同じ物
    pub config: ToolConfig,
    /// tool の名前 → 小文字 40 桁の SHA（sha のある tool だけ）
    pub shas: BTreeMap<String, String>,
}

/// text = `.superbash.json` の文面、name = 内部 toolconfig の name（package の名前）、version = 明示の選択キー。
/// 失敗は `ManifestError`（`anyhow::Error::downcast_ref` で code を取れる）。
pub fn select(text: &str, name: &str, version: Option<&str>) -> anyhow::Result<Selected> {
    let n = Manifest::parse(text)?.normalize(name, version)?;
    let toolconfig = serde_json::to_value(&n.config)?;
    Ok(Selected {
        version: n.version,
        toolconfig,
        config: n.config,
        shas: n.shas,
    })
}

/// version 要素・tool・sandbox の知らない key を拒む（形の合わない所は型の読み込みが報告する）。
fn check_unknown_fields(items: &[Value]) -> R<()> {
    fn deny(o: &serde_json::Map<String, Value>, known: &[&str], at: &str) -> R<()> {
        match o.keys().find(|k| !known.contains(&k.as_str())) {
            Some(k) => fail(ErrorCode::UnknownField, format!("{at} に知らない key: {k}")),
            None => Ok(()),
        }
    }
    for (i, item) in items.iter().enumerate() {
        let Some(o) = item.as_object() else { continue };
        deny(
            o,
            &["version", "description", "owner", "toolset"],
            &format!("[{i}]"),
        )?;
        let Some(tools) = o.get("toolset").and_then(Value::as_array) else {
            continue;
        };
        for (j, tool) in tools.iter().enumerate() {
            let Some(t) = tool.as_object() else { continue };
            let at = format!("[{i}].toolset[{j}]");
            deny(
                t,
                &["name", "entry", "module", "sandbox", "sha", "commands"],
                &at,
            )?;
            if let Some(sb) = t.get("sandbox").and_then(Value::as_object) {
                deny(sb, &["write", "network"], &format!("{at}.sandbox"))?;
            }
        }
    }
    Ok(())
}

fn check_version(d: &VersionDef) -> R<()> {
    let at = format!("version {}", d.version);
    if d.owner.as_ref().is_some_and(|o| !o.is_object()) {
        return fail(ErrorCode::Parse, format!("{at}: owner は object"));
    }
    if d.toolset.is_empty() {
        return fail(ErrorCode::EmptyToolset, format!("{at}: toolset が空"));
    }
    let mut tools = BTreeSet::new();
    let mut tops = BTreeSet::new();
    for t in &d.toolset {
        check_tool(t, &at)?;
        if !tools.insert(t.name.as_str()) {
            return fail(
                ErrorCode::DuplicateTool,
                format!("{at}: tool の名前が重複: {}", t.name),
            );
        }
        for c in &t.commands {
            if !tops.insert(c.name.as_str()) {
                return fail(
                    ErrorCode::DuplicateCommand,
                    format!("{at}: command の名前が tool をまたいで重複: {}", c.name),
                );
            }
        }
    }
    Ok(())
}

fn check_tool(t: &ToolEntry, at: &str) -> R<()> {
    let name = t.name.as_str();
    if !is_tool_name(name) {
        return fail(
            ErrorCode::InvalidToolName,
            format!(
                "{at}: tool の name の形が不正（path の 1 要素。空・`.`・`..`・`/`・`\\`・空白は不可）: {name:?}"
            ),
        );
    }
    if name == WRAPPER_BIN {
        return fail(
            ErrorCode::InvalidToolName,
            format!("{at}: tool の name に {WRAPPER_BIN} は使えない（予約）"),
        );
    }
    let at = format!("{at} の tool {name}");
    check_rel_path("entry", &t.entry, &at)?;
    if let Some(m) = &t.module {
        check_rel_path("module", m, &at)?;
    }
    if let Some(sb) = &t.sandbox {
        for p in &sb.write {
            if let Err(e) = crate::sandbox::check_path_form(p) {
                return fail(
                    ErrorCode::InvalidSandbox,
                    format!("{at}: sandbox.write: {e:#}"),
                );
            }
        }
    }
    if let Some(sha) = &t.sha
        && !is_full_sha(sha)
    {
        return fail(
            ErrorCode::InvalidSha,
            format!("{at}: sha は完全な Git commit SHA（16 進の 40 桁）だけ"),
        );
    }
    if t.commands.is_empty() {
        return fail(ErrorCode::EmptyCommands, format!("{at}: commands が空"));
    }
    for c in &t.commands {
        if let Some(other) = c.tool.as_deref().filter(|x| *x != name) {
            return fail(
                ErrorCode::ToolMismatch,
                format!(
                    "{at}: command {} の tool {other} が所属する tool の name と違う",
                    c.name
                ),
            );
        }
    }
    check_siblings(&t.commands, "", &at)?;
    for c in &t.commands {
        // bin の直後の語。spec.subcommand があればそれ、無ければ 1 段目の子の名前。
        match c.spec.as_ref().and_then(|s| s.subcommand.as_deref()) {
            Some(HELP) => {
                return fail(
                    ErrorCode::ReservedHelp,
                    format!(
                        "{at}: command {} の spec.subcommand に help は使えない（予約）",
                        c.name
                    ),
                );
            }
            Some(_) => {}
            None => {
                if c.subcommands.iter().any(|s| s.name == HELP) {
                    return fail(
                        ErrorCode::ReservedHelp,
                        format!(
                            "{at}: command {} の子の名前に help は使えない（bin の直後の予約）",
                            c.name
                        ),
                    );
                }
            }
        }
    }
    Ok(())
}

/// 既存の `config::check_siblings` と同じ規則（失敗の種類を分ける）。
fn check_siblings(siblings: &[Command], path: &str, at: &str) -> R<()> {
    let mut seen = BTreeSet::new();
    for c in siblings {
        let full = if path.is_empty() {
            c.name.clone()
        } else {
            format!("{path} {}", c.name)
        };
        if c.name.is_empty() || c.name.chars().any(char::is_whitespace) {
            return fail(
                ErrorCode::InvalidCommand,
                format!("{at}: name に空白を含められない（空も不可）: {full:?}"),
            );
        }
        if !seen.insert(c.name.as_str()) {
            return fail(
                ErrorCode::DuplicateCommand,
                format!("{at}: command の名前が重複: {full}"),
            );
        }
        if !path.is_empty() && c.spec.as_ref().is_some_and(|s| s.subcommand.is_some()) {
            return fail(
                ErrorCode::InvalidCommand,
                format!("{at}: spec.subcommand は上の要素だけ: {full}"),
            );
        }
        if !c.is_group() && c.spec.is_none() {
            return fail(
                ErrorCode::InvalidCommand,
                format!("{at}: 葉の要素に spec が必要: {full}"),
            );
        }
        check_siblings(&c.subcommands, &full, at)?;
    }
    Ok(())
}

fn is_tool_name(n: &str) -> bool {
    !n.is_empty()
        && n != "."
        && n != ".."
        && !n
            .chars()
            .any(|c| matches!(c, '/' | '\\') || c.is_whitespace() || c.is_control())
}

/// `tools/<name>/` からの相対 path。空・絶対・`..` の区間は置き場の外へ出るので拒む。
fn check_rel_path(what: &str, p: &str, at: &str) -> R<()> {
    if p.is_empty() || p.starts_with('/') || p.split('/').any(|s| s == "..") {
        return fail(
            ErrorCode::InvalidPath,
            format!("{at}: {what} は tools/<name>/ からの相対 path（空・絶対・.. は不可）: {p:?}"),
        );
    }
    Ok(())
}

/// 完全な Git commit SHA（16 進の 40 桁。大文字も可で、正規化で小文字にする。契約 3 章）。
pub fn is_full_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// 比較用の key。先頭の `v` を 1 つ外すのは、外した残りが SemVer 2.0.0 として読める時だけ
/// （契約 3.1。`vnext` と `next` は別の物で、SemVer でない version は別の文字列に変えない）。
pub(crate) fn version_key(v: &str) -> &str {
    match v.strip_prefix('v') {
        Some(rest) if SemVer::parse(rest).is_some() => rest,
        _ => v,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PreId {
    /// 数字だけの識別子（英字入りより低い）
    Num(u64),
    Text(String),
}

/// SemVer 2.0.0。build metadata は形だけ検査し、順位には使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    core: [u64; 3],
    pre: Vec<PreId>,
}

impl SemVer {
    pub fn parse(s: &str) -> Option<Self> {
        let (rest, build) = match s.split_once('+') {
            Some((a, b)) => (a, Some(b)),
            None => (s, None),
        };
        if build.is_some_and(|b| !b.split('.').all(is_ident)) {
            return None;
        }
        let (core_text, pre_text) = match rest.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (rest, None),
        };
        let mut nums = core_text.split('.');
        let mut core = [0u64; 3];
        for slot in &mut core {
            *slot = parse_num(nums.next()?)?;
        }
        if nums.next().is_some() {
            return None;
        }
        let mut pre = Vec::new();
        for id in pre_text.into_iter().flat_map(|p| p.split('.')) {
            if !is_ident(id) {
                return None;
            }
            if id.bytes().all(|b| b.is_ascii_digit()) {
                pre.push(PreId::Num(parse_num(id)?));
            } else {
                pre.push(PreId::Text(id.to_string()));
            }
        }
        Some(SemVer { core, pre })
    }

    pub fn is_stable(&self) -> bool {
        self.pre.is_empty()
    }

    /// SemVer の順位（build metadata は見ない）。
    pub fn precedence(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

fn is_ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// 数字だけ・先頭の 0 無し（`0` は可）。
fn parse_num(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return None;
    }
    s.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(versions: &[&str]) -> String {
        let items: Vec<String> = versions
            .iter()
            .map(|v| {
                format!(
                    r#"{{"version":"{v}","toolset":[{{"name":"x","entry":"main.js","commands":[{{"name":"c","spec":{{}}}}]}}]}}"#
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    fn pick(versions: &[&str], want: Option<&str>) -> Result<String, ErrorCode> {
        Manifest::parse(&doc(versions))
            .and_then(|m| m.select(want).map(|d| d.version.clone()))
            .map_err(|e| e.code)
    }

    fn ok(v: &str) -> Result<String, ErrorCode> {
        Ok(v.to_string())
    }

    #[test]
    fn default_is_latest_stable_semver() {
        assert_eq!(
            pick(&["0.1.0", "0.10.0", "0.9.0", "1.0.0-rc.1", "nightly"], None),
            ok("0.10.0")
        );
        assert_eq!(pick(&["0.2.0", "v0.3.0", "0.1.0"], None), ok("v0.3.0"));
    }

    #[test]
    fn default_falls_back_to_latest_prerelease() {
        let all = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
        ];
        assert_eq!(pick(&all, None), ok("1.0.0-rc.1"));
        assert_eq!(pick(&all[..5], None), ok("1.0.0-beta.11"));
        assert_eq!(pick(&all[..3], None), ok("1.0.0-alpha.beta"));
        assert_eq!(pick(&["1.0.0-1", "1.0.0-alpha"], None), ok("1.0.0-alpha"));
        assert_eq!(pick(&["nightly", "1.0.0-rc.1"], None), ok("1.0.0-rc.1"));
    }

    #[test]
    fn explicit_version_ignores_one_leading_v() {
        assert_eq!(pick(&["v0.1.1", "0.2.0"], Some("0.1.1")), ok("v0.1.1"));
        assert_eq!(pick(&["0.1.1"], Some("v0.1.1")), ok("0.1.1"));
        assert_eq!(pick(&["nightly", "0.1.0"], Some("nightly")), ok("nightly"));
        assert_eq!(
            pick(&["nightly"], Some("vnightly")),
            Err(ErrorCode::VersionNotFound)
        );
        assert_eq!(
            pick(&["vnightly"], Some("nightly")),
            Err(ErrorCode::VersionNotFound)
        );
        assert_eq!(pick(&["vnightly"], Some("vnightly")), ok("vnightly"));
        for (versions, want) in [
            (&["0.1.1"][..], "vv0.1.1"),
            (&["V1.0.0"][..], "1.0.0"),
            (&["0.1.1"][..], "0.1"),
            (&["0.3.0-rc.1"][..], "0.3.0"),
            (&["0.1.1"][..], ""),
        ] {
            assert_eq!(
                pick(versions, Some(want)),
                Err(ErrorCode::VersionNotFound),
                "{want}"
            );
        }
    }

    #[test]
    fn duplicate_non_semver_and_build_ties_are_errors() {
        assert_eq!(
            pick(&["0.1.1", "v0.1.1"], Some("0.1.1")),
            Err(ErrorCode::DuplicateVersion)
        );
        assert_eq!(
            pick(&["nightly", "nightly"], Some("nightly")),
            Err(ErrorCode::DuplicateVersion)
        );
        assert_eq!(
            pick(&["nightly", "01.0.0", "1.0"], None),
            Err(ErrorCode::NoDefaultVersion)
        );
        assert_eq!(
            pick(&["1.0.0+a", "1.0.0+b", "0.9.0"], None),
            Err(ErrorCode::DuplicateVersion)
        );
        assert_eq!(
            pick(&["1.0.0+a", "1.0.0+b"], Some("1.0.0+b")),
            ok("1.0.0+b")
        );
        assert_eq!(
            pick(&["1.0.0+a", "1.0.0+b", "1.1.0"], None),
            Err(ErrorCode::DuplicateVersion)
        );
        // SemVer でない物は v を外さないので、別の版として並べられる
        assert_eq!(
            pick(&["vnightly", "nightly"], Some("nightly")),
            ok("nightly")
        );
        assert_eq!(
            pick(&["vnightly", "nightly"], Some("vnightly")),
            ok("vnightly")
        );
        // `v` だけは SemVer でない 1 つの version（v を外さない）
        assert_eq!(pick(&["v"], None), Err(ErrorCode::NoDefaultVersion));
        assert_eq!(pick(&["v"], Some("v")), ok("v"));
        assert_eq!(pick(&[""], None), Err(ErrorCode::InvalidVersion));
        assert_eq!(pick(&["1.0 .0"], None), Err(ErrorCode::InvalidVersion));
    }

    #[test]
    fn normalize_sets_tool_pointer_keeps_order_and_separates_sha() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let upper = sha.to_ascii_uppercase();
        let text = format!(
            r#"[{{"version":"1.0.0","toolset":[
              {{"name":"b","entry":"m.js","sha":"{upper}","commands":[{{"name":"c","spec":{{"in":{{"options":{{
                "zeta":{{"flag":"--zeta","type":"boolean"}},"alpha":{{"flag":"--alpha","type":"string"}}}}}}}}}}]}},
              {{"name":"a","entry":"m.js","commands":[{{"name":"d","tool":"a","spec":{{}}}}]}}]}}]"#
        );
        let n = Manifest::parse(&text)
            .unwrap()
            .normalize("ts", None)
            .unwrap();
        assert_eq!(n.version, "1.0.0");
        assert_eq!(n.config.name, "ts");
        let cmds: Vec<(&str, &str)> = n
            .config
            .commands
            .iter()
            .map(|c| (c.name.as_str(), c.tool_name()))
            .collect();
        assert_eq!(cmds, [("c", "b"), ("d", "a")]);
        let keys: Vec<&str> = n.config.commands[0]
            .spec
            .as_ref()
            .unwrap()
            .input
            .options
            .iter()
            .map(|(k, _)| k)
            .collect();
        assert_eq!(keys, ["zeta", "alpha"]);
        assert_eq!(n.shas.len(), 1);
        assert_eq!(n.shas["b"], sha);
        let json = n.toolconfig_json().unwrap();
        assert!(!json.contains("sha"), "{json}");
        assert!(json.find("zeta").unwrap() < json.find("alpha").unwrap());
    }

    #[test]
    fn tool_name_is_one_path_component_and_sha_is_40_hex() {
        for (n, ok) in [
            ("a", true),
            ("-a", true),
            (".a", true),
            ("a.b_c-d", true),
            ("", false),
            (".", false),
            ("..", false),
            ("a/b", false),
            ("a\\b", false),
            ("a b", false),
        ] {
            assert_eq!(is_tool_name(n), ok, "{n:?}");
        }
        assert!(is_full_sha(&"aB".repeat(20)));
        for s in [
            "a".repeat(39),
            "a".repeat(41),
            "a".repeat(64),
            "g".repeat(40),
        ] {
            assert!(!is_full_sha(&s), "{s}");
        }
        assert!(!is_full_sha("main"));
    }

    #[test]
    fn load_file_rejects_symlink_and_missing() {
        let dir = std::env::temp_dir().join(format!("superbash-json-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(Manifest::load(&dir).unwrap_err().code, ErrorCode::Read);
        std::fs::write(dir.join("real.json"), doc(&["1.0.0"])).unwrap();
        assert!(Manifest::load_file(&dir.join("real.json")).is_ok());
        std::os::unix::fs::symlink(dir.join("real.json"), dir.join(MANIFEST_PATH)).unwrap();
        assert_eq!(Manifest::load(&dir).unwrap_err().code, ErrorCode::Read);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
