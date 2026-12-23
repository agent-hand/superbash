//! 二つの commit を持つ test 用 Git repo と、取得層の失敗 fixture（Issue #27 TS-B 4.1）。
//!
//! 作る repo はすべて `Sandbox` の下（使い捨て）にだけ置く。
//! `.superbash.json` の schema は別担当が決める。ここの `default_manifest` の形は仮。

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

use super::{Sandbox, git};

/// `git()` と同じ環境で git を実行し、失敗しても panic せず Output を返す。
pub fn git_try(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "init.defaultBranch=main",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// git の stdout を trim して返す。失敗は panic。
pub fn git_out(dir: &Path, args: &[&str]) -> String {
    let out = git_try(dir, args);
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn put(work: &Path, rel: &str, content: &str, exec: bool) {
    let p = work.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, content).unwrap();
    if exec {
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn js(tool: &str, generation: &str) -> String {
    format!(
        r#"#!/usr/bin/env node
console.log("{tool} {generation}");
"#
    )
}

const PACKAGE_JSON: &str = r#"{
  "name": "twocommit-tools",
  "version": "1.0.0",
  "files": [".manifest/", "tools/", ".superbash.json"]
}
"#;

const UTIL_JS: &str = r#"module.exports = { name: "util" };
"#;

fn command(name: &str, tool: &str) -> Value {
    json!({
        "name": name,
        "description": format!("{tool} を走らせる"),
        "category": "test",
        "tool": tool,
        "version": "1.0.0",
        "spec": {}
    })
}

/// 旧形式の `.manifest/toolconfig.json`。
fn toolconfig(with_gamma: bool) -> String {
    let mut tools = json!({
        "alpha": { "entry": "main.js" },
        "beta": { "entry": "main.js" }
    });
    let mut commands = vec![command("alpha", "alpha"), command("beta", "beta")];
    if with_gamma {
        tools["gamma"] = json!({ "entry": "main.js" });
        commands.push(command("gamma", "gamma"));
    }
    let v = json!({
        "name": "twocommit-tools",
        "description": "gitfix 用の toolset",
        "owner": { "name": "example" },
        "tools": tools,
        "commands": commands
    });
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

/// 仮の `.superbash.json`（schema は別担当が決める。ここの形は仮）。
/// JSON 配列・1 要素・version "1.0.0"。tools は名前を key に `{entry, sha?}`、commands は toolconfig と同じ形。
/// `sha_for_alpha` が Some なら alpha に `sha` を付ける。
pub fn default_manifest(sha_for_alpha: Option<&str>) -> String {
    let mut alpha = json!({ "entry": "main.js" });
    if let Some(s) = sha_for_alpha {
        alpha["sha"] = json!(s);
    }
    let v = json!([{
        "version": "1.0.0",
        "tools": { "alpha": alpha, "beta": { "entry": "main.js" } },
        "commands": [command("alpha", "alpha"), command("beta", "beta")]
    }]);
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

fn write_base_tree(work: &Path, generation: &str, with_gamma: bool, manifest: &str) {
    put(work, "package.json", PACKAGE_JSON, false);
    put(work, ".superbash.json", manifest, false);
    put(
        work,
        ".manifest/toolconfig.json",
        &toolconfig(with_gamma),
        false,
    );
    put(work, "tools/alpha/main.js", &js("alpha", generation), true);
    put(work, "tools/beta/main.js", &js("beta", generation), true);
    put(work, "tools/alpha/lib/util.js", UTIL_JS, false);
    if with_gamma {
        put(work, "tools/gamma/main.js", &js("gamma", generation), true);
    }
}

/// 二つの commit を持つ repo。
pub struct TwoCommitRepo {
    /// 作業 repo（branch main）
    pub work: PathBuf,
    /// `git clone --bare` した物（HEAD = main）
    pub bare: PathBuf,
    /// commit 1（v1: alpha・beta）
    pub sha1: String,
    /// commit 2（v2: alpha・beta が v2、gamma を追加）
    pub sha2: String,
}

impl TwoCommitRepo {
    /// `git+file://<bare>`
    pub fn spec(&self) -> String {
        format!("git+file://{}", self.bare.display())
    }

    /// `file://<bare>`
    pub fn file_url(&self) -> String {
        format!("file://{}", self.bare.display())
    }
}

fn clone_bare(sb: &Sandbox, work: &Path, name: &str) -> PathBuf {
    let bare = sb.root.join(format!("{name}.git"));
    git(
        &sb.root,
        &[
            "clone",
            "-q",
            "--bare",
            work.to_str().unwrap(),
            bare.to_str().unwrap(),
        ],
    );
    bare
}

/// commit 1（manifest1）と commit 2（manifest2）の repo を `sb.root/<name>-work`・`<name>.git` に作る。
/// 既定 branch は main、bare の HEAD = commit 2。
pub fn make_two_commit_repo(
    sb: &Sandbox,
    name: &str,
    manifest1: &str,
    manifest2: &str,
) -> TwoCommitRepo {
    let work = sb.root.join(format!("{name}-work"));
    fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-q"]);
    write_base_tree(&work, "v1", false, manifest1);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "commit 1"]);
    let sha1 = git_out(&work, &["rev-parse", "HEAD"]);

    write_base_tree(&work, "v2", true, manifest2);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "commit 2"]);
    let sha2 = git_out(&work, &["rev-parse", "HEAD"]);

    let bare = clone_bare(sb, &work, name);
    TwoCommitRepo {
        work,
        bare,
        sha1,
        sha2,
    }
}

