//! tests/common/gitfix.rs の fixture 自体の自己試験（superbash の取得層には依存しない。例外は旧経路の 1 test）。

mod common;
use common::gitfix::*;
use common::*;
use std::path::Path;

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn commit_exists(dir: &Path, sha: &str) -> bool {
    let spec = format!("{sha}^{{commit}}");
    git_try(dir, &["cat-file", "-e", &spec]).status.success()
}

fn show(dir: &Path, sha: &str, path: &str) -> String {
    let spec = format!("{sha}:{path}");
    git_out(dir, &["show", &spec])
}

fn ls_tree(dir: &Path, sha: &str, path: &str) -> String {
    git_out(dir, &["ls-tree", sha, path])
}

fn repo(sb: &Sandbox) -> TwoCommitRepo {
    let m = default_manifest(None);
    make_two_commit_repo(sb, "r", &m, &m)
}

#[test]
fn two_commit_repo_basics() {
    let sb = Sandbox::new("gitfix-basic");
    let m1 = default_manifest(None);
    let m2 = default_manifest(Some(&unreachable_sha()));
    let r = make_two_commit_repo(&sb, "r", &m1, &m2);
    assert_ne!(r.sha1, r.sha2);
    assert!(is_sha(&r.sha1) && is_sha(&r.sha2));
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), r.sha2);
    assert_eq!(
        git_out(&r.bare, &["symbolic-ref", "HEAD"]),
        "refs/heads/main"
    );
    assert!(show(&r.bare, &r.sha1, "tools/alpha/main.js").contains("alpha v1"));
    assert!(show(&r.bare, &r.sha2, "tools/alpha/main.js").contains("alpha v2"));
    assert!(show(&r.bare, &r.sha2, "tools/gamma/main.js").contains("gamma v2"));
    assert!(show(&r.bare, &r.sha1, "tools/alpha/lib/util.js").contains("util"));
    assert!(ls_tree(&r.bare, &r.sha1, "tools/gamma").is_empty());
    assert!(!ls_tree(&r.bare, &r.sha2, "tools/gamma").is_empty());
    for sha in [&r.sha1, &r.sha2] {
        assert!(ls_tree(&r.bare, sha, "tools/alpha/main.js").starts_with("100755 blob"));
        assert!(ls_tree(&r.bare, sha, "tools/beta/main.js").starts_with("100755 blob"));
    }
    assert_eq!(show(&r.bare, &r.sha1, ".superbash.json"), m1.trim());
    assert_eq!(show(&r.bare, &r.sha2, ".superbash.json"), m2.trim());
    assert!(show(&r.bare, &r.sha2, ".manifest/toolconfig.json").contains("gamma"));
    assert!(!show(&r.bare, &r.sha1, ".manifest/toolconfig.json").contains("gamma"));
    assert!(r.spec().starts_with("git+file:///"));
    assert!(r.file_url().starts_with("file:///"));
}

#[test]
fn default_manifest_shape() {
    let a = default_manifest(None);
    let v: serde_json::Value = serde_json::from_str(&a).unwrap();
    assert_eq!(v.as_array().unwrap().len(), 1);
    assert_eq!(v[0]["version"], "1.0.0");
    assert!(v[0]["tools"]["alpha"].get("sha").is_none());
    let sha = unreachable_sha();
    let b: serde_json::Value = serde_json::from_str(&default_manifest(Some(&sha))).unwrap();
    assert_eq!(b[0]["tools"]["alpha"]["sha"], sha.as_str());
}

#[test]
fn foreign_and_unreachable_shas_are_absent() {
    let sb = Sandbox::new("gitfix-foreign");
    let r = repo(&sb);
    let (fbare, fsha) = make_foreign_repo(&sb, "foreign");
    assert!(is_sha(&fsha));
    assert!(commit_exists(&fbare, &fsha));
    assert!(!commit_exists(&r.bare, &fsha));
    let u = unreachable_sha();
    assert!(is_sha(&u));
    assert!(!commit_exists(&r.bare, &u));
    assert!(!commit_exists(&fbare, &u));
}

#[test]
fn side_branch_commit_is_not_on_main() {
    let sb = Sandbox::new("gitfix-side");
    let r = repo(&sb);
    let side = add_side_branch_commit(&r);
    assert!(is_sha(&side));
    assert!(commit_exists(&r.bare, &side));
    assert!(show(&r.bare, &side, "tools/alpha/main.js").contains("alpha side"));
    let anc = git_try(&r.bare, &["merge-base", "--is-ancestor", &side, "main"]);
    assert!(!anc.status.success());
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), r.sha2);
    assert_eq!(git_out(&r.work, &["rev-parse", "HEAD"]), r.sha2);
}

