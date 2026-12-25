//! 利用側 repo の root の `.superbash.json`（#36。本体を指す参照の集合）の読み込みと version の選択。
//!
//! - 最上位は配列。1 要素が 1 version で、`toolset` は `{name, source, path?}` の配列。
//! - command の詳細（entry・module・sandbox・commands など）は書かない。取得先の定義を使う（二重管理しない）。
//!   詳細を書いた旧の形は誤り（旧へ落とさない）。
//! - version の選択は `manifest::select_version`（定義側と同じ規則）を使う。
//! - file 全体を検査する。選ばれない version の誤りも失敗にする。

use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};

use crate::fetch::parse_spec;
use crate::manifest::{self, Versioned, select_version, version_key};
use crate::toolset_spec::ToolsetSpec;

/// 旧の利用側の形（command の詳細）だけにある key。
const LEGACY_KEYS: [&str; 5] = ["entry", "module", "sandbox", "sha", "commands"];

/// 失敗の種類（試験と呼び出し側が文言に頼らず見分ける）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerErrorCode {
    Parse,
    UnknownField,
    LegacySchema,
    EmptyManifest,
    EmptyToolset,
    InvalidVersion,
    DuplicateVersion,
    VersionNotFound,
    NoDefaultVersion,
    InvalidName,
    DuplicateName,
    InvalidSource,
    InvalidPath,
}

impl ConsumerErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ConsumerErrorCode::Parse => "parse",
            ConsumerErrorCode::UnknownField => "unknown-field",
            ConsumerErrorCode::LegacySchema => "legacy-schema",
            ConsumerErrorCode::EmptyManifest => "empty-manifest",
            ConsumerErrorCode::EmptyToolset => "empty-toolset",
            ConsumerErrorCode::InvalidVersion => "invalid-version",
            ConsumerErrorCode::DuplicateVersion => "duplicate-version",
            ConsumerErrorCode::VersionNotFound => "version-not-found",
            ConsumerErrorCode::NoDefaultVersion => "no-default-version",
            ConsumerErrorCode::InvalidName => "invalid-name",
            ConsumerErrorCode::DuplicateName => "duplicate-name",
            ConsumerErrorCode::InvalidSource => "invalid-source",
            ConsumerErrorCode::InvalidPath => "invalid-path",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsumerError {
    pub code: ConsumerErrorCode,
    pub message: String,
}

impl fmt::Display for ConsumerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "利用側の {}: {} [{}]",
            manifest::MANIFEST_PATH,
            self.message,
            self.code.as_str()
        )
    }
}

impl std::error::Error for ConsumerError {}

type R<T> = Result<T, ConsumerError>;

fn fail<T>(code: ConsumerErrorCode, message: impl Into<String>) -> R<T> {
    Err(ConsumerError {
        code,
        message: message.into(),
    })
}

/// 本体を指す参照の 1 つ。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ToolsetSource {
    /// toolset の名前
    pub name: String,
    /// 取得先の GitHub の owner
    pub owner: String,
    /// 取得先の GitHub の repo
    pub repo: String,
    /// 取得先の repo の中の相対 path（無ければ root）
    pub path: Option<String>,
}

/// 1 version の参照の集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerVersion {
    /// 選択キー（記載のまま。Git の tag ではない）
    pub version: String,
    pub toolset: Vec<ToolsetSource>,
}

impl Versioned for ConsumerVersion {
    fn version(&self) -> &str {
        &self.version
    }
}

/// 検査済みの利用側の `.superbash.json`。
#[derive(Debug, Clone)]
pub struct ConsumerManifest {
    versions: Vec<ConsumerVersion>,
}

