//! 資格情報の保存の根を server が決める規則（XDG_STATE_HOME、無ければ HOME/.local/state）。

use std::ffi::OsStr;
use std::path::PathBuf;

use superbash::mcp::exec::{credential_root_from, credential_scope_dir};

fn root(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    credential_root_from(xdg.map(OsStr::new), home.map(OsStr::new))
}

#[test]
fn xdg_state_home_wins() {
    assert_eq!(
        root(Some("/x/state"), Some("/home/u")),
        Some(PathBuf::from("/x/state/superbash/credentials"))
    );
}

#[test]
fn falls_back_to_home_local_state() {
    let want = Some(PathBuf::from("/home/u/.local/state/superbash/credentials"));
    assert_eq!(root(None, Some("/home/u")), want);
    // 空・相対 path の XDG_STATE_HOME は使わない
    assert_eq!(root(Some(""), Some("/home/u")), want);
    assert_eq!(root(Some("rel/state"), Some("/home/u")), want);
}

#[test]
fn none_when_nothing_usable() {
    assert_eq!(root(None, None), None);
    assert_eq!(root(Some("rel"), Some("")), None);
    assert_eq!(root(None, Some("rel/home")), None);
}

/// commands の `src/lib/credentials.ts` と同じ key（node の sha256("project:proj-a") の hex 先頭 32 文字）。
#[test]
fn scope_dir_matches_the_commands_side_key() {
    let root = PathBuf::from("/x/state/superbash/credentials");
    assert_eq!(
        credential_scope_dir(&root, "proj-a"),
        root.join("9259befc868e69f3408f36181a826bf8")
    );
    assert_ne!(
        credential_scope_dir(&root, "proj-a"),
        credential_scope_dir(&root, "proj-b")
    );
}
