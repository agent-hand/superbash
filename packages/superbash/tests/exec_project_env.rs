//! project 名の scope が tool の process の env まで届くこと（#43。契約草案 15 章）。
//! env を書き換える test は 1 つにまとめる（並走させない）。
//! `relative_credential_root_is_refused_before_launch` は env を書き換えない。

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use superbash::config::ToolConfig;
use superbash::mcp::exec::{
    CREDENTIAL_ROOT_ENV, PROJECT_ENV, PROJECT_STATE_ENV, ProjectScope, Runner,
};
use superbash::prepared::PreparedToolset;

fn node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// demo-tools の写し。tool の本体だけ、env を出す物に差し替える。
fn prepared(sb: &common::Sandbox) -> PreparedToolset {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = sb.root.join("pkg");
    common::copy_dir(&manifest.join("tests/fixtures/demo-tools"), &root);
    fs::create_dir_all(root.join("wrapper")).unwrap();
    fs::copy(manifest.join("wrapper/run.js"), root.join("wrapper/run.js")).unwrap();
    let main = root.join("tools/demo-cli/main.js");
    fs::write(
        &main,
        "#!/usr/bin/env node\n'use strict';\nconst e = process.env;\n\
         console.log(`project=${e.SUPERBASH_PROJECT ?? '<unset>'} state=${e.SUPERBASH_PROJECT_STATE ?? '<unset>'}`);\n\
         console.error(`root=${e.SUPERBASH_CREDENTIAL_ROOT ?? '<unset>'}`);\n",
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
    PreparedToolset {
        key: "test-key".into(),
        config: ToolConfig::load(&root).unwrap(),
        wrapper: root.join("wrapper/run.js"),
        package_root: root,
        node: node(),
    }
}

const LONG: Duration = Duration::from_secs(60);
const ARGS: &str = r#"{"who":"x"}"#;

#[tokio::test]
async fn project_scope_reaches_the_tool_process_env() {
    assert_eq!(PROJECT_ENV, "SUPERBASH_PROJECT");
    assert_eq!(PROJECT_STATE_ENV, "SUPERBASH_PROJECT_STATE");
    // server の env に同じ名前の値がある場合（継いだ値を scope と誤認させない）
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var(PROJECT_ENV, "inherited");
        std::env::set_var(PROJECT_STATE_ENV, "valid");
        std::env::set_var(CREDENTIAL_ROOT_ENV, "/inherited/credential-root");
    }
    assert_eq!(CREDENTIAL_ROOT_ENV, "SUPERBASH_CREDENTIAL_ROOT");

    let sb = common::Sandbox::new("exec_project_env");
    let r = Runner::new(Arc::new(prepared(&sb)), sb.root.join("runs"));

    // 正しい値: そのまま渡る
    let valid = ProjectScope::Valid("Proj-Name.1".into());
    let o = r.run_scoped("hello", ARGS, LONG, &valid).await.unwrap();
    assert_eq!(o.exit_code, Some(0), "{}", o.stderr);
    assert_eq!(o.stdout, "project=Proj-Name.1 state=valid\n");
    // 保存の根を決めていない: server の env から継いだ値は渡らない
    assert_eq!(o.stderr, "root=<unset>\n");

    // 保存の根を決めた（共通の保存を渡した）: 根は tool の process の env へ渡らない（#89 5.9、Issue #96）。
    // server の env から継いだ値も渡らない。資格情報は stdin だけで渡す。
    let cred = sb.root.join("credentials");
    assert!(cred.is_absolute());
    let cred_text = cred.display().to_string();
    let manager = Arc::new(superbash::credential::CredentialManager::new(Some(
        cred.clone(),
    )));
    let rc = Runner::new(Arc::new(prepared(&sb)), sb.root.join("runs"))
        .with_credentials(manager, Some(cred.clone()));
    for scope in [valid.clone(), ProjectScope::Missing, ProjectScope::Invalid] {
        let o = rc.run_scoped("hello", ARGS, LONG, &scope).await.unwrap();
        assert_eq!(o.exit_code, Some(0), "{}", o.stderr);
        assert_eq!(o.stderr, "root=<unset>\n");
        assert!(
            !o.stdout.contains(&cred_text) && !o.stdout.contains("/inherited/credential-root"),
            "{}",
            o.stdout
        );
    }
    // background でも、保存の根は env へ渡らない
    let bg = rc
        .start_background_scoped("hello", ARGS, &valid)
        .await
        .unwrap();
    let read = common::wait_for("job が終わる", Duration::from_secs(30), || {
        let read = rc.read_background(&bg.id, 0, 65536).unwrap();
        (read.status["state"] == "exited").then_some(read)
    })
    .await;
    assert!(read.output.contains("root=<unset>"), "{}", read.output);
    assert!(
        !read.output.contains(&cred_text) && !read.output.contains("/inherited/credential-root"),
        "{}",
        read.output
    );
    // 相対 path の根の拒否（旧条件）は、下の独立の試験
    // `relative_credential_root_is_refused_before_launch` に残す（条件は弱めない）。

    // header が無い: 値は渡らず、継いだ値も消える
    let o = r
        .run_scoped("hello", ARGS, LONG, &ProjectScope::Missing)
        .await
        .unwrap();
    assert_eq!(o.stdout, "project=<unset> state=missing\n");

    // 不正: 値は渡らず、状態だけ渡る。実行は止めない
    let o = r
        .run_scoped("hello", ARGS, LONG, &ProjectScope::Invalid)
        .await
        .unwrap();
    assert_eq!(o.exit_code, Some(0), "{}", o.stderr);
    assert_eq!(o.stdout, "project=<unset> state=invalid\n");

    // scope を取らない入口は、header が無い時と同じ
    let o = r.run("hello", ARGS, LONG).await.unwrap();
    assert_eq!(o.stdout, "project=<unset> state=missing\n");

    // background も同じ道を通る
    for (scope, want) in [
        (valid.clone(), "project=Proj-Name.1 state=valid"),
        (ProjectScope::Invalid, "project=<unset> state=invalid"),
    ] {
        let bg = r
            .start_background_scoped("hello", ARGS, &scope)
            .await
            .unwrap();
        let read = common::wait_for("job が終わる", Duration::from_secs(30), || {
            let read = r.read_background(&bg.id, 0, 65536).unwrap();
            (read.status["state"] == "exited").then_some(read)
        })
        .await;
        assert!(read.output.contains(want), "{}", read.output);
    }
    let bg = r.start_background("hello", ARGS).await.unwrap();
    let read = common::wait_for("job が終わる", Duration::from_secs(30), || {
        let read = r.read_background(&bg.id, 0, 65536).unwrap();
        (read.status["state"] == "exited").then_some(read)
    })
    .await;
    assert!(
        read.output.contains("project=<unset> state=missing"),
        "{}",
        read.output
    );
}

/// 相対 path の保存の根は、tool を起こす前に拒否する。
/// 旧条件（`Runner::with_credential_root(相対 path)` の `run_scoped(..).is_err()`）を、
/// 新しい I/F `Runner::with_credentials(manager, Some(相対 path))` へ同じ強さで移した物。条件は弱めていない。
/// env は書き換えず、結果が Err である事だけを見るので、上の試験と並走しても互いに影響しない。
#[tokio::test]
async fn relative_credential_root_is_refused_before_launch() {
    let sb = common::Sandbox::new("exec_project_env_relative_root");
    let rel_root = PathBuf::from("relative/credentials");
    let manager = Arc::new(superbash::credential::CredentialManager::new(Some(
        rel_root.clone(),
    )));
    let rel = Runner::new(Arc::new(prepared(&sb)), sb.root.join("runs"))
        .with_credentials(manager, Some(rel_root));
    let valid = ProjectScope::Valid("Proj-Name.1".into());
    assert!(
        rel.run_scoped("hello", ARGS, LONG, &valid).await.is_err(),
        "相対 path の保存の根を持つ Runner が、tool の起動を拒否しなかった"
    );
}
