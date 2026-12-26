//! 生成した実行 dir の key（置き場の下の dir）が、中身（toolset の code・実行できる範囲）で決まる事。
//! toolset の名前と版が同じでも中身が変われば key が変わり、古い実行 dir を使わない。

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;
use serde_json::json;
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::generate::{ExecDir, GenerateInput, generate_exec_dir};

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-tools")
}

/// toolset の dir の package.json（name・version を読む）。
fn pkg_json(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(dir.join("package.json")).unwrap()).unwrap()
}

/// toolset（dir）から実行 dir を作る。root は呼ぶ側の置き場を使い回す。
fn gen_exec(sb: &Sandbox, toolset: &Path, allow: &AllowCmd, root: &Path) -> ExecDir {
    let pj = pkg_json(toolset);
    let cfg = ToolConfig::load(toolset).unwrap();
    generate_exec_dir(
        &sb.npm(),
        &GenerateInput {
            toolset_dir: toolset,
            name: pj["name"].as_str().unwrap(),
            version: pj["version"].as_str().unwrap(),
            config: &cfg,
            allow,
            root,
            tool_dirs: &Default::default(),
            toolconfig: None,
            selected: None,
        },
    )
    .unwrap()
}

/// 実行 dir を作り、key の dir（`<root>/<key>`）を返す。root は sb の同じ置き場を使い回す。
fn gen_key_dir(sb: &Sandbox, toolset: &Path, allow: AllowCmd) -> PathBuf {
    let g = gen_exec(sb, toolset, &allow, &sb.dir("root"));
    assert!(g.wrapper.is_file());
    g.package_root.parent().unwrap().to_path_buf()
}

#[test]
fn same_content_same_path() {
    let sb = Sandbox::new("cf-same");
    let a = gen_key_dir(&sb, &demo(), AllowCmd::All);
    let b = gen_key_dir(&sb, &demo(), AllowCmd::All);
    assert_eq!(a, b);
    // 順序の違うだけの指定でも、実行できる範囲が同じなら中身も path も同じ
    let c = gen_key_dir(&sb, &demo(), AllowCmd::parse(Some("hello,fail,nap")));
    let d = gen_key_dir(&sb, &demo(), AllowCmd::parse(Some("nap, hello,fail")));
    assert_eq!(c, d);
    assert_eq!(a, c);
    // 範囲は変わっても使う tool が同じなら package の中身は同じ（demo は tool が 1 つ）
    let e = gen_key_dir(&sb, &demo(), AllowCmd::parse(Some("hello")));
    assert_eq!(a, e);
}

#[test]
fn allow_cmd_changes_content_and_path() {
    // example-tools は command ごとに別の tool を使う（範囲が変わると bin と tools/ の中身が変わる）
    let sb = Sandbox::new("cf-allow");
    let ex = fixture();
    let all = gen_key_dir(&sb, &ex, AllowCmd::All);
    let some = gen_key_dir(&sb, &ex, AllowCmd::parse(Some("count")));
    let none = gen_key_dir(&sb, &ex, AllowCmd::parse(Some("")));
    assert_ne!(all, some);
    assert_ne!(all, none);
    assert_ne!(some, none);
    // 生成した中身（package.json の bin の範囲）も違う
    let pj = |t: &Path| fs::read_to_string(t.join("package/package.json")).unwrap();
    assert_ne!(pj(&all), pj(&some));
    assert_ne!(pj(&some), pj(&none));
    // 古い物は残り、消さない
    assert!(all.is_dir() && some.is_dir() && none.is_dir());
}

#[test]
fn tool_code_change_with_same_name_and_version_changes_path() {
    let sb = Sandbox::new("cf-code");
    let ts = sb.root.join("ts");
    copy_dir(&demo(), &ts);
    let before = gen_key_dir(&sb, &ts, AllowCmd::All);
    let again = gen_key_dir(&sb, &ts, AllowCmd::All);
    assert_eq!(before, again);

    let main = ts.join("tools/demo-cli/main.js");
    let code = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        code.replace("hello ${rest[0]}", "hello v2 ${rest[0]}"),
    )
    .unwrap();
    let after = gen_key_dir(&sb, &ts, AllowCmd::All);
    assert_ne!(before, after);
    // 名前と版は同じ（生成した package.json の name・version）
    let nv = |t: &Path| {
        let v = pkg_json(&t.join("package"));
        (v["name"].clone(), v["version"].clone())
    };
    assert_eq!(nv(&before), nv(&after));
}

