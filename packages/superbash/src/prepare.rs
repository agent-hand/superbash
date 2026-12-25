//! 接続単位の準備（`docs/exec-contract.md` 3〜4 章。#36）。
//!
//! 取得（[`NpmPrepare`]。利用側 repo と、その `.superbash.json` が指す source を git で取る）と、
//! 取った物から実行 dir を作る所（[`prepare_sources`]）を分ける（契約 3.2）。
//! 同じ指定の準備済みは process の中で共有する（契約 2 章・3.1）。
//!
//! 利用側の `.superbash.json` は参照（`{name, source, path?}`）だけを持つ。定義は source の
//! `path` の下の `.manifest/toolconfig.json`、実体は `tools/<name>/`。name の一致する tool と、
//! その tool の command だけを選ぶ。利用側 repo の `package.json` には頼らない。

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::cli::AllowCmd;
use crate::config::{TOOLCONFIG_PATH, ToolConfig};
use crate::consumer::{self, ToolsetSource};
use crate::fetch::{self, RepoSnapshot};
use crate::generate::{ExecDir, GenerateInput, SelectedInfo, generate_exec_dir};
use crate::manifest::{MANIFEST_PATH, SemVer};
use crate::npm::Npm;
use crate::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Slot = Arc<Mutex<Option<Arc<PreparedToolset>>>>;

/// host の npm・git で取得し、npm の cache の下（`_superbash/`）に実行 dir を作る準備。
#[derive(Default)]
pub struct NpmPrepare {
    npm: Npm,
    /// 指定ごとの準備済み。成功した物だけを覚える（失敗は覚えない。契約 4.4）
    done: Mutex<HashMap<ToolsetRef, Slot>>,
}

impl NpmPrepare {
    pub fn new(npm: Npm) -> Self {
        NpmPrepare {
            npm,
            done: Mutex::default(),
        }
    }

    fn slot(&self, target: &ToolsetRef) -> Slot {
        let mut map = self.done.lock().unwrap_or_else(|e| e.into_inner());
        map.entry(target.clone()).or_default().clone()
    }
}

impl Prepare for NpmPrepare {
    fn prepare(&self, target: &ToolsetRef) -> Result<Arc<PreparedToolset>> {
        // 同じ指定は同時に 1 つ。後から来た側は終わるのを待ち、同じ結果を使う（契約 4.3）。
        let slot = self.slot(target);
        let mut held = slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = held.as_ref() {
            if still_complete(p) {
                return Ok(p.clone());
            }
            // 置いた実行 dir が欠けた。破損として覚えを捨て、作り直す（契約 4.2）。
            *held = None;
        }
        let prepared = Arc::new(prepare_ref(&self.npm, target)?);
        *held = Some(prepared.clone());
        Ok(prepared)
    }
}

/// 覚えている実行 dir がまだ完成しているか（契約 4.2）。依存がある時は `node_modules` も見る。
fn still_complete(p: &PreparedToolset) -> bool {
    p.wrapper.is_file() && crate::generate::exec_package_complete(&p.package_root)
}

/// 指定の利用側 repo と、その参照の先を取り、実行 dir を作る。取得の作業 dir は終わったら消す。
fn prepare_ref(npm: &Npm, target: &ToolsetRef) -> Result<PreparedToolset> {
    let root = npm.cache_dir()?.join("_superbash");
    fs::create_dir_all(&root).with_context(|| format!("{} を作れない", root.display()))?;
    let work = unique_work_dir(&root);
    fs::create_dir_all(&work).with_context(|| format!("{} を作れない", work.display()))?;
    let result = fetch_and_prepare(npm, target, &root, &work);
    if let Err(e) = fs::remove_dir_all(&work) {
        eprintln!(
            "superbash: 警告: 取得の作業 dir {} を消せない: {e}",
            work.display()
        );
    }
    result
}

fn fetch_and_prepare(
    npm: &Npm,
    target: &ToolsetRef,
    root: &Path,
    work: &Path,
) -> Result<PreparedToolset> {
    let mut repos = Repos {
        npm,
        work,
        snapshots: BTreeMap::new(),
        subdirs: BTreeMap::new(),
    };
    let (_, consumer_root) = repos.subdir(&target.owner, &target.repo, None)?;
    let manifest = no_symlink(&consumer_root, MANIFEST_PATH).with_context(|| {
        format!(
            "{}@{} の root の {MANIFEST_PATH} を使えない",
            target.owner, target.repo
        )
    })?;
    let text = fs::read_to_string(&manifest).with_context(|| {
        format!(
            "{}@{} の root の {MANIFEST_PATH} を読めない",
            target.owner, target.repo
        )
    })?;
    let selected = consumer::select(&text, target.version.as_deref())?;
    let mut sources = Vec::new();
    for s in &selected.toolset {
        let (sha, dir) = repos
            .subdir(&s.owner, &s.repo, s.path.as_deref())
            .with_context(|| format!("toolset {:?} の source を取れない", s.name))?;
        sources.push(SourceDir {
            source: s.clone(),
            sha,
            dir,
        });
    }
    prepare_sources(npm, &target.repo, &selected.version, &sources, root, work)
}

