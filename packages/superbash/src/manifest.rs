//! `.superbash.json` の version の選択の規則と、失敗の種類（利用側の参照 `consumer` と準備 `prepare` が共用する）。
//!
//! - version は定義を選ぶ key で、Git の tag を checkout する物ではない。
//! - 利用側の `.superbash.json` の形（参照の一覧）は `consumer` が読む（docs/exec-contract.md 3 章）。

use std::cmp::Ordering;
use std::fmt;

pub const MANIFEST_PATH: &str = ".superbash.json";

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

/// version で選べる要素（定義の `.superbash.json` と、利用側の参照が同じ規則で選ぶ）。
pub trait Versioned {
    fn version(&self) -> &str;
}

/// version を選ぶ。
/// 明示: 先頭の `v` を 1 つ外すのは残りが SemVer の時だけ（`v0.1.1` と `0.1.1` は同じ版。`vnext` と `next` は別）。
/// 省略: SemVer の版の最新。安定版を優先し、安定版が無ければ最新の prerelease。
/// SemVer でない版は明示でしか選べない。build metadata だけが違う版が候補にあれば重複で失敗にする。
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

    struct V(String);

    impl Versioned for V {
        fn version(&self) -> &str {
            &self.0
        }
    }

    fn pick(versions: &[&str], want: Option<&str>) -> Result<String, ErrorCode> {
        let items: Vec<V> = versions.iter().map(|v| V(v.to_string())).collect();
        select_version(&items, want)
            .map(|d| d.0.clone())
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
    fn non_semver_and_build_ties_are_errors() {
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
    }
}
