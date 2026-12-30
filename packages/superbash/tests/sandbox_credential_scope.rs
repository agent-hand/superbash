//! `--sandbox` の下で、資格情報の保存の根の下は tool の process から書けない（#89 5.9、Issue #96）。
//! 共通の保存（`CredentialManager`）は server の側だけが書く。接続の project の scope dir・他の project の
//! scope dir・保存の根の直下のどれにも、scope のある呼び出しでも無い呼び出しでも書けない。
//! #43 の時は接続の project の scope dir だけ書けたが、#96 で tool からの書込みは無くなった。
//! 仕組み（Linux は bwrap、macOS は sandbox-exec）が使えない時は skip。

mod common;

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use superbash::credential::CredentialManager;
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
async fn nothing_under_the_credential_root_is_writable() {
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
    let manager = Arc::new(CredentialManager::new(Some(root.clone())));
    let runner = Runner::new(Arc::new(pt), runs.clone())
        .with_credentials(manager, Some(root.clone()))
        .with_sandbox(sbx);

    let a = ProjectScope::from_header_values(&[b"proj-a".as_slice()]);
    assert_eq!(a.state(), "valid");
    let dir_a = credential_scope_dir(&root, "proj-a");
    let dir_b = credential_scope_dir(&root, "proj-b");
    // どの dir も在る状態にする（「無いから書けない」と区別する）
    for d in [&dir_a, &dir_b] {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(d)
            .unwrap();
    }

    // 対照: 同じ道具で、既定の write（実行の記録の置き場）へは書ける（道具は起きている）
    let ctl = runs.join("control-file");
    let _ = runner
        .run_scoped("default-write", &write_args(&ctl), LONG, &a)
        .await;
    assert_eq!(std::fs::read_to_string(&ctl).unwrap(), "hello");

    // 接続の project の scope dir、他の project の scope dir、保存の根の直下は書けない
    for denied in [dir_a.join("f"), dir_b.join("f"), root.join("f")] {
        let _ = runner
            .run_scoped("default-write", &write_args(&denied), LONG, &a)
            .await;
        assert!(!denied.exists(), "{} に書けた", denied.display());
    }

    // scope が無い・型に合わない呼び出しでも書けない
    for (scope, name) in [
        (ProjectScope::Missing, "g-missing"),
        (ProjectScope::Invalid, "g-invalid"),
    ] {
        for denied in [dir_a.join(name), root.join(name)] {
            let _ = runner
                .run_scoped("default-write", &write_args(&denied), LONG, &scope)
                .await;
            assert!(!denied.exists(), "{} に書けた", denied.display());
        }
    }
}
