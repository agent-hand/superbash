//! 準備（docs/exec-contract.md 4 章。#36）: 利用側の参照の先から実行 dir を作る。

mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{Sandbox, copy_dir, fixture, git};
use serde_json::{Value, json};
use superbash::consumer::ToolsetSource;
use superbash::npm::Npm;
use superbash::prepare::{NpmPrepare, SourceDir, prepare_sources};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

fn sha(c: char) -> String {
    c.to_string().repeat(40)
}

/// fixture（example-tools）を sandbox に写した dir を、tool `name` の source として返す。
fn source(sb: &Sandbox, name: &str) -> SourceDir {
    let dir = sb.root.join("source");
    if !dir.exists() {
        copy_dir(&fixture(), &dir);
    }
    SourceDir {
        source: ToolsetSource {
            name: name.into(),
            owner: "acme".into(),
            repo: "tools".into(),
            path: None,
        },
        sha: sha('a'),
        dir,
    }
}

fn run_as(sb: &Sandbox, version: &str, s: &[SourceDir]) -> anyhow::Result<PreparedToolset> {
    prepare_sources(
        &sb.npm(),
        "consumer",
        version,
        s,
        &sb.dir("root"),
        &sb.dir("work"),
    )
}

fn run(sb: &Sandbox, s: &[SourceDir]) -> anyhow::Result<PreparedToolset> {
    run_as(sb, "1.0.0", s)
}

fn names_in(dir: &Path) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(d) => d
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// 置き場と作業 dir に残った一時の物。
fn leftovers(sb: &Sandbox) -> Vec<String> {
    let mut v: Vec<String> = names_in(&sb.dir("root"))
        .into_iter()
        .filter(|n| n.starts_with('.'))
        .collect();
    v.extend(names_in(&sb.dir("work")));
    v
}

fn key_dirs(sb: &Sandbox) -> usize {
    names_in(&sb.dir("root"))
        .iter()
        .filter(|n| !n.starts_with('.'))
        .count()
}

fn command_names(p: &PreparedToolset) -> Vec<&str> {
    p.commands().iter().map(|c| c.name.as_str()).collect()
}

#[test]
fn prepares_only_the_named_tool_and_reuses_it() {
    let sb = Sandbox::new("prepare-basic");
    let s = [source(&sb, "lint-cli")];
    let a = run(&sb, &s).unwrap();
    assert!(a.package_root.is_absolute());
    assert!(a.package_root.join("package.json").is_file());
    assert!(a.wrapper.is_file());
    assert!(a.wrapper.starts_with(&a.package_root));
    assert!(a.node.is_absolute() && a.node.is_file());
    assert!(a.package_root.to_string_lossy().contains(&a.key));
    // name の一致する tool と、その command だけ
    assert_eq!(command_names(&a), ["lint", "lint-list"]);
    assert_eq!(a.config.tools.keys().collect::<Vec<_>>(), ["lint-cli"]);
    assert!(!a.package_root.join("tools/count-cli").exists());
    // tarball は作らない
    let key_dir = a.package_root.parent().unwrap();
    assert!(!names_in(key_dir).iter().any(|n| n.ends_with(".tgz")));

    let b = run(&sb, &s).unwrap();
    assert_eq!(a.key, b.key);
    assert_eq!(a.package_root, b.package_root);
    assert_eq!(key_dirs(&sb), 1);
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
}

#[test]
fn merges_tools_from_several_references() {
    let sb = Sandbox::new("prepare-merge");
    let s = [source(&sb, "count-cli"), source(&sb, "lint-cli")];
    let a = run(&sb, &s).unwrap();
    assert_eq!(command_names(&a), ["count", "lint", "lint-list"]);
    assert_eq!(a.config.tools.len(), 2);
    // 同じ name を 2 度は選べない
    let dup = [source(&sb, "lint-cli"), source(&sb, "lint-cli")];
    assert!(run(&sb, &dup).is_err());
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
}

