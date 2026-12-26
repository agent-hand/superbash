//! toolset の取得（設計 2 章「toolset の取得」）。
//!
//! - `parse_spec`: 指定の新旧の判別（中身は `toolset_spec`）。
//! - `fetch_repo_snapshot`・`snapshot_subdir`: 利用側の `source` の repo の既定の branch を git で取り、
//!   `path` の下を取り出す。実際に取った commit の SHA を返す（生成 package に記録され、key に入る）。
//! - `tool_dir`: `tools/<name>/` が symlink でない dir で、中の symlink が外を向かない事を確かめる。

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Output;

use anyhow::{Context, Result, bail};
use tar::Archive;

use crate::npm::Npm;
pub use crate::toolset_spec::{SpecError, SpecErrorKind, ToolsetSpec};

/// 位置引数の toolset の指定を新記法か旧記法かに分ける（docs/toolset-manifest.md 2.1）。
pub fn parse_spec(spec: &str) -> Result<ToolsetSpec> {
    Ok(crate::toolset_spec::parse_toolset_spec(spec)?)
}

/// `root/tools/<tool>` が、symlink でない dir で、中の symlink が tool の dir の外を向かない事を確かめて返す。
pub fn tool_dir(root: &Path, tool: &str) -> Result<PathBuf> {
    check_tool_name(tool)?;
    let tools = root.join("tools");
    let dir = tools.join(tool);
    for p in [&tools, &dir] {
        let meta = fs::symlink_metadata(p).with_context(|| format!("{} が無い", p.display()))?;
        if !meta.is_dir() {
            bail!("{} が dir でない（symlink は辿らない）", p.display());
        }
    }
    let real = fs::canonicalize(&dir)?;
    check_no_escape(&real, &real)?;
    Ok(dir)
}

fn check_no_escape(real_root: &Path, dir: &Path) -> Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        let ft = e.file_type()?;
        if ft.is_symlink() {
            let target = fs::canonicalize(&p)
                .with_context(|| format!("symlink {} の先が無い", p.display()))?;
            if !target.starts_with(real_root) {
                bail!("symlink {} が tool の dir の外を向いている", p.display());
            }
        } else if ft.is_dir() {
            check_no_escape(real_root, &p)?;
        }
    }
    Ok(())
}

fn check_sha(sha: &str) -> Result<()> {
    if sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Ok(());
    }
    bail!(
        "sha {sha:?} が不正（小文字の 16 進 40 桁の commit SHA だけ。短い SHA・branch・tag は不可）"
    )
}

fn check_tool_name(tool: &str) -> Result<()> {
    if tool.is_empty() || tool == "." || tool == ".." || tool.contains(['/', '\\', '\0']) {
        bail!("tool の名前 {tool:?} が不正（path の 1 要素だけ）");
    }
    Ok(())
}

fn run_git(npm: &Npm, dir: &Path, args: &[&str]) -> Result<Output> {
    npm.git()
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(args)
        .output()
        .context("git を起動できない")
}

/// GitHub の repo の既定の branch の snapshot（#36。利用側の `source` の取得）。
/// 同じ repo は 1 回だけ取り、`path` ごとの取り出しは [`snapshot_subdir`] で行う。
pub struct RepoSnapshot {
    git_dir: PathBuf,
    /// 実際に取った commit の SHA
    pub sha: String,
}