impl ConsumerManifest {
    pub fn parse(text: &str) -> R<Self> {
        let value: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(e) => {
                return fail(
                    ConsumerErrorCode::Parse,
                    format!("JSON として読めない: {e}"),
                );
            }
        };
        let Some(items) = value.as_array() else {
            return fail(ConsumerErrorCode::Parse, "最上位が配列でない");
        };
        if items.is_empty() {
            return fail(ConsumerErrorCode::EmptyManifest, "version の要素が無い");
        }
        let mut seen = BTreeSet::new();
        let mut versions = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let at = format!("[{i}]");
            let o = object(item, &at)?;
            deny(o, &["version", "description", "owner", "toolset"], &at)?;
            let version = string(o, "version", &at)?;
            check_version(version, &at)?;
            if !seen.insert(version_key(version).to_string()) {
                return fail(
                    ConsumerErrorCode::DuplicateVersion,
                    format!("{at}: version が重複: {version}"),
                );
            }
            let Some(tools) = o.get("toolset").and_then(Value::as_array) else {
                return fail(
                    ConsumerErrorCode::Parse,
                    format!("{at}: toolset が配列でない"),
                );
            };
            if tools.is_empty() {
                return fail(
                    ConsumerErrorCode::EmptyToolset,
                    format!("{at}: toolset が空"),
                );
            }
            let mut names = BTreeSet::new();
            let mut toolset = Vec::new();
            for (j, tool) in tools.iter().enumerate() {
                let at = format!("[{i}].toolset[{j}]");
                let src = parse_source(object(tool, &at)?, &at)?;
                if !names.insert(src.name.clone()) {
                    return fail(
                        ConsumerErrorCode::DuplicateName,
                        format!("{at}: name が重複: {}", src.name),
                    );
                }
                toolset.push(src);
            }
            versions.push(ConsumerVersion {
                version: version.to_string(),
                toolset,
            });
        }
        Ok(ConsumerManifest { versions })
    }

    /// 記載の順の version。
    pub fn versions(&self) -> impl Iterator<Item = &str> {
        self.versions.iter().map(|v| v.version.as_str())
    }

    /// version を選ぶ（明示は一致、省略は SemVer の最新。規則は定義側と同じ）。
    pub fn select(&self, want: Option<&str>) -> R<&ConsumerVersion> {
        select_version(&self.versions, want).map_err(|e| ConsumerError {
            code: match e.code {
                manifest::ErrorCode::VersionNotFound => ConsumerErrorCode::VersionNotFound,
                manifest::ErrorCode::NoDefaultVersion => ConsumerErrorCode::NoDefaultVersion,
                manifest::ErrorCode::DuplicateVersion => ConsumerErrorCode::DuplicateVersion,
                _ => ConsumerErrorCode::Parse,
            },
            message: e.message,
        })
    }
}

/// text = 利用側の `.superbash.json` の文面、version = 明示の選択キー。
/// 失敗は `ConsumerError`（`anyhow::Error::downcast_ref` で code を取れる）。
pub fn select(text: &str, version: Option<&str>) -> anyhow::Result<ConsumerVersion> {
    Ok(ConsumerManifest::parse(text)?.select(version)?.clone())
}

fn object<'a>(v: &'a Value, at: &str) -> R<&'a Map<String, Value>> {
    match v.as_object() {
        Some(o) => Ok(o),
        None => fail(ConsumerErrorCode::Parse, format!("{at} が object でない")),
    }
}

fn string<'a>(o: &'a Map<String, Value>, key: &str, at: &str) -> R<&'a str> {
    match o.get(key).and_then(Value::as_str) {
        Some(s) => Ok(s),
        None => fail(
            ConsumerErrorCode::Parse,
            format!("{at}: {key} が無い、または文字列でない"),
        ),
    }
}

fn deny(o: &Map<String, Value>, known: &[&str], at: &str) -> R<()> {
    match o.keys().find(|k| !known.contains(&k.as_str())) {
        Some(k) => fail(
            ConsumerErrorCode::UnknownField,
            format!("{at} に知らない key: {k}"),
        ),
        None => Ok(()),
    }
}

fn check_version(v: &str, at: &str) -> R<()> {
    let ok = !v.is_empty()
        && v.chars()
            .all(|c| !c.is_whitespace() && !c.is_control() && c != '@');
    if ok {
        Ok(())
    } else {
        fail(
            ConsumerErrorCode::InvalidVersion,
            format!("{at}: version が不正: {v:?}"),
        )
    }
}