#[test]
fn key_follows_commit_sha_and_selected_version() {
    let sb = Sandbox::new("prepare-key");
    let a = run(&sb, &[source(&sb, "lint-cli")]).unwrap();
    let mut other = source(&sb, "lint-cli");
    other.sha = sha('b');
    let b = run(&sb, &[other]).unwrap();
    assert_ne!(a.key, b.key);
    let c = run_as(&sb, "1.1.0", &[source(&sb, "lint-cli")]).unwrap();
    assert_ne!(a.key, c.key);
    assert_ne!(b.key, c.key);
    assert_eq!(key_dirs(&sb), 3);
}

#[test]
fn rebuilds_a_broken_exec_dir() {
    let sb = Sandbox::new("prepare-broken");
    let s = [source(&sb, "lint-cli")];
    let a = run(&sb, &s).unwrap();
    fs::remove_file(&a.wrapper).unwrap();
    let b = run(&sb, &s).unwrap();
    assert_eq!(a.package_root, b.package_root);
    assert!(b.wrapper.is_file());
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
}

#[test]
fn concurrent_preparations_share_one_result() {
    let sb = Sandbox::new("prepare-concurrent");
    let s = [source(&sb, "lint-cli")];
    sb.dir("root");
    sb.dir("work");
    let results: Vec<PreparedToolset> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4).map(|_| sc.spawn(|| run(&sb, &s).unwrap())).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for r in &results {
        assert_eq!(r.key, results[0].key);
        assert_eq!(r.package_root, results[0].package_root);
        assert!(r.wrapper.is_file());
    }
    assert_eq!(key_dirs(&sb), 1);
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
}

#[test]
fn failure_leaves_nothing_and_can_be_retried() {
    let sb = Sandbox::new("prepare-failure");
    // 定義に無い tool
    assert!(run(&sb, &[source(&sb, "no-such-cli")]).is_err());
    // name が path を含む
    assert!(run(&sb, &[source(&sb, "../lint-cli")]).is_err());
    // 参照が無い
    assert!(run(&sb, &[]).is_err());
    // 定義 file が無い
    let mut empty = source(&sb, "lint-cli");
    empty.dir = sb.dir("empty");
    assert!(run(&sb, &[empty]).is_err());
    // 定義 file が symlink（取り出した物の外を読まない）
    let linked = sb.root.join("linked");
    copy_dir(&fixture(), &linked);
    let tc = linked.join(".manifest/toolconfig.json");
    fs::remove_file(&tc).unwrap();
    symlink(fixture().join(".manifest/toolconfig.json"), &tc).unwrap();
    let mut bad = source(&sb, "lint-cli");
    bad.dir = linked;
    let e = run(&sb, &[bad]).err().unwrap();
    assert!(format!("{e:#}").contains("symlink"), "{e:#}");

    assert_eq!(key_dirs(&sb), 0);
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
    // 失敗は覚えない: 正しい参照なら次は通る
    assert!(
        run(&sb, &[source(&sb, "lint-cli")])
            .unwrap()
            .wrapper
            .is_file()
    );
}

#[test]
fn installs_dependencies_before_placing() {
    let sb = Sandbox::new("prepare-deps");
    let dep = sb.dir("localdep");
    fs::write(
        dep.join("package.json"),
        r#"{"name":"localdep","version":"1.0.0","main":"index.js"}"#,
    )
    .unwrap();
    fs::write(dep.join("index.js"), "module.exports = 1;\n").unwrap();

    let s = [source(&sb, "lint-cli")];
    let pj = s[0].dir.join("package.json");
    let mut v: Value = serde_json::from_str(&fs::read_to_string(&pj).unwrap()).unwrap();
    v["dependencies"] = json!({ "localdep": format!("file:{}", dep.display()) });
    fs::write(&pj, serde_json::to_string_pretty(&v).unwrap()).unwrap();

    let a = run(&sb, &s).unwrap();
    let nm = a.package_root.join("node_modules");
    assert!(nm.join("localdep").join("package.json").is_file());

    // node_modules が欠けたら破損として作り直す
    fs::remove_dir_all(&nm).unwrap();
    let b = run(&sb, &s).unwrap();
    assert_eq!(a.package_root, b.package_root);
    assert!(nm.join("localdep").join("package.json").is_file());
    assert!(leftovers(&sb).is_empty(), "{:?}", leftovers(&sb));
}

// ---- 取得から通す（GitHub の URL を sandbox の中の bare repo に向ける） ----

