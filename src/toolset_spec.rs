//! toolset の指定（位置引数）の記法の判別（TS-B #27。親 #25 の共有契約 docs/toolset-manifest.md 2.1 が正本）。
//!
//! 新記法 `owner@repo[@version]`（任意で `github:` を前に付ける）と、旧記法（npm にそのまま渡す物:
//! `@scope/name`・`name@版`・`github:owner/repo`・`owner/repo`・`file:`・URL・local の path）を分ける。
//! ここは文字列を見るだけで、取得はしない。`version` は manifest の選択キーで、Git の ref にしない。
//!
//! 判別の順（上から。最初に当たった物で決まる。契約 2.1 の表と同じ結果になる）:
//! 1. 空・空白だけ → 誤り（empty）
//! 2. `@` で始まる: `/` があれば旧（npm の scoped）。無ければ誤り（ambiguous）
//! 3. `.` `/` `~` で始まる → 旧（local の path）
//! 4. `<scheme>:` で始まる:
//!    - `github:` … 残りに `/` があれば旧（`github:owner/repo`）。`/` が無く `@` があれば新記法。
//!      どちらも無ければ誤り（ambiguous）
//!    - それ以外 … 残りに `/` が無く `@` がある（`gitlab:owner@repo` の形）なら誤り（unsupported_service）。
//!    - `npm:` … registry の package の明示。接頭辞を外した指定（`name@latest` など）を旧として渡す。
//!      registry の名前でない形（path・URL・`owner/repo`）は誤り（invalid）
//!      他は旧（`file:` `https:` `git+ssh:` `gitlab:owner/repo` など。npm に任せる）
//! 5. `/` か `:` を含む → 旧（`owner/repo`・`git@host:path` など）
//! 6. `@` の数: 0 個 → 旧（npm の名前）。1 個 → 右側が数字で始まれば旧（`name@版`）、それ以外は
//!    新記法 `owner@repo`（`name@latest` も新記法に読む。契約 2.1 の「互換の差」）。
//!    2 個 → 新記法 `owner@repo@version`。3 個以上 → 誤り（invalid）
//!
//! `github:` を付けた時は 6 の「数字で始まれば旧」を行わない（数字で始まる repo 名は `github:owner@2048`）。
//! 新記法の `owner`・`repo` は `[A-Za-z0-9._-]+`（`.`・`..` だけの物は不可）。`version` は空でなく、
//! `@`・`/`・空白・制御文字を含まない。形が合わない物は誤りで返し、npm に流さない。

use std::fmt;

/// 判別した結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolsetSpec {
    /// 旧記法。文字列を変えずに今までの取得（npm pack）へ渡す。
    Legacy(String),
    /// 新記法。GitHub の `owner/repo` の root の `.superbash.json` を使う。
    /// `version` は manifest の選択キー（Git の tag・ref ではない。書いたまま持つ）。
    GitHub {
        owner: String,
        repo: String,
        version: Option<String>,
    },
}