/// 1 回の準備の中で取った repo の snapshot と、取り出した dir。
/// 同じ repo は 1 回だけ取り、同じ repo・path は 1 回だけ取り出す（取り直さない）。
struct Repos<'a> {
    npm: &'a Npm,
    work: &'a Path,
    snapshots: BTreeMap<(String, String), RepoSnapshot>,
    subdirs: BTreeMap<(String, String, Option<String>), PathBuf>,
}

impl Repos<'_> {
    /// `owner/repo` の `path`（無ければ root）の下の dir と、取った commit の SHA。
    fn subdir(&mut self, owner: &str, repo: &str, path: Option<&str>) -> Result<(String, PathBuf)> {
        let rk = (owner.to_string(), repo.to_string());
        if !self.snapshots.contains_key(&rk) {
            let dest = self.work.join(format!("repo-{}", self.snapshots.len()));
            let snap = fetch::fetch_repo_snapshot(self.npm, owner, repo, &dest)?;
            self.snapshots.insert(rk.clone(), snap);
        }
        let snap = &self.snapshots[&rk];
        let sk = (rk.0.clone(), rk.1.clone(), path.map(str::to_string));
        if let Some(d) = self.subdirs.get(&sk) {
            return Ok((snap.sha.clone(), d.clone()));
        }
        let dest = self.work.join(format!("tree-{}", self.subdirs.len()));
        let dir = fetch::snapshot_subdir(self.npm, snap, path, &dest)?;
        self.subdirs.insert(sk, dir.clone());
        Ok((snap.sha.clone(), dir))
    }
}