fn gh(sb: &Sandbox) -> PathBuf {
    sb.root.join("gh")
}

/// `fill` で中身を置いた repo を `gh/<owner>/<repo>.git` に作る。
fn bare(sb: &Sandbox, owner: &str, repo: &str, fill: impl FnOnce(&Path)) {
    let work = sb.root.join(format!("git-{owner}-{repo}"));
    fs::create_dir_all(&work).unwrap();
    fill(&work);
    git(&work, &["init", "-q"]);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "fixture"]);
    let dest = gh(sb).join(owner).join(format!("{repo}.git"));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    git(
        &sb.root,
        &[
            "clone",
            "-q",
            "--bare",
            work.to_str().unwrap(),
            dest.to_str().unwrap(),
        ],
    );
}

fn consumer(sb: &Sandbox, repo: &str, manifest: Value) {
    // 利用側 repo の root には package.json を置かない
    bare(sb, "acme", repo, |w| {
        fs::write(
            w.join(".superbash.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
    });
}

/// `https://github.com/` を sandbox の `gh/` に向けた npm（git の環境）。
fn github_npm(sb: &Sandbox) -> Npm {
    let mut npm = sb.npm();
    for (k, v) in [
        ("GIT_CONFIG_COUNT", "1".to_string()),
        (
            "GIT_CONFIG_KEY_0",
            format!("url.file://{}/.insteadOf", gh(sb).display()),
        ),
        ("GIT_CONFIG_VALUE_0", "https://github.com/".to_string()),
    ] {
        npm.envs.push((k.into(), v.into()));
    }
    npm
}

fn work_leftovers(sb: &Sandbox) -> Vec<String> {
    names_in(&sb.cache().join("_superbash"))
        .into_iter()
        .filter(|n| n.starts_with('.'))
        .collect()
}

#[test]
fn fetches_consumer_and_sources_from_git() {
    let sb = Sandbox::new("prepare-git");
    bare(&sb, "acme", "tools", |w| {
        copy_dir(&fixture(), &w.join("pkg"));
        symlink("pkg", w.join("link")).unwrap();
    });
    consumer(
        &sb,
        "consumer",
        json!([
            { "version": "1.0.0", "toolset": [
                { "name": "lint-cli", "source": "acme@tools", "path": "pkg" }
            ]},
            { "version": "1.1.0", "toolset": [
                { "name": "lint-cli", "source": "acme@tools", "path": "pkg" },
                { "name": "count-cli", "source": "acme@tools", "path": "pkg" }
            ]}
        ]),
    );
    let p = NpmPrepare::new(github_npm(&sb));

    // 省略は最新の version
    let latest = ToolsetRef::parse("acme@consumer").unwrap();
    let a = p.prepare(&latest).unwrap();
    assert_eq!(command_names(&a), ["lint", "lint-list", "count"]);
    assert!(a.wrapper.is_file());
    assert!(a.package_root.starts_with(sb.cache().join("_superbash")));
    // 同じ指定は同じ結果を共有する
    let b = p.prepare(&latest).unwrap();
    assert!(Arc::ptr_eq(&a, &b));

    // 明示の version
    let old = p
        .prepare(&ToolsetRef::parse("acme@consumer@1.0.0").unwrap())
        .unwrap();
    assert_eq!(command_names(&old), ["lint", "lint-list"]);
    assert_ne!(old.key, a.key);

    // 無い version は失敗
    assert!(
        p.prepare(&ToolsetRef::parse("acme@consumer@9.9.9").unwrap())
            .is_err()
    );
    assert!(work_leftovers(&sb).is_empty(), "{:?}", work_leftovers(&sb));
}

#[test]
fn rejects_bad_references_fetched_from_git() {
    let sb = Sandbox::new("prepare-git-bad");
    bare(&sb, "acme", "tools", |w| {
        copy_dir(&fixture(), &w.join("pkg"));
        symlink("pkg", w.join("link")).unwrap();
    });
    let one = |path: &str| {
        json!([{ "version": "1.0.0", "toolset": [
            { "name": "lint-cli", "source": "acme@tools", "path": path }
        ]}])
    };
    // repo の外へ出る path
    consumer(&sb, "escape", one("../pkg"));
    // symlink を指す path
    consumer(&sb, "viasymlink", one("link"));
    // 無い path
    consumer(&sb, "nopath", one("nowhere"));
    // command の詳細を書いた旧の形
    consumer(
        &sb,
        "legacy",
        json!([{ "version": "1.0.0", "toolset": [
            { "name": "lint-cli", "entry": "main.js", "commands": [] }
        ]}]),
    );
    // root に .superbash.json が無い利用側
    bare(&sb, "acme", "nomanifest", |w| {
        fs::write(w.join("README.md"), "x\n").unwrap();
    });

    let p = NpmPrepare::new(github_npm(&sb));
    for repo in [
        "escape",
        "viasymlink",
        "nopath",
        "legacy",
        "nomanifest",
        "norepo",
    ] {
        let r = p.prepare(&ToolsetRef::parse(&format!("acme@{repo}")).unwrap());
        assert!(r.is_err(), "通ってはいけない: {repo}");
    }
    assert!(work_leftovers(&sb).is_empty(), "{:?}", work_leftovers(&sb));
    let placed = names_in(&sb.cache().join("_superbash"));
    assert!(placed.is_empty(), "{placed:?}");
}

/// 同じ process の覚え（NpmPrepare）は、依存がある実行 dir の `node_modules` が消えたら
/// 破損として捨て、作り直す（契約 4.2）。
#[test]
fn reprepares_when_node_modules_vanish_in_the_same_process() {
    let sb = Sandbox::new("prepare-git-deps");
    let dep = sb.dir("localdep");
    fs::write(
        dep.join("package.json"),
        r#"{"name":"localdep","version":"1.0.0","main":"index.js"}"#,
    )
    .unwrap();
    fs::write(dep.join("index.js"), "module.exports = 1;\n").unwrap();
    bare(&sb, "acme", "tools", |w| {
        copy_dir(&fixture(), &w.join("pkg"));
        let pj = w.join("pkg").join("package.json");
        let mut v: Value = serde_json::from_str(&fs::read_to_string(&pj).unwrap()).unwrap();
        v["dependencies"] = json!({ "localdep": format!("file:{}", dep.display()) });
        fs::write(&pj, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    });
    consumer(
        &sb,
        "consumer",
        json!([
            { "version": "1.0.0", "toolset": [
                { "name": "lint-cli", "source": "acme@tools", "path": "pkg" }
            ]}
        ]),
    );
    let p = NpmPrepare::new(github_npm(&sb));
    let target = ToolsetRef::parse("acme@consumer").unwrap();

    let a = p.prepare(&target).unwrap();
    let nm = a.package_root.join("node_modules");
    assert!(nm.join("localdep").join("package.json").is_file());
    // 欠けていなければ覚えをそのまま使う
    assert!(Arc::ptr_eq(&a, &p.prepare(&target).unwrap()));

    // node_modules だけが消えた（package.json と wrapper は残る）
    fs::remove_dir_all(&nm).unwrap();
    assert!(a.wrapper.is_file());
    let b = p.prepare(&target).unwrap();
    assert!(!Arc::ptr_eq(&a, &b), "破損した覚えを返した");
    assert_eq!(a.key, b.key);
    assert_eq!(a.package_root, b.package_root);
    assert!(b.wrapper.is_file());
    assert!(nm.join("localdep").join("package.json").is_file());
    assert!(work_leftovers(&sb).is_empty(), "{:?}", work_leftovers(&sb));
}

// ---- 追加受入（#34）: 別 process での再利用と、依存の消失からの再準備 ----

const CHILD_ROOT: &str = "SUPERBASH_ACCEPT_CHILD_ROOT";
const CHILD_TEST: &str = "accept_child_prepares_in_a_new_process";
const CHILD_OUT: &str = "accept-child.out";

/// 親の試験が別 process として起動する側。環境変数が無い通常の実行では何もしない。
/// 親が作った sandbox（消さない）で準備し、key と実行 dir を file に書く。
#[test]
fn accept_child_prepares_in_a_new_process() {
    let Some(root) = std::env::var_os(CHILD_ROOT) else {
        return;
    };
    let sb = Sandbox {
        root: PathBuf::from(root),
    };
    let p = NpmPrepare::new(github_npm(&sb));
    let a = p
        .prepare(&ToolsetRef::parse("acme@consumer").unwrap())
        .unwrap();
    fs::write(
        sb.root.join(CHILD_OUT),
        format!("{}\t{}", a.key, a.package_root.display()),
    )
    .unwrap();
}

/// この試験 binary を別 process として起動し、同じ sandbox で準備させる。key と実行 dir を返す。
fn prepare_in_new_process(sb: &Sandbox) -> (String, PathBuf) {
    let out_file = sb.root.join(CHILD_OUT);
    let _ = fs::remove_file(&out_file);
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD_TEST, "--test-threads=1"])
        .env(CHILD_ROOT, &sb.root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "別 process の準備が失敗: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let text = fs::read_to_string(&out_file).expect("別 process が準備を走らせていない");
    let (key, root) = text.split_once('\t').unwrap();
    (key.to_string(), PathBuf::from(root))
}

/// 依存がある toolset を準備した後、別 process の準備は同じ key・同じ実行 dir を使い、
/// `node_modules` を入れ直さない。依存が消えていたら、別 process でも作り直す（契約 4.2）。
#[test]
fn new_process_reuses_installed_dependencies_and_reprepares_when_they_vanish() {
    use std::os::unix::fs::MetadataExt;

    let sb = Sandbox::new("prepare-accept-process");
    let dep = sb.dir("localdep");
    fs::write(
        dep.join("package.json"),
        r#"{"name":"localdep","version":"1.0.0","main":"index.js"}"#,
    )
    .unwrap();
    fs::write(dep.join("index.js"), "module.exports = 1;\n").unwrap();
    bare(&sb, "acme", "tools", |w| {
        copy_dir(&fixture(), &w.join("pkg"));
        let pj = w.join("pkg").join("package.json");
        let mut v: Value = serde_json::from_str(&fs::read_to_string(&pj).unwrap()).unwrap();
        v["dependencies"] = json!({ "localdep": format!("file:{}", dep.display()) });
        fs::write(&pj, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    });
    consumer(
        &sb,
        "consumer",
        json!([
            { "version": "1.0.0", "toolset": [
                { "name": "lint-cli", "source": "acme@tools", "path": "pkg" }
            ]}
        ]),
    );
    let placed = |sb: &Sandbox| {
        names_in(&sb.cache().join("_superbash"))
            .into_iter()
            .filter(|n| !n.starts_with('.'))
            .count()
    };
    let ino = |p: &Path| fs::metadata(p).unwrap().ino();

    let a = NpmPrepare::new(github_npm(&sb))
        .prepare(&ToolsetRef::parse("acme@consumer").unwrap())
        .unwrap();
    let nm = a.package_root.join("node_modules");
    assert!(nm.join("localdep").join("package.json").is_file());
    // 入れ直すと消える目印と、置き直すと変わる inode
    let marker = nm.join(".accept-marker");
    fs::write(&marker, "x").unwrap();
    let (root_ino, nm_ino) = (ino(&a.package_root), ino(&nm));

    // 別 process: 同じ key・同じ実行 dir。node_modules は入れ直さない
    let (key, root) = prepare_in_new_process(&sb);
    assert_eq!(key, a.key);
    assert_eq!(root, a.package_root);
    assert!(marker.is_file(), "node_modules を入れ直した");
    assert_eq!(ino(&a.package_root), root_ino, "実行 dir を置き直した");
    assert_eq!(ino(&nm), nm_ino, "node_modules を置き直した");
    assert_eq!(placed(&sb), 1);

    // 依存が消えた: 別 process でも同じ key・同じ実行 dir に作り直す
    fs::remove_dir_all(&nm).unwrap();
    assert!(a.wrapper.is_file());
    let (key, root) = prepare_in_new_process(&sb);
    assert_eq!(key, a.key);
    assert_eq!(root, a.package_root);
    assert!(nm.join("localdep").join("package.json").is_file());
    assert!(!marker.exists(), "消えた node_modules を作り直していない");
    assert!(a.wrapper.is_file());
    assert_eq!(placed(&sb), 1);
    assert!(work_leftovers(&sb).is_empty(), "{:?}", work_leftovers(&sb));
}
