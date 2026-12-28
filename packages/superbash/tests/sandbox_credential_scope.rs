//! `--sandbox` の下で、資格情報は接続の project の scope dir だけ書ける（#43）。
//! 保存の根の全体・他の project の scope dir・scope が無い呼び出しでは書けない。
//! 仕組み（Linux は bwrap、macOS は sandbox-exec）が使えない時は skip。

mod common;

use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use superbash::mcp::exec::{ProjectScope, Runner, credential_scope_dir};
use superbash::sandbox::{Mechanism, PathEnv, Sandbox};

const LONG: Duration = Duration::from_secs(60);

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sandbox-tools")
}

fn write_args(p: &Path) -> String {
    json!({ "path": p.to_str().unwrap() }).to_string()
}

#[tokio::test]
async fn only_the_project_scope_dir_is_writable() {
    let mech = match Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("SKIP: sandbox が使えない: {e:#}");
            return;
        }
    };
    let sb = common::Sandbox::new("sbx-cred-scope");
    let pt = common::prepared_fixture(&sb, &fixture_dir());
    let env = PathEnv::from_process().unwrap();
    let root = sb.root.join("home/state/superbash/credentials");
    let runs = sb.root.join("runs");
    std::fs::create_dir_all(&runs).unwrap();
    // 前提: test の置き場が既定の write（一時の dir）の中だと、絞り込みを確かめられない
    for t in [
        env.tmpdir.clone(),
        PathBuf::from("/tmp"),
        PathBuf::from("/var/tmp"),
    ] {
        let t = t.canonicalize().unwrap_or(t);
        let r = sb.root.canonicalize().unwrap_or(sb.root.clone());
        assert!(
            !r.starts_with(&t),
            "test の置き場 {} が {} の中",
            r.display(),
            t.display()
        );
    }
    let sbx = Sandbox::new(mech, env, &pt.package_root, &runs, &pt.config.tools);
    let runner = Runner::new(Arc::new(pt), runs)
        .with_credential_root(root.clone())
        .with_sandbox(sbx);

    let a = ProjectScope::from_header_values(&[b"proj-a".as_slice()]);
    assert_eq!(a.state(), "valid");
    let dir_a = credential_scope_dir(&root, "proj-a");
    let dir_b = credential_scope_dir(&root, "proj-b");
    // 他の project の dir は在る状態にする（「無いから書けない」と区別する）
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir_b)
        .unwrap();

    // 自分の scope dir は書ける（server が 0700 で作る）
    let ok = dir_a.join("f");
    let _ = runner
        .run_scoped("default-write", &write_args(&ok), LONG, &a)
        .await;
    assert_eq!(std::fs::read_to_string(&ok).unwrap(), "hello");
    let mode = std::fs::metadata(&dir_a).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o700);

    // 他の project の scope dir、保存の根の直下は書けない
    for denied in [dir_b.join("f"), root.join("f")] {
        let _ = runner
            .run_scoped("default-write", &write_args(&denied), LONG, &a)
            .await;
        assert!(!denied.exists(), "{} に書けた", denied.display());
    }

    // scope が無い呼び出しでは、在る scope dir にも書けない
    let g = dir_a.join("g");
    let _ = runner
        .run_scoped(
            "default-write",
            &write_args(&g),
            LONG,
            &ProjectScope::Missing,
        )
        .await;
    assert!(!g.exists(), "scope 無しで {} に書けた", g.display());
}
