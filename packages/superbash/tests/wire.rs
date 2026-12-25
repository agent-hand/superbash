//! `modes::prepare` の接合（docs/toolset-manifest.md 5・6 章）。network を使わない経路:
//! local の定義 file（`--toolset-file`）と、旧記法の local path で取った `.superbash.json`。

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;
use serde_json::{Value, json};
use superbash::cli::{AllowCmd, ToolsetInput};
use superbash::generate::Generated;
use superbash::modes::prepare;

fn manifest_tools() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest-tools")
}

fn file_input(version: Option<&str>) -> ToolsetInput {
    ToolsetInput::File {
        path: manifest_tools().join(".superbash.json"),
        version: version.map(str::to_string),
    }
}

fn package_json(g: &Generated) -> Value {
    serde_json::from_str(&fs::read_to_string(g.package_dir.join("package.json")).unwrap()).unwrap()
}

/// 置き場（`<cache>/_superbash`）に残った物の名前。
fn store_entries(sb: &Sandbox) -> Vec<String> {
    match fs::read_dir(sb.cache().join("_superbash")) {
        Ok(rd) => rd
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

#[test]
fn toolset_file_selects_version_and_sets_package_version() {
    let sb = Sandbox::new("wire-file");
    let npm = sb.npm();

    // 省略: 最大の安定版（0.1.1）。生成 package の version もそれ
    let g = prepare(&npm, &file_input(None), &AllowCmd::All, false).unwrap();
    let pj = package_json(&g);
    assert_eq!(pj["name"], "manifest-tools");
    assert_eq!(pj["version"], "0.1.1");
    assert_eq!(pj["superbash"]["manifestVersion"], "0.1.1");
    assert!(g.package_dir.join(".manifest/toolconfig.json").is_file());
    assert!(g.tarball.is_file());

    // 明示（先頭の v は SemVer の時だけ外す）: 記載は 0.1.0
    let g0 = prepare(&npm, &file_input(Some("v0.1.0")), &AllowCmd::All, false).unwrap();
    let pj0 = package_json(&g0);
    assert_eq!(pj0["version"], "0.1.0");
    assert_eq!(pj0["superbash"]["manifestVersion"], "0.1.0");
    assert_ne!(g0.package_dir, g.package_dir);

    // SemVer でない選択キー: 生成 package の version は toolset の package.json の版
    let gn = prepare(&npm, &file_input(Some("nightly")), &AllowCmd::All, true).unwrap();
    let pjn = package_json(&gn);
    assert_eq!(pjn["version"], "1.0.0");
    assert_eq!(pjn["superbash"]["manifestVersion"], "nightly");

    // 作業 dir は残らない
    assert!(
        store_entries(&sb).iter().all(|n| !n.starts_with(".fetch-")),
        "{:?}",
        store_entries(&sb)
    );
}

#[test]
fn toolset_file_errors_leave_nothing_in_store() {
    let sb = Sandbox::new("wire-file-err");
    let npm = sb.npm();

    // 無い version の明示
    let e = prepare(&npm, &file_input(Some("9.9.9")), &AllowCmd::All, false).unwrap_err();
    assert!(format!("{e:#}").contains("9.9.9"), "{e:#}");
    // `vnightly` は `nightly` と別の物（SemVer でない version は別の文字列に変えない）
    assert!(prepare(&npm, &file_input(Some("vnightly")), &AllowCmd::All, false).is_err());
    // 定義 file が無い: 置き場を作る前に誤り
    let missing = ToolsetInput::File {
        path: sb.root.join("no-such.json"),
        version: None,
    };
    assert!(prepare(&npm, &missing, &AllowCmd::All, false).is_err());

    assert!(store_entries(&sb).is_empty(), "{:?}", store_entries(&sb));
}

#[test]
fn legacy_path_with_manifest_is_read_as_new() {
    let sb = Sandbox::new("wire-legacy-path");
    let npm = sb.npm();

    // 旧記法（local の path）で取った snapshot に .superbash.json がある: 新として読み、version は省略の規則
    let spec = ToolsetInput::Spec(manifest_tools().to_str().unwrap().to_string());
    let g = prepare(&npm, &spec, &AllowCmd::All, false).unwrap();
    let pj = package_json(&g);
    assert_eq!(pj["version"], "0.1.1");
    assert_eq!(pj["superbash"]["manifestVersion"], "0.1.1");

    // 旧 fixture（.superbash.json 無し）は今のとおり: toolset の package.json の版、superbash の項は無い
    let old = ToolsetInput::Spec(fixture().to_str().unwrap().to_string());
    let go = prepare(&npm, &old, &AllowCmd::All, false).unwrap();
    let pjo = package_json(&go);
    assert!(pjo.get("superbash").is_none(), "{pjo}");
}

// ---- SHA 指定の tool（local の Git repo。remote には取りに行かない） ----

fn put(dir: &Path, rel: &str, content: &str, exec: bool) {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, content).unwrap();
    if exec {
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn sha_manifest(alpha_sha: Option<&str>) -> String {
    let tool = |name: &str| {
        json!({
            "name": name,
            "entry": "main.js",
            "commands": [{
                "name": format!("{name}-run"),
                "description": format!("{name} を走らせる"),
                "spec": { "subcommand": "run" }
            }]
        })
    };
    let mut alpha = tool("alpha");
    if let Some(s) = alpha_sha {
        alpha["sha"] = json!(s);
    }
    serde_json::to_string_pretty(&json!([{ "version": "1.0.0", "toolset": [alpha, tool("beta")] }]))
        .unwrap()
}

fn sha_package_json(deps: Option<Value>) -> String {
    let mut v =
        json!({ "name": "sha-tools", "version": "1.0.0", "files": [".superbash.json", "tools/"] });
    if let Some(d) = deps {
        v["dependencies"] = d;
    }
    serde_json::to_string_pretty(&v).unwrap()
}

fn write_generation(work: &Path, generation: &str, deps: Option<Value>) {
    put(work, "package.json", &sha_package_json(deps), false);
    for t in ["alpha", "beta"] {
        let js = format!("#!/usr/bin/env node\nconsole.log(\"{t} {generation}\");\n");
        put(work, &format!("tools/{t}/main.js"), &js, true);
    }
}

/// commit 1（v1。`deps1` の dependencies）と commit 2（v2。dependencies 無し）の作業 repo。commit 1 の SHA を返す。
fn sha_repo(sb: &Sandbox, name: &str, deps1: Option<Value>) -> (PathBuf, String) {
    let work = sb.root.join(name);
    fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-q"]);
    put(&work, ".superbash.json", &sha_manifest(None), false);
    write_generation(&work, "v1", deps1);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "commit 1"]);
    let sha1 = gitfix::git_out(&work, &["rev-parse", "HEAD"]);
    write_generation(&work, "v2", None);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "commit 2"]);
    (work, sha1)
}