#[test]
fn dangling_commit_exists_but_is_unreachable() {
    let sb = Sandbox::new("gitfix-dangling");
    let r = repo(&sb);
    let d = add_dangling_commit(&r);
    assert!(is_sha(&d));
    assert!(commit_exists(&r.bare, &d));
    assert!(show(&r.bare, &d, "tools/alpha/main.js").contains("alpha dangling"));
    assert!(git_out(&r.bare, &["for-each-ref", "--contains", &d]).is_empty());
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), r.sha2);
    assert_eq!(
        git_out(&r.bare, &["for-each-ref", "refs/heads"])
            .lines()
            .count(),
        1
    );
}

#[test]
fn commit_without_tool_drops_it() {
    let sb = Sandbox::new("gitfix-notool");
    let r = repo(&sb);
    let s = add_commit_without_tool(&r, "beta");
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), s);
    assert!(ls_tree(&r.bare, &s, "tools/beta").is_empty());
    assert!(!ls_tree(&r.bare, &s, "tools/alpha").is_empty());
    assert!(!ls_tree(&r.bare, &r.sha2, "tools/beta").is_empty());
}

#[test]
fn symlink_commit_has_escaping_links() {
    let sb = Sandbox::new("gitfix-symlink");
    let r = repo(&sb);
    let s = add_commit_with_symlink_escape(&r);
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), s);
    let tree = git_out(&r.bare, &["ls-tree", "-r", &s]);
    for p in ["tools/evil/leak", "tools/evil/abs", "tools/linked"] {
        let want = format!("\t{p}");
        assert!(
            tree.lines()
                .any(|l| l.starts_with("120000 ") && l.ends_with(&want)),
            "{p} が mode 120000 で無い:\n{tree}"
        );
    }
    assert_eq!(show(&r.bare, &s, "tools/evil/leak"), "../../package.json");
    assert_eq!(show(&r.bare, &s, "tools/evil/abs"), "/etc/hosts");
    assert_eq!(show(&r.bare, &s, "tools/linked"), "../.manifest");
    assert!(ls_tree(&r.bare, &s, "tools/evil/main.js").starts_with("100755 blob"));
}

#[test]
fn manifest_replace_and_remove_commits() {
    let sb = Sandbox::new("gitfix-manifest");
    let r = repo(&sb);
    let empty = add_commit_with_manifest(&r, "");
    assert!(ls_tree(&r.bare, &empty, ".superbash.json").starts_with("100644 blob"));
    assert_eq!(show(&r.bare, &empty, ".superbash.json"), "");
    let arr = add_commit_with_manifest(&r, "[]");
    assert_eq!(show(&r.bare, &arr, ".superbash.json"), "[]");
    let broken = add_commit_with_manifest(&r, "[{\"version\": ");
    assert_eq!(show(&r.bare, &broken, ".superbash.json"), "[{\"version\":");
    let same = add_commit_with_manifest(&r, "[{\"version\": ");
    assert_ne!(same, broken);
    let gone = add_commit_removing_manifest(&r);
    assert!(ls_tree(&r.bare, &gone, ".superbash.json").is_empty());
    assert_eq!(git_out(&r.bare, &["rev-parse", "main"]), gone);
    let all = [&empty, &arr, &broken, &same, &gone];
    for (i, a) in all.iter().enumerate() {
        assert!(is_sha(a));
        assert!(all[i + 1..].iter().all(|b| a != b));
    }
}

#[test]
fn invalid_shas_never_match_full_sha() {
    assert!(INVALID_SHAS.len() >= 15);
    for s in INVALID_SHAS {
        assert!(!is_sha(s), "{s:?} が 40 桁の小文字 hex に合ってしまう");
    }
    assert!(is_sha(&unreachable_sha()));
}

/// 旧経路（npm pack）で git+file:// の repo が取れ、既定 snapshot に root manifest が入る。
#[test]
fn legacy_fetch_includes_root_manifest() {
    let sb = Sandbox::new("gitfix-fetch");
    let m = default_manifest(None);
    let r = make_two_commit_repo(&sb, "r", &m, &m);
    let f = superbash::fetch::fetch_toolset(&sb.npm(), &r.spec(), &sb.dir("w"))
        .expect("fetch_toolset (npm pack)");
    assert_eq!(f.name, "twocommit-tools");
    let main = std::fs::read_to_string(f.dir.join("tools/alpha/main.js")).unwrap();
    assert!(main.contains("alpha v2"), "{main}");
    let got = std::fs::read_to_string(f.dir.join(".superbash.json")).unwrap();
    assert_eq!(got, m);
    assert!(f.dir.join("tools/gamma/main.js").is_file());
}