#[tokio::test]
async fn mcp_runs_new_code_after_toolset_change_with_shared_npm_cache() {
    // 注: この環境の npm（10.9）では、同じ path の tarball の中身が変わっても npx は入れ直すため、
    // 旧実装（path が同じ）でもこの test は通る。path が変わる事の保証は上の path の test が担う。
    // この test は、npm の cache を使い回した 2 回目の起動で新しい code が走る事（挙動）を見る。
    let sb = Sandbox::new("cf-mcp");
    let ts = sb.root.join("ts");
    copy_dir(&demo(), &ts);
    let main = ts.join("tools/demo-cli/main.js");

    // 1 回目: npm の cache に写しができる
    let c = start(&sb, &ts, None).await;
    let r = call(&c, json!({"name": "hello", "args": {"who": "x"}})).await;
    assert!(!is_error(&r), "{}", text(&r));
    assert!(text(&r).contains("hello x") && !text(&r).contains("v2"));
    c.cancel().await.unwrap();

    // 名前と版は同じまま code だけ変える。npm の cache（sb の同じ物）は使い回す
    let code = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        code.replace("hello ${rest[0]}", "hello v2 ${rest[0]}"),
    )
    .unwrap();
    let c = start(&sb, &ts, None).await;
    let r = call(&c, json!({"name": "hello", "args": {"who": "x"}})).await;
    assert!(!is_error(&r), "{}", text(&r));
    assert!(
        text(&r).contains("hello v2 x"),
        "古い code が走った: {}",
        text(&r)
    );
    c.cancel().await.unwrap();
}

/// 同じ toolset の生成を同時に走らせても、どれも成功し、同じ実行 dir を得て、その dir が完成している。
#[test]
fn concurrent_generation_shares_one_complete_exec_dir() {
    const N: usize = 6;
    let sb = Sandbox::new("cf-concurrent");
    let root = sb.dir("root");
    let barrier = std::sync::Barrier::new(N);

    let results: Vec<ExecDir> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..N)
            .map(|_| {
                let (sb, root, barrier) = (&sb, &root, &barrier);
                s.spawn(move || {
                    barrier.wait();
                    let g = gen_exec(sb, &demo(), &AllowCmd::All, root);
                    // 生成した直後に、その実行 dir が完成している（途中の物でない）
                    assert!(g.wrapper.is_file());
                    assert!(g.package_root.join("package.json").is_file());
                    g
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    assert!(
        results
            .iter()
            .all(|g| g.package_root == results[0].package_root),
        "{results:?}"
    );
    // 新しく置いたのは 1 つだけ（残りは置かれた完成品を使う）
    assert_eq!(
        results.iter().filter(|g| !g.reused).count(),
        1,
        "{results:?}"
    );
    // key の dir は 1 つだけ。作業 dir（.stage-*）は残らない
    let names: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(
        names.iter().all(|n| !n.starts_with(".stage-")),
        "作業 dir が残った: {names:?}"
    );
    assert_eq!(names.len(), 1, "{names:?}");

    // その実行 dir の bin を node で直に起動できる
    let pkg = &results[0].package_root;
    let bin = pkg_json(pkg)["bin"]["demo-cli"]
        .as_str()
        .unwrap()
        .to_string();
    let mut c = std::process::Command::new("node");
    c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
    for (k, v) in sb.env() {
        c.env(k, v);
    }
    let out = c.arg(pkg.join(bin)).args(["hello", "x"]).output().unwrap();
    assert!(
        out.status.success() && String::from_utf8_lossy(&out.stdout).contains("hello x"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
