//! 取得層（TS-B #27）: root の `.superbash.json`、tool ごとの SHA、local の定義 file。
//! repo は `common::gitfix` の使い捨ての物（network は使わない。remote は `git+file://`）。

mod common;

use std::fs;
use std::path::Path;

use common::gitfix::*;
use common::*;
use superbash::fetch::{Source, fetch_local, fetch_tool_at, fetch_toolset, tool_dir};

fn repo(sb: &Sandbox) -> TwoCommitRepo {
    let m = default_manifest(None);
    make_two_commit_repo(sb, "r", &m, &m)
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn entries(dir: &Path) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(rd) => rd
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn has_symlink(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().any(|e| {
        let e = e.unwrap();
        let ft = e.file_type().unwrap();
        ft.is_symlink() || (ft.is_dir() && has_symlink(&e.path()))
    })
}

#[test]
fn snapshot_carries_root_manifest_and_sha_pins_one_tool() {
    let sb = Sandbox::new("fsha-pin");
    let npm = sb.npm();
    let r = repo(&sb);
    // HEAD の manifest が alpha を commit 1 に固定する（HEAD の tools は v2 のまま）
    let manifest = default_manifest(Some(&r.sha1));
    add_commit_with_manifest(&r, &manifest);

    let w = sb.dir("w");
    let f = fetch_toolset(&npm, &r.spec(), &w).unwrap();
    assert_eq!(f.name, "twocommit-tools");
    assert_eq!(f.source, Source::Npm(r.spec()));
    assert_eq!(f.manifest.as_deref(), Some(manifest.as_str()));

    // SHA 無し = 同じ snapshot（v2）。SHA 付きの alpha だけ commit 1（v1）。beta には波及しない
    let alpha = fetch_tool_at(&npm, &f.source, &r.sha1, "alpha", &w).unwrap();
    assert!(read(&alpha.join("main.js")).contains("alpha v1"));
    assert!(alpha.join("lib/util.js").is_file());
    let beta = tool_dir(&f.dir, "beta").unwrap();
    assert!(read(&beta.join("main.js")).contains("beta v2"));
    assert!(read(&f.dir.join("tools/alpha/main.js")).contains("alpha v2"));

    // 同じ SHA は 1 回だけ取る（置いた目印が残る = 取り直していない）
    let sha_dir = w.join("sha").join(&r.sha1);
    fs::write(sha_dir.join("sentinel"), "x").unwrap();
    let beta1 = fetch_tool_at(&npm, &f.source, &r.sha1, "beta", &w).unwrap();
    assert!(read(&beta1.join("main.js")).contains("beta v1"));
    assert!(sha_dir.join("sentinel").is_file());
    assert!(beta1.starts_with(&sha_dir) && alpha.starts_with(&sha_dir));

    // HEAD と同じ内容の commit（sha2）を SHA で指すと、snapshot の物と一致する
    let alpha2 = fetch_tool_at(&npm, &f.source, &r.sha2, "alpha", &w).unwrap();
    assert_eq!(
        read(&alpha2.join("main.js")),
        read(&f.dir.join("tools/alpha/main.js"))
    );
    let mut shas = entries(&w.join("sha"));
    shas.sort();
    let mut want = vec![r.sha1.clone(), r.sha2.clone()];
    want.sort();
    assert_eq!(shas, want);
}

#[test]
fn bad_shas_fail_without_fallback_or_leftovers() {
    let sb = Sandbox::new("fsha-bad");
    let npm = sb.npm();
    let r = repo(&sb);
    let (_foreign_bare, foreign) = make_foreign_repo(&sb, "foreign");
    let side = add_side_branch_commit(&r);
    let dangling = add_dangling_commit(&r);
    let src = Source::Npm(r.spec());
    let w = sb.dir("w");

    for (what, sha) in [
        ("unreachable", unreachable_sha()),
        ("foreign", foreign),
        ("side", side),
        ("dangling", dangling),
    ] {
        let e = fetch_tool_at(&npm, &src, &sha, "alpha", &w);
        assert!(e.is_err(), "{what}: {e:?}");
        assert!(
            !w.join("sha").join(&sha).exists(),
            "{what}: 取り掛けが残った"
        );
    }
    for sha in INVALID_SHAS {
        let e = fetch_tool_at(&npm, &src, sha, "alpha", &w);
        assert!(e.is_err(), "{sha:?}: {e:?}");
    }
    for tool in ["", "..", "../x", "a/b"] {
        assert!(
            fetch_tool_at(&npm, &src, &r.sha1, tool, &w).is_err(),
            "{tool:?}"
        );
    }
    assert!(entries(&w.join("sha")).is_empty(), "{:?}", entries(&w));

    // その commit に tool が無い（gamma は commit 2 から）: 誤り。HEAD の gamma では代えない
    assert!(fetch_tool_at(&npm, &src, &r.sha1, "gamma", &w).is_err());
    let gone = add_commit_without_tool(&r, "beta");
    assert!(fetch_tool_at(&npm, &src, &gone, "beta", &w).is_err());
    assert!(fetch_tool_at(&npm, &src, &gone, "alpha", &w).is_ok());

    // git の repo と分からない出どころ・ref 付きの指定は拒む
    for s in [
        "twocommit-tools@1.0.0".to_string(),
        r.work.display().to_string(),
        format!("{}#side", r.spec()),
    ] {
        assert!(
            fetch_tool_at(
                &npm,
                &Source::Npm(s.clone()),
                &r.sha1,
                "alpha",
                &sb.dir("w2")
            )
            .is_err(),
            "{s}"
        );
    }
    assert!(entries(&sb.dir("w2").join("sha")).is_empty());
}

#[test]
fn manifest_text_is_passed_as_is_and_absence_is_none() {
    let sb = Sandbox::new("fsha-manifest");
    let npm = sb.npm();
    let r = repo(&sb);
    for (i, text) in ["", "[]\n", "{ broken"].iter().enumerate() {
        add_commit_with_manifest(&r, text);
        let f = fetch_toolset(&npm, &r.spec(), &sb.dir(&format!("w{i}"))).unwrap();
        assert_eq!(f.manifest.as_deref(), Some(*text));
    }
    add_commit_removing_manifest(&r);
    let f = fetch_toolset(&npm, &r.spec(), &sb.dir("w-none")).unwrap();
    assert_eq!(f.manifest, None);
    // 旧の定義は同じ snapshot に残っている（旧経路）
    assert!(f.dir.join(".manifest/toolconfig.json").is_file());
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
    assert!(!sb.cache().join("_cacache").exists() || entries(&w).is_empty());
}

#[test]
fn local_file_uses_parent_dir_and_local_git_only() {
    let sb = Sandbox::new("fsha-local");
    let npm = sb.npm();
    let r = repo(&sb);
    let (_foreign_bare, foreign) = make_foreign_repo(&sb, "foreign");
    let head = git_out(&r.work, &["rev-parse", "HEAD"]);
    let status = git_out(&r.work, &["status", "--porcelain"]);

    let file = r.work.join(".superbash.json");
    let f = fetch_local(&file).unwrap();
    let real = fs::canonicalize(&r.work).unwrap();
    assert_eq!(f.dir, real);
    assert_eq!(f.source, Source::LocalFile(real.join(".superbash.json")));
    assert_eq!(
        (f.name.as_str(), f.version.as_str()),
        ("twocommit-tools", "1.0.0")
    );
    assert_eq!(f.manifest.as_deref(), Some(read(&file).as_str()));
    // SHA 無しは親 dir の作業 tree の物（v2）
    assert!(read(&tool_dir(&f.dir, "alpha").unwrap().join("main.js")).contains("alpha v2"));

    // SHA 付きは local の Git から取り出す（v1）。作業 tree は変わらない
    let w = sb.dir("w");
    let alpha = fetch_tool_at(&npm, &f.source, &r.sha1, "alpha", &w).unwrap();
    assert!(read(&alpha.join("main.js")).contains("alpha v1"));
    assert!(alpha.starts_with(&w));
    assert!(fetch_tool_at(&npm, &f.source, &r.sha1, "gamma", &w).is_err());
    // local に無い commit は拒む（remote に取りに行かない）
    assert!(fetch_tool_at(&npm, &f.source, &foreign, "alpha", &w).is_err());
    assert!(fetch_tool_at(&npm, &f.source, &unreachable_sha(), "alpha", &w).is_err());
    assert!(fetch_tool_at(&npm, &f.source, "main", "alpha", &w).is_err());

    assert_eq!(git_out(&r.work, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_out(&r.work, &["status", "--porcelain"]), status);
    assert!(read(&r.work.join("tools/alpha/main.js")).contains("alpha v2"));

    // Git の作業 tree の根でない親 dir（.git の無い写し）の SHA は拒む
    let plain = sb.root.join("plain");
    copy_dir(&r.work, &plain);
    fs::remove_dir_all(plain.join(".git")).unwrap();
    let p = fetch_local(&plain.join(".superbash.json")).unwrap();
    assert!(read(&tool_dir(&p.dir, "alpha").unwrap().join("main.js")).contains("alpha v2"));
    let w2 = sb.dir("w2");
    assert!(fetch_tool_at(&npm, &p.source, &r.sha1, "alpha", &w2).is_err());
    // 作業 tree の中でも、根でない dir の定義 file は拒む
    let sub = Source::LocalFile(real.join("tools/defs.json"));
    assert!(fetch_tool_at(&npm, &sub, &r.sha1, "alpha", &w2).is_err());
    assert!(entries(&w2.join("sha")).is_empty());

    // 定義 file が無い・dir・package.json の無い親は誤り
    assert!(fetch_local(&r.work.join("no-such.json")).is_err());
    assert!(fetch_local(&r.work.join("tools")).is_err());
    let lone = sb.dir("lone");
    fs::write(lone.join("def.json"), "[]").unwrap();
    assert!(fetch_local(&lone.join("def.json")).is_err());
}

#[test]
fn symlinks_out_of_a_tool_are_refused() {
    let sb = Sandbox::new("fsha-symlink");
    let npm = sb.npm();
    let r = repo(&sb);
    let sha = add_commit_with_symlink_escape(&r);

    // local の作業 tree（SHA 無し）
    let real = fs::canonicalize(&r.work).unwrap();
    assert!(tool_dir(&real, "evil").is_err());
    assert!(tool_dir(&real, "linked").is_err());
    assert!(tool_dir(&real, "alpha").is_ok());

    // local の Git から取り出した物（SHA 付き）
    let local = Source::LocalFile(real.join(".superbash.json"));
    let w = sb.dir("w-local");
    assert!(fetch_tool_at(&npm, &local, &sha, "evil", &w).is_err());
    assert!(fetch_tool_at(&npm, &local, &sha, "linked", &w).is_err());

    // remote（npm pack）: dir が symlink の tool は使えない。evil は、取れても symlink を含まない
    let remote = Source::Npm(r.spec());
    let w = sb.dir("w-remote");
    assert!(fetch_tool_at(&npm, &remote, &sha, "linked", &w).is_err());
    if let Ok(d) = fetch_tool_at(&npm, &remote, &sha, "evil", &w) {
        assert!(!has_symlink(&d));
    }
    let f = fetch_toolset(&npm, &r.spec(), &sb.dir("w-snap")).unwrap();
    assert!(tool_dir(&f.dir, "linked").is_err());
    assert!(tool_dir(&f.dir, "alpha").is_ok());
}

/// 実 GitHub から取る（network と、npm・git が GitHub に届く認証が要る）。
/// `cargo test --test fetch_sha -- --ignored --nocapture github_real`
#[test]
#[ignore = "network: 実 GitHub から取る"]
fn github_real_snapshot_and_sha() {
    let sb = Sandbox::new("fsha-github");
    let npm = superbash::npm::Npm {
        clear_env: false,
        envs: vec![("npm_config_cache".into(), sb.cache().to_path_buf().into())],
    };
    let w = sb.dir("w");
    let f = fetch_toolset(&npm, "agent-hand@superbash-bantou", &w).unwrap();
    assert_eq!(
        f.source,
        Source::GitHub {
            owner: "agent-hand".into(),
            repo: "superbash-bantou".into()
        }
    );
    eprintln!(
        "name={} version={} manifest={}",
        f.name,
        f.version,
        f.manifest.is_some()
    );
    let out = std::process::Command::new("git")
        .args([
            "ls-remote",
            "https://github.com/agent-hand/superbash-bantou.git",
            "HEAD",
        ])
        .output()
        .unwrap();
    let head = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .expect("ls-remote の出力が空")
        .to_string();
    let mut tools = entries(&f.dir.join("tools"));
    tools.sort();
    let tool = tools.first().expect("tools/ が空");
    eprintln!("head={head} tool={tool}");
    // HEAD の SHA を指した tool は、snapshot の同じ tool と file の並びが一致する
    let d = fetch_tool_at(&npm, &f.source, &head, tool, &w).unwrap();
    let mut a = entries(&d);
    let mut b = entries(&f.dir.join("tools").join(tool));
    a.sort();
    b.sort();
    assert_eq!(a, b);
    // 無い SHA は誤り（fallback しない）
    assert!(fetch_tool_at(&npm, &f.source, &unreachable_sha(), tool, &w).is_err());
    assert!(!w.join("sha").join(unreachable_sha()).exists());
}