impl ToolsetSpec {
    /// npm に渡す指定。新記法は既定の branch の `github:owner/repo`（version は付けない）。
    /// 旧記法は書いたまま（相対 path を解くのは `fetch::resolve_toolset`）。
    pub fn npm_spec(&self) -> String {
        match self {
            ToolsetSpec::Legacy(s) => s.clone(),
            ToolsetSpec::GitHub { owner, repo, .. } => format!("github:{owner}/{repo}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecErrorKind {
    /// 空・空白だけ
    Empty,
    /// 新旧のどちらとも決められない
    Ambiguous,
    /// 取得を実装していないサービスの接頭辞に新記法を付けた
    UnsupportedService,
    /// 新記法としての形が不正（owner・repo・version の文字、`@` の数など）
    Invalid,
}

impl SpecErrorKind {
    /// fixture の期待値に書く名前。
    pub fn as_str(self) -> &'static str {
        match self {
            SpecErrorKind::Empty => "empty",
            SpecErrorKind::Ambiguous => "ambiguous",
            SpecErrorKind::UnsupportedService => "unsupported_service",
            SpecErrorKind::Invalid => "invalid",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecError {
    pub kind: SpecErrorKind,
    pub message: String,
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SpecError {}

fn err<T>(kind: SpecErrorKind, message: String) -> Result<T, SpecError> {
    Err(SpecError { kind, message })
}

/// 位置引数の toolset の指定を、新記法か旧記法かに分ける。
pub fn parse_toolset_spec(spec: &str) -> Result<ToolsetSpec, SpecError> {
    use SpecErrorKind::*;
    let legacy = || Ok(ToolsetSpec::Legacy(spec.to_string()));

    if spec.trim().is_empty() {
        return err(Empty, "toolset の指定が空".into());
    }
    if spec.starts_with('@') {
        if spec.contains('/') {
            return legacy();
        }
        return err(
            Ambiguous,
            format!(
                "toolset の指定 {spec:?} を決められない（@ で始まるのは npm の @scope/name だけ。新記法は owner@repo）"
            ),
        );
    }
    if spec.starts_with(['.', '/', '~']) {
        return legacy();
    }
    if let Some((scheme, rest)) = split_scheme(spec) {
        let new_form = !rest.contains('/') && rest.contains('@');
        if scheme.eq_ignore_ascii_case("github") {
            if rest.contains('/') {
                return legacy();
            }
            if new_form {
                return parse_new(spec, rest, true);
            }
            return err(
                Ambiguous,
                format!(
                    "toolset の指定 {spec:?} を決められない（github:owner@repo か github:owner/repo）"
                ),
            );
        }
        // `npm:` は registry の package の明示（`npm:name@latest` など）。接頭辞を外した旧の指定に直す。
        // scope 無しの `name@<dist-tag>` は新記法に読むので、dist-tag はこの形で書く（契約 2.1 の互換の差）。
        if scheme.eq_ignore_ascii_case("npm") {
            if !valid_registry_spec(rest) {
                return err(
                    Invalid,
                    format!(
                        "toolset の指定 {spec:?} が不正（npm: の後は registry の name[@版・tag] か @scope/name[@版・tag]）"
                    ),
                );
            }
            return Ok(ToolsetSpec::Legacy(rest.to_string()));
        }
        if new_form {
            return err(
                UnsupportedService,
                format!(
                    "toolset の指定 {spec:?}: {scheme}: からの owner@repo の取得は実装していない（使えるのは github: だけ）"
                ),
            );
        }
        return legacy();
    }
    if spec.contains(['/', ':']) {
        return legacy();
    }
    match spec.matches('@').count() {
        0 => legacy(),
        _ => parse_new(spec, spec, false),
    }
}

/// `<scheme>:<rest>`。scheme は英字で始まり、英数字と `+ . -` だけ（`git@host:path` は当たらない）。
fn split_scheme(spec: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = spec.split_once(':')?;
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    {
        Some((scheme, rest))
    } else {
        None
    }
}

/// `owner@repo[@version]`（`body` は接頭辞を除いた部分）。`explicit` は `github:` を付けた時。
fn parse_new(spec: &str, body: &str, explicit: bool) -> Result<ToolsetSpec, SpecError> {
    use SpecErrorKind::*;
    let parts: Vec<&str> = body.split('@').collect();
    let (owner, repo, version) = match parts.as_slice() {
        [owner, repo] => (*owner, *repo, None),
        [owner, repo, version] => (*owner, *repo, Some(*version)),
        _ => {
            return err(
                Invalid,
                format!("toolset の指定 {spec:?} が不正（owner@repo か owner@repo@version）"),
            );
        }
    };
    if version.is_none() && !explicit {
        if repo.is_empty() {
            return err(
                Ambiguous,
                format!("toolset の指定 {spec:?} を決められない（@ の後が空）"),
            );
        }
        if repo.starts_with(|c: char| c.is_ascii_digit()) {
            // 旧記法の `name@版`（npm の registry の package）
            return Ok(ToolsetSpec::Legacy(spec.to_string()));
        }
    }
    if !valid_name(owner) {
        return err(
            Invalid,
            format!("toolset の指定 {spec:?} の owner {owner:?} が不正"),
        );
    }
    if !valid_name(repo) {
        return err(
            Invalid,
            format!("toolset の指定 {spec:?} の repo {repo:?} が不正"),
        );
    }
    if let Some(v) = version
        && (v.is_empty()
            || v.chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '/'))
    {
        return err(
            Invalid,
            format!("toolset の指定 {spec:?} の version {v:?} が不正"),
        );
    }
    Ok(ToolsetSpec::GitHub {
        owner: owner.to_string(),
        repo: repo.to_string(),
        version: version.map(str::to_string),
    })
}

/// `npm:` の後に書ける registry の指定（`name[@版・tag]`・`@scope/name[@版・tag]`）。
/// path・URL・別の接頭辞になる形は通さない（明示した npm 以外の取得に化けさせない）。
fn valid_registry_spec(rest: &str) -> bool {
    if rest.is_empty()
        || rest.starts_with(['.', '/', '~'])
        || rest.contains(':')
        || rest.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let name = match rest.strip_prefix('@') {
        // @scope/name[@x]
        Some(scoped) => match scoped.split_once('/') {
            Some((scope, tail)) if !scope.is_empty() && !tail.contains('/') => tail,
            _ => return false,
        },
        None if rest.contains('/') => return false,
        None => rest,
    };
    let (name, tag) = match name.split_once('@') {
        Some((n, t)) => (n, Some(t)),
        None => (name, None),
    };
    !name.is_empty() && tag.is_none_or(|t| !t.is_empty())
}

/// owner・repo の形（契約 2.1: `[A-Za-z0-9._-]+`）。path の `.`・`..` になる物は除く。
fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        && s != "."
        && s != ".."
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gh(owner: &str, repo: &str, version: Option<&str>) -> ToolsetSpec {
        ToolsetSpec::GitHub {
            owner: owner.into(),
            repo: repo.into(),
            version: version.map(str::to_string),
        }
    }

    #[test]
    fn contract_examples() {
        let p = |s| parse_toolset_spec(s).unwrap();
        assert_eq!(
            p("agent-hand@superbash-bantou"),
            gh("agent-hand", "superbash-bantou", None)
        );
        assert_eq!(
            p("agent-hand@superbash-bantou@0.1.1"),
            gh("agent-hand", "superbash-bantou", Some("0.1.1"))
        );
        // version は書いたまま持つ（v を取らない・ref にしない）
        let v = p("github:agent-hand@superbash-bantou@v0.1.1");
        assert_eq!(v, gh("agent-hand", "superbash-bantou", Some("v0.1.1")));
        // npm に渡す指定に version は入らない（既定の branch の snapshot）
        assert_eq!(v.npm_spec(), "github:agent-hand/superbash-bantou");
        // 契約 2.1 の互換の差: name@latest は新記法
        assert_eq!(p("tools@latest"), gh("tools", "latest", None));
    }

    #[test]
    fn legacy_specs_pass_through_unchanged() {
        for s in [
            "@example/tools@1.2.0",
            "tools@1.0.0",
            "tools",
            "github:agent-hand/superbash-bantou",
            "agent-hand/superbash-bantou",
            "file:./x",
            "https://example.com/t.tgz",
            "git+ssh://git@github.com/a/b.git",
            "git@github.com:a/b.git",
            "./tools",
            "/abs/tools",
            "~/tools",
        ] {
            let p = parse_toolset_spec(s).unwrap();
            assert_eq!(p, ToolsetSpec::Legacy(s.into()), "{s}");
            assert_eq!(p.npm_spec(), s);
        }
    }

    #[test]
    fn npm_prefix_is_stripped_to_a_registry_spec() {
        for (input, want) in [
            ("npm:name@latest", "name@latest"),
            ("npm:name@1", "name@1"),
            ("npm:name", "name"),
            ("npm:@scope/pkg@next", "@scope/pkg@next"),
            ("NPM:tools@v1", "tools@v1"),
        ] {
            let p = parse_toolset_spec(input).unwrap();
            assert_eq!(p, ToolsetSpec::Legacy(want.into()), "{input}");
            assert_eq!(p.npm_spec(), want);
        }
        for bad in [
            "npm:",
            "npm:./x",
            "npm:/abs",
            "npm:~/x",
            "npm:owner/repo",
            "npm:file:x",
            "npm:name@",
            "npm:@scope",
            "npm:@/pkg",
            "npm:na me",
        ] {
            assert_eq!(
                parse_toolset_spec(bad).unwrap_err().kind,
                SpecErrorKind::Invalid,
                "{bad}"
            );
        }
    }

    #[test]
    fn errors_have_kinds() {
        let k = |s| parse_toolset_spec(s).unwrap_err().kind;
        assert_eq!(k(""), SpecErrorKind::Empty);
        assert_eq!(k("  "), SpecErrorKind::Empty);
        assert_eq!(k("@owner@repo"), SpecErrorKind::Ambiguous);
        assert_eq!(k("github:foo"), SpecErrorKind::Ambiguous);
        assert_eq!(k("owner@"), SpecErrorKind::Ambiguous);
        assert_eq!(k("gitlab:owner@repo"), SpecErrorKind::UnsupportedService);
        assert_eq!(k("a@b@c@d"), SpecErrorKind::Invalid);
        assert_eq!(k("a@b@"), SpecErrorKind::Invalid);
        assert_eq!(k("tools@^1.2"), SpecErrorKind::Invalid);
    }
}