fn unique_work_dir(root: &Path) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    root.join(format!(
        ".fetch-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ))
}

/// 取得済みの source の 1 つ（利用側の参照と、その先を取り出した物）。
#[derive(Debug, Clone)]
pub struct SourceDir {
    /// 利用側の `.superbash.json` の参照
    pub source: ToolsetSource,
    /// 実際に取った commit の SHA（key に入る）
    pub sha: String,
    /// source の `path` の下を取り出した dir（`.manifest/toolconfig.json` と `tools/` を持つ）
    pub dir: PathBuf,
}

/// 取得済みの source から実行 dir を作る（契約 3.2 の後半。取得はしない）。
///
/// `name` は生成 package の名前（利用側 repo の名前）、`version` は選んだ version（記載のまま）、
/// `root` は置き場（`<npm cache>/_superbash`）、`work` は既存の作業 dir。
/// 各 source から、参照の name と一致する tool とその command だけを選び、1 つの定義にまとめる。
/// 取った commit の SHA と選んだ version は生成 package に記録され、key に入る。
pub fn prepare_sources(
    npm: &Npm,
    name: &str,
    version: &str,
    sources: &[SourceDir],
    root: &Path,
    work: &Path,
) -> Result<PreparedToolset> {
    if sources.is_empty() {
        bail!("toolset の参照が無い");
    }
    let mut config = ToolConfig {
        schema: None,
        name: name.to_string(),
        description: None,
        owner: None,
        tools: BTreeMap::new(),
        commands: Vec::new(),
    };
    let mut tool_dirs = BTreeMap::new();
    let mut shas = BTreeMap::new();
    let mut deps: BTreeMap<String, Value> = BTreeMap::new();
    let mut command_names = BTreeSet::new();
    for s in sources {
        let tool = &s.source.name;
        let from = format!(
            "{}@{}{}",
            s.source.owner,
            s.source.repo,
            s.source
                .path
                .as_deref()
                .map(|p| format!(" の {p}"))
                .unwrap_or_default()
        );
        if tool.is_empty() || tool == "." || tool == ".." || tool.contains(['/', '\\']) {
            bail!("toolset の name が不正: {tool:?}");
        }
        no_symlink(&s.dir, TOOLCONFIG_PATH)
            .with_context(|| format!("{from} の {TOOLCONFIG_PATH} を使えない"))?;
        let def = ToolConfig::load(&s.dir)
            .with_context(|| format!("{from} の {TOOLCONFIG_PATH} を読めない"))?;
        let Some(tool_def) = def.tools.get(tool) else {
            bail!("{from} の {TOOLCONFIG_PATH} に tool {tool:?} が無い");
        };
        let dir = no_symlink(&s.dir, &format!("tools/{tool}"))
            .with_context(|| format!("{from} の tool {tool:?} の実体を使えない"))?;
        if !dir.is_dir() {
            bail!("{from} の tools/{tool} が dir でない");
        }
        if config
            .tools
            .insert(tool.clone(), tool_def.clone())
            .is_some()
        {
            bail!("toolset の name が重複: {tool}");
        }
        let mut count = 0;
        for c in def.commands.iter().filter(|c| c.tool_name() == tool) {
            if !command_names.insert(c.name.clone()) {
                bail!("command の名前が source の間で重複: {}", c.name);
            }
            config.commands.push(c.clone());
            count += 1;
        }
        if count == 0 {
            bail!("{from} の {TOOLCONFIG_PATH} に tool {tool:?} の command が無い");
        }
        tool_dirs.insert(tool.clone(), dir);
        shas.insert(tool.clone(), s.sha.clone());
        for (k, v) in dependencies(&s.dir)? {
            match deps.get(&k) {
                Some(old) if *old != v => {
                    bail!("dependencies の {k} が source の間で合わない（{old} と {v}）")
                }
                _ => {
                    deps.insert(k, v);
                }
            }
        }
    }
    let pkg_version = package_version(version).unwrap_or_else(|| "0.0.0".to_string());
    let info = SelectedInfo {
        manifest_version: version.to_string(),
        shas,
    };
    let node = find_node(npm)?;
    let root = std::path::absolute(root)
        .with_context(|| format!("{} を絶対 path にできない", root.display()))?;
    let allow = AllowCmd::All;
    // 生成の入力の root（依存の一覧だけを持つ）。利用側 repo の package.json は使わない。
    let merged = unique_work_dir(work);
    let result = (|| -> Result<ExecDir> {
        fs::create_dir_all(&merged).with_context(|| format!("{} を作れない", merged.display()))?;
        let mut pkg = json!({ "name": name, "version": pkg_version, "private": true });
        if !deps.is_empty() {
            pkg["dependencies"] = json!(deps);
        }
        fs::write(
            merged.join("package.json"),
            serde_json::to_string_pretty(&pkg)?,
        )?;
        let toolconfig = serde_json::to_value(&config)?;
        generate_exec_dir(
            npm,
            &GenerateInput {
                toolset_dir: &merged,
                name,
                version: &pkg_version,
                config: &config,
                allow: &allow,
                with_wrapper: true,
                root: &root,
                tool_dirs: &tool_dirs,
                toolconfig: Some(&toolconfig),
                selected: Some(&info),
            },
        )
    })();
    let _ = fs::remove_dir_all(&merged);
    let exec = result?;
    Ok(PreparedToolset {
        key: exec.key,
        package_root: exec.package_root,
        node,
        wrapper: exec.wrapper,
        config,
    })
}

/// `base/rel` を返す。途中と末尾に symlink があれば誤り（取り出した物の外を読まない）。
fn no_symlink(base: &Path, rel: &str) -> Result<PathBuf> {
    let mut p = base.to_path_buf();
    for c in rel.split('/') {
        p.push(c);
        let m = fs::symlink_metadata(&p).with_context(|| format!("{rel} が無い"))?;
        if m.file_type().is_symlink() {
            bail!("{rel} が symlink");
        }
    }
    Ok(p)
}

/// Node.js の実行 file の絶対 path。npm を起こす時と同じ PATH から探す。
fn find_node(npm: &Npm) -> Result<PathBuf> {
    let path: Option<OsString> = npm
        .envs
        .iter()
        .rev()
        .find(|(k, _)| k == "PATH")
        .map(|(_, v)| v.clone())
        .or_else(|| std::env::var_os("PATH"));
    let Some(path) = path else {
        bail!("PATH が無く node を探せない");
    };
    for dir in std::env::split_paths(&path) {
        let p = dir.join("node");
        let executable = fs::metadata(&p)
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        if executable {
            return std::path::absolute(&p)
                .with_context(|| format!("{} を絶対 path にできない", p.display()));
        }
    }
    bail!("PATH に node が無い")
}

/// 生成 package の version。選んだ version が SemVer として読める時は先頭の `v` を外した形。
fn package_version(manifest_version: &str) -> Option<String> {
    let core = manifest_version
        .strip_prefix('v')
        .filter(|rest| SemVer::parse(rest).is_some())
        .unwrap_or(manifest_version);
    SemVer::parse(core).map(|_| core.to_string())
}

/// `dir/package.json` の `dependencies`。file が無い・項が無い時は空。symlink は誤り。
fn dependencies(dir: &Path) -> Result<BTreeMap<String, Value>> {
    let path = dir.join("package.json");
    match fs::symlink_metadata(&path) {
        Ok(m) if m.file_type().is_symlink() => bail!("{} が symlink", path.display()),
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e).with_context(|| format!("{} を読めない", path.display())),
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("{} を読めない", path.display()))?;
    let v: Value =
        serde_json::from_str(&text).with_context(|| format!("{} が不正", path.display()))?;
    Ok(v.get("dependencies")
        .and_then(Value::as_object)
        .map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default())
}