fn parse_source(o: &Map<String, Value>, at: &str) -> R<ToolsetSource> {
    if let Some(k) = o.keys().find(|k| LEGACY_KEYS.contains(&k.as_str())) {
        return fail(
            ConsumerErrorCode::LegacySchema,
            format!(
                "{at} に command の詳細の key がある（旧の形は使えない。name・source・path だけを書く）: {k}"
            ),
        );
    }
    deny(o, &["name", "source", "path"], at)?;
    let name = string(o, "name", at)?;
    let name_ok = name
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if !name_ok {
        return fail(
            ConsumerErrorCode::InvalidName,
            format!("{at}: name が不正: {name:?}"),
        );
    }
    let source = string(o, "source", at)?;
    let (owner, repo) = match parse_spec(source) {
        Ok(ToolsetSpec::GitHub {
            owner,
            repo,
            version: None,
        }) => (owner, repo),
        Ok(ToolsetSpec::GitHub { .. }) => {
            return fail(
                ConsumerErrorCode::InvalidSource,
                format!("{at}: source に version は書けない（owner@repo だけ）: {source:?}"),
            );
        }
        Ok(ToolsetSpec::Legacy(_)) => {
            return fail(
                ConsumerErrorCode::InvalidSource,
                format!("{at}: source は owner@repo の形だけを受ける: {source:?}"),
            );
        }
        Err(e) => {
            return fail(
                ConsumerErrorCode::InvalidSource,
                format!("{at}: source が不正: {source:?}: {e}"),
            );
        }
    };
    let path = match o.get("path") {
        None => None,
        Some(Value::String(p)) => {
            check_path(p, at)?;
            Some(p.clone())
        }
        Some(_) => {
            return fail(
                ConsumerErrorCode::InvalidPath,
                format!("{at}: path が文字列でない"),
            );
        }
    };
    Ok(ToolsetSource {
        name: name.to_string(),
        owner,
        repo,
        path,
    })
}

