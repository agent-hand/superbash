//! 取得層: `fetch_toolset` の失敗時の後始末と、`tool_dir` の symlink の拒否。
//! repo は `common::gitfix` の使い捨ての物（network は使わない。remote は `git+file://`）。

mod common;

use std::fs;
use std::path::Path;

use common::gitfix::*;
use common::*;
use superbash::fetch::{fetch_toolset, tool_dir};

fn repo(sb: &Sandbox) -> TwoCommitRepo {
    let m = default_manifest(None);
    make_two_commit_repo(sb, "r", &m, &m)
}

fn entries(dir: &Path) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(rd) => rd
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

#[test]
fn failed_fetch_leaves_workdir_empty() {
    let sb = Sandbox::new("fsha-clean");
    let npm = sb.npm();
    let w = sb.dir("w");
    let missing = format!("git+file://{}/no-such.git", sb.root.display());
    assert!(fetch_toolset(&npm, &missing, &w).is_err());
    assert!(entries(&w).is_empty(), "{:?}", entries(&w));
    // 記法の誤りは npm を起こす前に返る
    for s in ["", "a@b@c@d", "gitlab:owner@repo", "@owner@repo"] {
        assert!(fetch_toolset(&npm, s, &w).is_err(), "{s:?}");
    }
    assert!(entries(&w).is_empty());
}

#[test]
fn symlinks_out_of_a_tool_are_refused() {
    let sb = Sandbox::new("fsha-symlink");
    let npm = sb.npm();
    let r = repo(&sb);
    add_commit_with_symlink_escape(&r);

    // 作業 tree の物
    let real = fs::canonicalize(&r.work).unwrap();
    assert!(tool_dir(&real, "evil").is_err());
    assert!(tool_dir(&real, "linked").is_err());
    assert!(tool_dir(&real, "alpha").is_ok());
    for tool in ["", "..", "../x", "a/b"] {
        assert!(tool_dir(&real, tool).is_err(), "{tool:?}");
    }

    // npm pack で取った snapshot: dir が symlink の tool は使えない
    let f = fetch_toolset(&npm, &r.spec(), &sb.dir("w-snap")).unwrap();
    assert!(tool_dir(&f.dir, "linked").is_err());
    assert!(tool_dir(&f.dir, "alpha").is_ok());
}

/// 実 GitHub から取る（network と、npm・git が GitHub に届く認証が要る）。
/// `cargo test --test fetch_sha -- --ignored --nocapture github_real`
#[test]
#[ignore = "network: 実 GitHub から取る"]
fn github_real_snapshot() {
    let sb = Sandbox::new("fsha-github");
    let npm = superbash::npm::Npm {
        clear_env: false,
        envs: vec![("npm_config_cache".into(), sb.cache().to_path_buf().into())],
    };
    let w = sb.dir("w");
    let f = fetch_toolset(&npm, "agent-hand@superbash-bantou", &w).unwrap();
    eprintln!("name={} version={}", f.name, f.version);
    assert!(f.tarball.is_file());
    assert!(!entries(&f.dir.join("tools")).is_empty(), "tools/ が空");
}