/// work の main に commit を積み、bare の main へ push して SHA を返す（HEAD を動かす）。
fn commit_main(repo: &TwoCommitRepo, msg: &str, allow_empty: bool) -> String {
    git(&repo.work, &["add", "-A"]);
    let mut args = vec!["commit", "-q", "-m", msg];
    if allow_empty {
        args.push("--allow-empty");
    }
    git(&repo.work, &args);
    git(
        &repo.work,
        &["push", "-q", repo.bare.to_str().unwrap(), "main"],
    );
    git_out(&repo.work, &["rev-parse", "HEAD"])
}

// ---- 失敗 fixture ----

/// どの repo にも無い 40 桁の hex。
/// 何が起きるべきか: 取得はエラー（到達不能の SHA）。最新への fallback はしない。
pub fn unreachable_sha() -> String {
    "0123456789abcdef0123456789abcdef01234567".to_string()
}

/// 同じ file 構成で履歴が別の repo（bare, その commit の SHA）。SHA は TwoCommitRepo の bare に存在しない。
/// 何が起きるべきか: TwoCommitRepo の manifest がこの SHA を指したらエラー（別 repo の SHA）。
pub fn make_foreign_repo(sb: &Sandbox, name: &str) -> (PathBuf, String) {
    let work = sb.root.join(format!("{name}-work"));
    fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-q"]);
    write_base_tree(&work, "v1", false, &default_manifest(None));
    put(&work, "FOREIGN.txt", "foreign\n", false);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "foreign"]);
    let sha = git_out(&work, &["rev-parse", "HEAD"]);
    let bare = clone_bare(sb, &work, name);
    (bare, sha)
}

/// main に載らない branch `side` にだけある commit（`tools/alpha/main.js` が `alpha side`）を bare に push する。
/// main の HEAD は動かさない。
/// 何が起きるべきか: この SHA を指す tool はエラー（意図しない別 ref。main から到達できない）。
pub fn add_side_branch_commit(repo: &TwoCommitRepo) -> String {
    git(&repo.work, &["checkout", "-q", "-B", "side", "main"]);
    put(
        &repo.work,
        "tools/alpha/main.js",
        &js("alpha", "side"),
        true,
    );
    git(&repo.work, &["add", "-A"]);
    git(&repo.work, &["commit", "-q", "-m", "side"]);
    let sha = git_out(&repo.work, &["rev-parse", "HEAD"]);
    git(
        &repo.work,
        &["push", "-q", "-f", repo.bare.to_str().unwrap(), "side"],
    );
    git(&repo.work, &["checkout", "-q", "main"]);
    sha
}