/// `owner/repo` の既定の branch（remote の HEAD）を `dest/repo.git` に取る。
/// repo の root の `package.json` には頼らない（npm pack を使わない）。失敗したら作った物を消す。
/// URL に認証の情報が入り得るので、git の出力は誤りの文に入れない。
pub fn fetch_repo_snapshot(
    npm: &Npm,
    owner: &str,
    repo: &str,
    dest: &Path,
) -> Result<RepoSnapshot> {
    let url = format!("https://github.com/{owner}/{repo}.git");
    let git_dir = dest.join("repo.git");
    let fetched = (|| -> Result<String> {
        fs::create_dir_all(&git_dir)?;
        if !run_git(npm, &git_dir, &["init", "-q", "--bare", "."])?
            .status
            .success()
        {
            bail!("git init が失敗");
        }
        let fetch = run_git(
            npm,
            &git_dir,
            &["fetch", "-q", "--no-tags", "--depth=1", "--", &url, "HEAD"],
        )?;
        if !fetch.status.success() {
            bail!(
                "{owner}@{repo} の既定の branch を git fetch できない（{}）",
                fetch.status
            );
        }
        let head = run_git(
            npm,
            &git_dir,
            &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        )?;
        if !head.status.success() {
            bail!("{owner}@{repo} の取った commit を読めない");
        }
        let sha = String::from_utf8_lossy(&head.stdout).trim().to_string();
        check_sha(&sha)?;
        Ok(sha)
    })();
    match fetched {
        Ok(sha) => Ok(RepoSnapshot { git_dir, sha }),
        Err(e) => {
            let _ = fs::remove_dir_all(&git_dir);
            Err(e)
        }
    }
}

/// snapshot の `path`（無ければ root）の下を `dest` に取り出す（取り直さない）。
/// `path` は repo の中の dir だけ（絶対・`..`・symlink・file は誤り）。失敗したら `dest` を消す。
pub fn snapshot_subdir(
    npm: &Npm,
    snap: &RepoSnapshot,
    path: Option<&str>,
    dest: &Path,
) -> Result<PathBuf> {
    let tree = match path {
        Some(p) => {
            let ok = !p.is_empty()
                && !p.contains('\\')
                && !p.chars().any(char::is_control)
                && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..");
            if !ok {
                bail!("path が repo の中の相対 path でない: {p:?}");
            }
            format!("{}:{p}", snap.sha)
        }
        None => format!("{}^{{tree}}", snap.sha),
    };
    let shown = path.unwrap_or(".");
    // git は tree の path の途中の symlink を辿らない。symlink・file は tree でないので弾く。
    let kind = run_git(npm, &snap.git_dir, &["cat-file", "-t", &tree])?;
    if !kind.status.success() || String::from_utf8_lossy(&kind.stdout).trim() != "tree" {
        bail!("commit {} に dir {shown:?} が無い", snap.sha);
    }
    let archive = run_git(npm, &snap.git_dir, &["archive", "--format=tar", &tree])?;
    if !archive.status.success() {
        bail!("commit {} の {shown:?} を取り出せない", snap.sha);
    }
    let unpacked = fs::create_dir_all(dest)
        .map_err(anyhow::Error::from)
        .and_then(|()| {
            Archive::new(Cursor::new(archive.stdout))
                .unpack(dest)
                .context("git archive の出力を展開できない")
        });
    if let Err(e) = unpacked {
        let _ = fs::remove_dir_all(dest);
        return Err(e);
    }
    Ok(dest.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn sha_and_tool_name_forms() {
        assert!(check_sha(SHA).is_ok());
        for s in [
            "",
            "0123456",
            "main",
            &SHA.to_uppercase(),
            &format!("{SHA}0"),
            &format!(" {SHA}"),
        ] {
            assert!(check_sha(s).is_err(), "{s:?}");
        }
        assert!(check_tool_name("lint-cli").is_ok());
        for t in ["", ".", "..", "a/b", "a\\b", "../x"] {
            assert!(check_tool_name(t).is_err(), "{t:?}");
        }
    }

    #[test]
    fn parse_spec_is_the_contract_entry() {
        assert_eq!(
            parse_spec("agent-hand@superbash-bantou@0.1.1").unwrap(),
            ToolsetSpec::GitHub {
                owner: "agent-hand".into(),
                repo: "superbash-bantou".into(),
                version: Some("0.1.1".into())
            }
        );
        assert!(parse_spec("gitlab:owner@repo").is_err());
    }
}
