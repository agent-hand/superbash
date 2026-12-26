//! 取得層: `tool_dir` の symlink の拒否。
//! repo は `common::gitfix` の使い捨ての物（network は使わない）。

mod common;

use std::fs;

use common::gitfix::*;
use common::*;
use superbash::fetch::tool_dir;

fn repo(sb: &Sandbox) -> TwoCommitRepo {
    let m = default_manifest(None);
    make_two_commit_repo(sb, "r", &m, &m)
}

#[test]
fn symlinks_out_of_a_tool_are_refused() {
    let sb = Sandbox::new("fsha-symlink");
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
}
