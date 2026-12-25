//! mode 振り分けの入口。MCP server 本体と npm link は次のまとまり。
//! `prepare` が両 mode 共通の接合（docs/toolset-manifest.md 6 章）:
//! 引数の解釈 → 取得 → 新旧の見分け → 選択・正規化 → SHA の tool の取得 → 生成。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::cli::{AllowCmd, ToolsetInput};
use crate::config::{TOOLCONFIG_PATH, ToolConfig};
use crate::fetch::{self, FetchedToolset, Source, ToolsetSpec};
use crate::generate::{GenerateInput, Generated, SelectedInfo, generate};
use crate::manifest::{self, SemVer};
use crate::npm::Npm;

/// 取得 → 定義の読み込み → package の生成（両 mode 共通）。
/// 途中の失敗は作業 dir を消して返す（置き場の key の dir・npm link・待ち受けは始めない）。
pub fn prepare(
    npm: &Npm,
    input: &ToolsetInput,
    allow: &AllowCmd,
    with_wrapper: bool,
) -> Result<Generated> {
    // 置き場・作業 dir を作る前に返す誤り（記法の誤り、local の定義 file が無い・読めない）
    let (local, want) = match input {
        ToolsetInput::Spec(s) => match fetch::parse_spec(s)? {
            ToolsetSpec::GitHub { version, .. } => (None, version),
            ToolsetSpec::Legacy(_) => (None, None),
        },
        ToolsetInput::File { path, version } => (Some(fetch::fetch_local(path)?), version.clone()),
    };
    let root = npm.cache_dir()?.join("_superbash");
    fs::create_dir_all(&root)?;
    let work = root.join(format!(".fetch-{}", std::process::id()));
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    fs::create_dir_all(&work)?;

    let result = (|| {
        let fetched = match local {
            Some(f) => f,
            None => {
                let ToolsetInput::Spec(s) = input else {
                    unreachable!("local は上で取った")
                };
                fetch::fetch_toolset(npm, s, &work)?
            }
        };
        build(
            npm,
            &fetched,
            want.as_deref(),
            allow,
            with_wrapper,
            &root,
            &work,
        )
    })();
    finish(result, fs::remove_dir_all(&work), &work)
}

/// 作業 dir を消した結果を、生成の結果に重ねる。
/// 削除の失敗は警告だけにして、生成の成功も元の誤り（原因の文）も潰さない。
fn finish<T>(result: Result<T>, removed: std::io::Result<()>, work: &Path) -> Result<T> {
    if let Err(e) = removed {
        eprintln!(
            "superbash: 警告: 取得の作業 dir {} を消せない: {e}",
            work.display()
        );
    }
    result
}