/// repo の中の相対 path だけを受ける（絶対・`.`・`..`・空の要素・`\`・制御文字は誤り）。
fn check_path(p: &str, at: &str) -> R<()> {
    let ok = !p.is_empty()
        && !p.contains('\\')
        && !p.chars().any(char::is_control)
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..");
    if ok {
        Ok(())
    } else {
        fail(
            ConsumerErrorCode::InvalidPath,
            format!("{at}: path が repo の中の相対 path でない: {p:?}"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(text: &str) -> ConsumerErrorCode {
        ConsumerManifest::parse(text).unwrap_err().code
    }

    fn one(tool: &str) -> String {
        format!(r#"[{{"version":"1.0.0","toolset":[{tool}]}}]"#)
    }

    const TWO: &str = r#"[
      {"version":"1.0.0","toolset":[{"name":"macbuild","source":"agent-hand@superbash","path":"packages/commands"}]},
      {"version":"v1.2.0","description":"d","toolset":[
        {"name":"macbuild","source":"agent-hand@superbash","path":"packages/commands"},
        {"name":"other","source":"someone@tools"}]},
      {"version":"2.0.0-rc.1","toolset":[{"name":"next","source":"someone@next"}]},
      {"version":"nightly","toolset":[{"name":"n","source":"someone@nightly"}]}
    ]"#;

    #[test]
    fn reads_the_confirmed_form() {
        let m = ConsumerManifest::parse(TWO).unwrap();
        assert_eq!(
            m.versions().collect::<Vec<_>>(),
            ["1.0.0", "v1.2.0", "2.0.0-rc.1", "nightly"]
        );
        let v = m.select(Some("1.0.0")).unwrap();
        assert_eq!(
            v.toolset,
            [ToolsetSource {
                name: "macbuild".into(),
                owner: "agent-hand".into(),
                repo: "superbash".into(),
                path: Some("packages/commands".into()),
            }]
        );
    }

    #[test]
    fn explicit_version_matches_with_or_without_v() {
        let m = ConsumerManifest::parse(TWO).unwrap();
        assert_eq!(m.select(Some("1.2.0")).unwrap().version, "v1.2.0");
        assert_eq!(m.select(Some("v1.0.0")).unwrap().version, "1.0.0");
        assert_eq!(
            m.select(Some("nightly")).unwrap().toolset[0].repo,
            "nightly"
        );
        assert_eq!(
            m.select(Some("9.9.9")).unwrap_err().code,
            ConsumerErrorCode::VersionNotFound
        );
    }

    #[test]
    fn omitted_version_takes_latest_stable_and_its_own_references() {
        let m = ConsumerManifest::parse(TWO).unwrap();
        let v = m.select(None).unwrap();
        assert_eq!(v.version, "v1.2.0");
        assert_eq!(v.toolset.len(), 2);
        assert_eq!(v.toolset[1].path, None);
        assert_eq!(select(TWO, None).unwrap().version, "v1.2.0");
    }

    #[test]
    fn omitted_version_without_semver_fails() {
        let text = r#"[{"version":"nightly","toolset":[{"name":"n","source":"a@b"}]}]"#;
        let m = ConsumerManifest::parse(text).unwrap();
        assert_eq!(
            m.select(None).unwrap_err().code,
            ConsumerErrorCode::NoDefaultVersion
        );
        let err = select(text, None).unwrap_err();
        assert_eq!(
            err.downcast_ref::<ConsumerError>().unwrap().code,
            ConsumerErrorCode::NoDefaultVersion
        );
    }

    #[test]
    fn legacy_detail_schema_is_rejected() {
        for key in LEGACY_KEYS {
            let tool = format!(r#"{{"name":"a","source":"o@r","{key}":"x"}}"#);
            assert_eq!(code(&one(&tool)), ConsumerErrorCode::LegacySchema, "{key}");
        }
        // 旧の形そのもの（source が無い）も、詳細の key で拒む
        let old = r#"{"name":"a","entry":"run.js","commands":[]}"#;
        assert_eq!(code(&one(old)), ConsumerErrorCode::LegacySchema);
    }

    #[test]
    fn invalid_references_are_rejected() {
        use ConsumerErrorCode as C;
        for source in [
            "",
            "github:o/r",
            "./local",
            "o@r@1.0.0",
            "https://github.com/o/r",
        ] {
            let tool = format!(r#"{{"name":"a","source":"{source}"}}"#);
            assert_eq!(code(&one(&tool)), C::InvalidSource, "{source}");
        }
        for path in ["", "/abs", "../x", "a/../b", "a//b", "a/", "./a", "a\\\\b"] {
            let tool = format!(r#"{{"name":"a","source":"o@r","path":"{path}"}}"#);
            assert_eq!(code(&one(&tool)), C::InvalidPath, "{path}");
        }
        assert_eq!(
            code(&one(r#"{"name":"a","source":"o@r","path":1}"#)),
            C::InvalidPath
        );
        for name in ["", "../a", "a/b", ".a", "a b"] {
            let tool = format!(r#"{{"name":"{name}","source":"o@r"}}"#);
            assert_eq!(code(&one(&tool)), C::InvalidName, "{name}");
        }
        assert_eq!(code(&one(r#"{"source":"o@r"}"#)), C::Parse);
        assert_eq!(code(&one(r#"{"name":"a"}"#)), C::Parse);
        assert_eq!(
            code(&one(r#"{"name":"a","source":"o@r","ref":"main"}"#)),
            C::UnknownField
        );
        assert_eq!(
            code(&one(
                r#"{"name":"a","source":"o@r"},{"name":"a","source":"o@s"}"#
            )),
            C::DuplicateName
        );
    }

    #[test]
    fn whole_file_is_checked() {
        use ConsumerErrorCode as C;
        assert_eq!(code("{"), C::Parse);
        assert_eq!(code("{}"), C::Parse);
        assert_eq!(code("[]"), C::EmptyManifest);
        assert_eq!(
            code(r#"[{"version":"1.0.0","toolset":[]}]"#),
            C::EmptyToolset
        );
        assert_eq!(code(r#"[{"version":"1.0.0"}]"#), C::Parse);
        assert_eq!(
            code(r#"[{"version":"","toolset":[{"name":"a","source":"o@r"}]}]"#),
            C::InvalidVersion
        );
        assert_eq!(
            code(r#"[{"version":"1.0.0","x":1,"toolset":[{"name":"a","source":"o@r"}]}]"#),
            C::UnknownField
        );
        let t = r#"{"name":"a","source":"o@r"}"#;
        assert_eq!(
            code(&format!(
                r#"[{{"version":"1.0.0","toolset":[{t}]}},{{"version":"v1.0.0","toolset":[{t}]}}]"#
            )),
            C::DuplicateVersion
        );
        // 選ばれない version の誤りも失敗
        let bad = format!(
            r#"[{{"version":"2.0.0","toolset":[{t}]}},{{"version":"1.0.0","toolset":[{{"name":"a","source":"bad"}}]}}]"#
        );
        assert_eq!(
            select(&bad, Some("2.0.0"))
                .unwrap_err()
                .downcast_ref::<ConsumerError>()
                .unwrap()
                .code,
            C::InvalidSource
        );
    }
}