/// bare に object としては在るが、どの ref からも到達できない commit（`tools/alpha/main.js` が `alpha dangling`）。
/// 一時 branch を push してから bare 側で `update-ref -d` する（gc はしない）。main の HEAD は動かさない。
/// 何が起きるべきか: 取得はエラー、または到達不能として拒否（通常の fetch では取れない）。
pub fn add_dangling_commit(repo: &TwoCommitRepo) -> String {
    git(
        &repo.work,
        &["checkout", "-q", "-B", "dangling-tmp", "main"],
    );
    put(
        &repo.work,
        "tools/alpha/main.js",
        &js("alpha", "dangling"),
        true,
    );
    git(&repo.work, &["add", "-A"]);
    git(&repo.work, &["commit", "-q", "-m", "dangling"]);
    let sha = git_out(&repo.work, &["rev-parse", "HEAD"]);
    git(
        &repo.work,
        &[
            "push",
            "-q",
            "-f",
            repo.bare.to_str().unwrap(),
            "dangling-tmp",
        ],
    );
    git(&repo.bare, &["update-ref", "-d", "refs/heads/dangling-tmp"]);
    git(&repo.work, &["checkout", "-q", "main"]);
    git(&repo.work, &["branch", "-q", "-D", "dangling-tmp"]);
    sha
}

/// `tools/<tool>/` を消した commit を main に足す（HEAD を動かす）。
/// 何が起きるべきか: この SHA を指す tool（名前 `<tool>`）はエラー（tool の欠落）。
pub fn add_commit_without_tool(repo: &TwoCommitRepo, tool: &str) -> String {
    fs::remove_dir_all(repo.work.join("tools").join(tool)).unwrap();
    commit_main(repo, &format!("remove {tool}"), false)
}

/// tool の外を指す symlink を持つ commit を main に足す（HEAD を動かす）。
/// `tools/evil/main.js`、`tools/evil/leak -> ../../package.json`、`tools/evil/abs -> /etc/hosts`、
/// `tools/linked -> ../.manifest`（tool の dir 自体が symlink）。
/// 何が起きるべきか: 展開で symlink を辿らず、tool の外へ出る物は拒否（エラー）。
pub fn add_commit_with_symlink_escape(repo: &TwoCommitRepo) -> String {
    put(&repo.work, "tools/evil/main.js", &js("evil", "v1"), true);
    for (target, link) in [
        ("../../package.json", "tools/evil/leak"),
        ("/etc/hosts", "tools/evil/abs"),
        ("../.manifest", "tools/linked"),
    ] {
        let p = repo.work.join(link);
        let _ = fs::remove_file(&p);
        symlink(target, &p).unwrap();
    }
    commit_main(repo, "symlink escape", false)
}

/// `.superbash.json` を `content`（空 file・`[]`・壊れた JSON など）にした commit を main に足す（HEAD を動かす）。
/// 内容が同じでも空 commit として作る。
/// 何が起きるべきか: 内容に応じ、空・壊れた物は manifest の不正エラー、`[]` は tool 無しとして扱う。
pub fn add_commit_with_manifest(repo: &TwoCommitRepo, content: &str) -> String {
    put(&repo.work, ".superbash.json", content, false);
    commit_main(repo, "replace manifest", true)
}

/// `.superbash.json` を消した commit を main に足す（HEAD を動かす）。
/// 何が起きるべきか: root manifest が無い repo として扱う（旧形式への fallback かエラー。仕様に従う）。
pub fn add_commit_removing_manifest(repo: &TwoCommitRepo) -> String {
    fs::remove_file(repo.work.join(".superbash.json")).unwrap();
    commit_main(repo, "remove manifest", false)
}

/// 不正な SHA 文字列。どれも `^[0-9a-f]{40}$` に合わない。
/// 何が起きるべきか: すべて git に渡す前に拒否（エラー）。option に見える物も含む。
pub const INVALID_SHAS: &[&str] = &[
    "0123456",                                   // 短縮 7 桁
    "0123456789abcdef0123456789abcdef0123456",   // 39 桁
    "0123456789abcdef0123456789abcdef012345678", // 41 桁
    "0123456789ABCDEF0123456789abcdef01234567",  // 大文字混じり
    "g123456789abcdef0123456789abcdef01234567",  // 非 hex の 40 桁
    "main",
    "HEAD",
    "v1.0.0",
    "refs/heads/main",
    "",
    " 0123456789abcdef0123456789abcdef01234567", // 前に空白
    "0123456789abcdef0123456789abcdef01234567 ", // 後ろに空白
    "0123456789abcdef0123456789abcdef01234567\n", // 後ろに改行
    "0123456789abcdef0123456789abcdef01234567^", // sha^
    "--upload-pack=x",
];