/// 取った物の新旧を見分けて生成する（docs/toolset-manifest.md 5 章）。
fn build(
    npm: &Npm,
    fetched: &FetchedToolset,
    want: Option<&str>,
    allow: &AllowCmd,
    with_wrapper: bool,
    root: &Path,
    work: &Path,
) -> Result<Generated> {
    let Some(text) = &fetched.manifest else {
        // `.superbash.json` が無い。旧として動かすのは旧記法で version の明示が無い時だけ
        missing_manifest(&fetched.source, want)?;
        let config = ToolConfig::load(&fetched.dir)?;
        warn_unknown(allow, &config);
        return generate(
            npm,
            &GenerateInput {
                toolset_dir: &fetched.dir,
                name: &fetched.name,
                version: &fetched.version,
                config: &config,
                allow,
                with_wrapper,
                root,
                tool_dirs: &Default::default(),
                toolconfig: None,
                selected: None,
            },
        );
    };

    // 新: `.superbash.json` がある。不正・version 無しは誤りで、旧の定義が一緒にあっても落とさない
    if fetched.dir.join(TOOLCONFIG_PATH).exists() {
        eprintln!(
            "superbash: {} を使う（{TOOLCONFIG_PATH} は読まない）",
            manifest::MANIFEST_PATH
        );
    }
    let sel = manifest::select(text, &fetched.name, want)?;
    warn_unknown(allow, &sel.config);

    // SHA のある tool はその commit の物、無い tool は snapshot の物（置き場の形はここで確かめる）
    let mut tool_dirs = BTreeMap::new();
    for name in sel.config.tools.keys() {
        match sel.shas.get(name) {
            Some(sha) => {
                let dir = fetch::fetch_tool_at(npm, &fetched.source, sha, name, work)?;
                tool_dirs.insert(name.clone(), dir);
            }
            None => {
                fetch::tool_dir(&fetched.dir, name)
                    .with_context(|| format!("tool {name:?} を使えない"))?;
            }
        }
    }
    let snapshot_deps = dependencies(&fetched.dir)?;
    for sha in sel.shas.values().collect::<BTreeSet<_>>() {
        let commit_deps = dependencies(&fetch::commit_root(work, sha))?;
        check_dependencies(&snapshot_deps, &commit_deps, sha)?;
    }

    let version = package_version(&sel.version).unwrap_or_else(|| fetched.version.clone());
    let info = SelectedInfo {
        manifest_version: sel.version.clone(),
        shas: sel.shas.clone(),
    };
    generate(
        npm,
        &GenerateInput {
            toolset_dir: &fetched.dir,
            name: &fetched.name,
            version: &version,
            config: &sel.config,
            allow,
            with_wrapper,
            root,
            tool_dirs: &tool_dirs,
            toolconfig: Some(&sel.toolconfig),
            selected: Some(&info),
        },
    )
}

/// `.superbash.json` が無い時に旧として動かしてよいかを決める（docs/toolset-manifest.md 5 章）。
/// version の明示がある時と、新記法（`owner@repo`）で取った時は誤り（旧へ黙って落とさない。Sam 2026-12-23 決定）。
/// 旧記法（`github:owner/repo`・npm・local の path など）は今のとおり旧として動かす。
fn missing_manifest(source: &Source, want: Option<&str>) -> Result<()> {
    if let Some(v) = want {
        bail!(
            "version {v:?} を指定したが、取った toolset の root に {} が無い",
            manifest::MANIFEST_PATH
        );
    }
    if let Source::GitHub { owner, repo } = source {
        bail!(
            "新記法 {owner}@{repo} で取った toolset の root に {} が無い（旧の定義 {TOOLCONFIG_PATH} を使う時は github:{owner}/{repo} と書く）",
            manifest::MANIFEST_PATH
        );
    }
    Ok(())
}

fn warn_unknown(allow: &AllowCmd, config: &ToolConfig) {
    for n in allow.unknown_names(&config.commands) {
        eprintln!("superbash: --allow-cmd の {n} は toolset に無い");
    }
}

/// 生成 package の version（docs/toolset-manifest.md 6 章）。選んだ manifest の version が SemVer として
/// 読める時は、先頭の `v` を外した形。SemVer でない選択キー（`nightly` など）は None（toolset の版を使う）。
fn package_version(manifest_version: &str) -> Option<String> {
    let core = manifest_version
        .strip_prefix('v')
        .filter(|rest| SemVer::parse(rest).is_some())
        .unwrap_or(manifest_version);
    SemVer::parse(core).map(|_| core.to_string())
}

/// `dir/package.json` の `dependencies`。file が無い・項が無い時は空。
fn dependencies(dir: &Path) -> Result<BTreeMap<String, Value>> {
    let path = dir.join("package.json");
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e).with_context(|| format!("{} を読めない", path.display())),
    };
    let v: Value =
        serde_json::from_str(&text).with_context(|| format!("{} が不正", path.display()))?;
    Ok(v.get("dependencies")
        .and_then(Value::as_object)
        .map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default())
}