fn local_input(work: &Path) -> ToolsetInput {
    ToolsetInput::File {
        path: work.join(".superbash.json"),
        version: None,
    }
}

#[test]
fn local_sha_pins_only_that_tool() {
    let sb = Sandbox::new("wire-sha");
    let npm = sb.npm();
    let (work, sha1) = sha_repo(&sb, "sha-work", None);
    // alpha だけ commit 1 に固定（定義 file は作業 tree の物を直に読む）
    put(&work, ".superbash.json", &sha_manifest(Some(&sha1)), false);

    let g = prepare(&npm, &local_input(&work), &AllowCmd::All, false).unwrap();
    let read =
        |t: &str| fs::read_to_string(g.package_dir.join(format!("tools/{t}/main.js"))).unwrap();
    assert!(read("alpha").contains("alpha v1"), "{}", read("alpha"));
    assert!(read("beta").contains("beta v2"), "{}", read("beta"));
    let pj = package_json(&g);
    assert_eq!(pj["superbash"]["shas"]["alpha"], sha1.as_str());
    assert!(pj["superbash"]["shas"].get("beta").is_none());
    // 元の repo の作業 tree は書き換えない
    assert!(gitfix::git_out(&work, &["status", "--porcelain"]).contains(".superbash.json"));
    assert!(
        fs::read_to_string(work.join("tools/alpha/main.js"))
            .unwrap()
            .contains("alpha v2")
    );
}

#[test]
fn local_sha_failures_do_not_fall_back() {
    let sb = Sandbox::new("wire-sha-err");
    let npm = sb.npm();

    // commit 側にだけある dependencies: 混ぜて生成しない
    let (work, sha1) = sha_repo(&sb, "deps-work", Some(json!({ "left-pad": "1.0.0" })));
    put(&work, ".superbash.json", &sha_manifest(Some(&sha1)), false);
    let e = prepare(&npm, &local_input(&work), &AllowCmd::All, false).unwrap_err();
    let msg = format!("{e:#}");
    assert!(
        msg.contains("dependencies") && msg.contains("left-pad"),
        "{msg}"
    );

    // 届かない SHA・形の違う SHA: 既定の物で代えない
    for bad in [
        gitfix::unreachable_sha(),
        sha1[..12].to_string(),
        "main".to_string(),
    ] {
        put(&work, ".superbash.json", &sha_manifest(Some(&bad)), false);
        assert!(
            prepare(&npm, &local_input(&work), &AllowCmd::All, false).is_err(),
            "{bad}"
        );
    }
    assert!(store_entries(&sb).is_empty(), "{:?}", store_entries(&sb));
}

/// 実 GitHub（network と、npm・git が GitHub に届く認証が要る）。新記法は `.superbash.json` が必須で、
/// 旧の明示の形（`github:owner/repo`）は旧として動く事の対照（docs/toolset-manifest.md 5 章）。
/// `agent-hand/superbash-bantou` の直下に `.superbash.json` が無い事が前提（置かれたらこの試験は直す）。
/// `cargo test --test wire -- --ignored --nocapture github_real`
#[test]
#[ignore = "network: 実 GitHub から取る"]
fn github_real_new_notation_requires_manifest() {
    let sb = Sandbox::new("wire-github-missing");
    let npm = superbash::npm::Npm {
        clear_env: false,
        envs: vec![("npm_config_cache".into(), sb.cache().to_path_buf().into())],
    };
    for s in [
        "agent-hand@superbash-bantou",
        "github:agent-hand@superbash-bantou",
    ] {
        let e = prepare(&npm, &ToolsetInput::Spec(s.into()), &AllowCmd::All, false).unwrap_err();
        let msg = format!("{e:#}");
        eprintln!("{s}: {msg}");
        assert!(msg.contains(".superbash.json"), "{msg}");
        assert!(msg.contains("github:agent-hand/superbash-bantou"), "{msg}");
        assert!(store_entries(&sb).is_empty(), "{:?}", store_entries(&sb));
    }
    let old = ToolsetInput::Spec("github:agent-hand/superbash-bantou".into());
    let g = prepare(&npm, &old, &AllowCmd::All, false).unwrap();
    let pj = package_json(&g);
    eprintln!("legacy: name={} version={}", pj["name"], pj["version"]);
    assert!(pj.get("superbash").is_none(), "{pj}");
}