/// SHA の commit の `dependencies` を snapshot の物と照らす（docs/toolset-manifest.md 4 章）。
/// 同じ名前で版の指定が違う物、commit 側にだけある物が 1 つでもあれば誤り（混ぜて生成しない）。
fn check_dependencies(
    snapshot: &BTreeMap<String, Value>,
    commit: &BTreeMap<String, Value>,
    sha: &str,
) -> Result<()> {
    let mut bad = Vec::new();
    for (name, spec) in commit {
        match snapshot.get(name) {
            Some(s) if s == spec => {}
            Some(s) => bad.push(format!("{name}（commit は {spec}、今の branch は {s}）")),
            None => bad.push(format!("{name}（commit は {spec}、今の branch には無い）")),
        }
    }
    if bad.is_empty() {
        return Ok(());
    }
    bail!(
        "sha {sha} の commit の dependencies が、起動の時に取った物と合わない: {}",
        bad.join("、")
    )
}

/// MCP の mode（既定）。Streamable HTTP の MCP server として `host:port` で待ち受ける（path は /mcp）。
/// `sandbox` が true なら、tool の process を sandbox の中で起こす（仕組みが使えなければ、起動せず誤りで返す）。
pub fn mcp(
    npm: &Npm,
    input: &ToolsetInput,
    allow: &AllowCmd,
    host: &str,
    port: u16,
    sandbox: bool,
) -> Result<()> {
    use crate::sandbox::{Mechanism, PathEnv, Sandbox};

    use crate::mcp::exec::Runner;
    use crate::mcp::http;
    use crate::mcp::server::SuperbashServer;

    // HOME・TMPDIR が使えない値なら、待ち受ける前に理由を出して終わる
    let path_env = if sandbox {
        Some(PathEnv::from_process()?)
    } else {
        None
    };
    let mech = if sandbox {
        let m = Mechanism::detect()?;
        m.probe()?;
        eprintln!("superbash: sandbox: {}", m.name());
        Some(m)
    } else {
        None
    };
    let generated = prepare(npm, input, allow, true)?;
    let config = ToolConfig::load(&generated.package_dir)?;
    let commands = allow.select(&config.commands);
    let runs_dir = npm.cache_dir()?.join("_superbash").join("runs");
    let mut sandbox_policy = None;
    if let (Some(mech), Some(path_env)) = (mech, path_env) {
        let sb = Sandbox::new(
            mech,
            path_env,
            &generated.package_dir,
            &runs_dir,
            &config.tools,
        );
        for (tool, p) in sb.missing_write_paths() {
            eprintln!(
                "superbash: sandbox: 警告: tools.{tool}.sandbox.write の {} が無い（この path には書き込めない）",
                p.display()
            );
        }
        sandbox_policy = Some(sb);
    }
    let prepared = std::sync::Arc::new(prepared_from_generated(&generated.package_dir, config)?);
    let runner = Runner::new(prepared, runs_dir);
    let runner = match sandbox_policy {
        Some(sb) => runner.with_sandbox(sb),
        None => runner,
    };
    let server = SuperbashServer::new(commands, runner);

    let rt = tokio::runtime::Runtime::new().context("tokio を起動できない")?;
    rt.block_on(http::serve(server, host, port))
}

/// 生成した package の dir から `PreparedToolset` を組む（準備 #36 が入るまでの接合）。
/// 依存の導入はしない（#36 の範囲）。node が PATH に無い時は誤りで返し、npx・npm へは落とさない。
fn prepared_from_generated(
    package_dir: &Path,
    config: ToolConfig,
) -> Result<crate::prepared::PreparedToolset> {
    let package_root = std::path::absolute(package_dir)
        .with_context(|| format!("{} を絶対 path にできない", package_dir.display()))?;
    let path = std::env::var_os("PATH").context("PATH が無い（node を探せない）")?;
    let node = std::env::split_paths(&path)
        .filter(|d| d.is_absolute())
        .map(|d| d.join("node"))
        .find(|p| p.is_file())
        .context("node が PATH に無い")?;
    Ok(crate::prepared::PreparedToolset {
        key: package_root.to_string_lossy().into_owned(),
        // generate.rs が wrapper を置く相対 path（generate.rs は #35 の範囲外なので定数を公開しない）
        wrapper: package_root.join("wrapper/run.js"),
        package_root,
        node,
        config,
    })
}

/// `--only-install`（wrapper 無しで生成し、置き場の dir で npm link する）。
pub fn install(npm: &Npm, input: &ToolsetInput, allow: &AllowCmd) -> Result<()> {
    let generated = prepare(npm, input, allow, false)?;
    crate::install::link(npm, &generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn package_version_follows_semver_only() {
        assert_eq!(package_version("0.1.1").as_deref(), Some("0.1.1"));
        assert_eq!(package_version("v0.1.1").as_deref(), Some("0.1.1"));
        assert_eq!(
            package_version("v0.2.0-rc.1").as_deref(),
            Some("0.2.0-rc.1")
        );
        for v in ["nightly", "vnext", "v1", "1.0", "vv1.0.0", ""] {
            assert_eq!(package_version(v), None, "{v}");
        }
    }

    fn deps(v: Value) -> BTreeMap<String, Value> {
        v.as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    #[test]
    fn commit_dependencies_must_be_covered_by_snapshot() {
        let snap = deps(json!({"a": "^1.0.0", "b": "2.0.0"}));
        let sha = "0123456789abcdef0123456789abcdef01234567";
        // 同じ・commit 側が少ない・空は通る
        for ok in [
            json!({"a": "^1.0.0", "b": "2.0.0"}),
            json!({"a": "^1.0.0"}),
            json!({}),
        ] {
            check_dependencies(&snap, &deps(ok), sha).unwrap();
        }
        // 版の指定が違う・commit 側にだけある物は誤り
        for bad in [json!({"a": "^2.0.0"}), json!({"c": "1.0.0"})] {
            let e = check_dependencies(&snap, &deps(bad), sha).unwrap_err();
            assert!(e.to_string().contains(sha), "{e}");
        }
    }

    /// `.superbash.json` が無い時の対照（docs/toolset-manifest.md 5 章。Sam 2026-12-23 決定）。
    #[test]
    fn missing_manifest_only_legacy_falls_back() {
        use crate::fetch::Source;
        let new = Source::GitHub {
            owner: "agent-hand".into(),
            repo: "superbash-bantou".into(),
        };
        // 新記法: version を省いても誤り。旧の書き方を文に出す
        let e = super::missing_manifest(&new, None).unwrap_err().to_string();
        assert!(e.contains(".superbash.json"), "{e}");
        assert!(e.contains("github:agent-hand/superbash-bantou"), "{e}");
        // 新記法 + version の明示: 誤り
        let e = super::missing_manifest(&new, Some("9.9.9"))
            .unwrap_err()
            .to_string();
        assert!(e.contains("9.9.9"), "{e}");
        // 旧の明示の形（npm に渡した文字列）: 旧として動かす
        for s in [
            "github:agent-hand/superbash-bantou",
            "/abs/example-tools",
            "@example/tools@1.2.0",
        ] {
            assert!(
                super::missing_manifest(&Source::Npm(s.into()), None).is_ok(),
                "{s}"
            );
        }
        // local の定義 file は manifest が必ずあるが、version の明示があれば同じく誤り
        assert!(super::missing_manifest(&Source::Npm("./x".into()), Some("0.1.0")).is_err());
    }
}

#[cfg(test)]
mod finish_tests {
    use super::*;

    fn removal_failure() -> std::io::Result<()> {
        Err(std::io::Error::other("消せない"))
    }

    #[test]
    fn removal_failure_keeps_success() {
        let r = finish(Ok(7), removal_failure(), Path::new("/nonexistent/work"));
        assert_eq!(r.unwrap(), 7);
    }

    #[test]
    fn removal_failure_keeps_original_error() {
        let r: Result<()> = finish(
            Err(anyhow::anyhow!("元の誤り")),
            removal_failure(),
            Path::new("/nonexistent/work"),
        );
        assert_eq!(format!("{:#}", r.unwrap_err()), "元の誤り");
    }
}
