//! toolset の取得（設計 2 章「toolset の取得」、docs/toolset-manifest.md 4 章・6 章。TS-B #27）。
//! `npm pack <toolset> --json` で tarball を取り、展開する。
//!
//! - 位置引数の新旧の判別は `parse_spec`（中身は `toolset_spec`）。取得先の prefix を解く境界はここだけ。
//! - 新記法 `owner@repo[@version]` は `github:owner/repo`（既定の branch）を npm に取らせる。
//!   version は manifest の選択キーで、ref にしない。
//! - root の `.superbash.json` は、取った同じ snapshot から読んで `FetchedToolset::manifest` に入れる。
//! - SHA 指定の tool は `fetch_tool_at`。同じ repo のその commit を `npm pack <repo>#<sha>` で取り、
//!   `tools/<name>/` の dir を返す。npm は branch 名・短い SHA・既定の branch に無い commit でも取れて
//!   しまうので、取る前に、形（小文字の 16 進 40 桁）と、既定の branch の履歴にある事を git で確かめる。
//!   失敗した時に既定の branch の物で代える事はしない。
//! - local（`--toolset-file`）は `fetch_local`。定義 file の親 dir を toolset の root にする（何も書かない）。

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Output;

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use tar::Archive;

use crate::npm::{Npm, PackResult};
pub use crate::toolset_spec::{SpecError, SpecErrorKind, ToolsetSpec};

/// repo の root の定義 file の名前。
pub const MANIFEST_FILE: &str = crate::manifest::MANIFEST_PATH;

/// 取った物の出どころ（SHA 指定の tool の取得に使う）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// 旧記法。npm に渡した文字列（相対 path は解いた後）
    Npm(String),
    /// 新記法の GitHub の repo
    GitHub { owner: String, repo: String },
    /// local の定義 file（絶対 path）
    LocalFile(PathBuf),
}

#[derive(Debug, Clone)]
pub struct FetchedToolset {
    /// 展開した toolset の root（tarball の `package/`）。local は定義 file の親 dir
    pub dir: PathBuf,
    pub name: String,
    pub version: String,
    /// 取った tarball。local は tarball が無いので空の path
    pub tarball: PathBuf,
    /// 出どころ
    pub source: Source,
    /// root の `.superbash.json` の文面（同じ snapshot から読んだ物。無ければ None）
    pub manifest: Option<String>,
}

/// 位置引数の toolset の指定を新記法か旧記法かに分ける（docs/toolset-manifest.md 2.1）。
pub fn parse_spec(spec: &str) -> Result<ToolsetSpec> {
    Ok(crate::toolset_spec::parse_toolset_spec(spec)?)
}

/// toolset の指定が local の path なら、相対 path を `base`（superbash を起動した dir）から解いて絶対にする。
/// local の判定は npm に合わせる: `.` で始まる物（`./` `../`）、`~/`、`/`、`file:`。
/// `~/` と絶対 path、`file:` の絶対（`file:/x` `file:///x` `file:~/x`）はそのまま。
/// `file:x` `file:`（のみ）と `file:/../x` `file:///./x` は相対として解く。
/// それ以外（`github:`・`user/repo`・`name@版` など）も変えない。
pub fn resolve_toolset(spec: &str, base: &Path) -> String {
    if let Some(rest) = spec.strip_prefix("file:") {
        // `file:` の直後が `/` 無しなら、`~`・`~/` 以外は相対（`file:x` `file:` も起動 dir 基点）。
        // `/{1,3}` の後に `.`・`..` が続く形は npm が相対として扱う（`file:/../x` は `file:../x` 相当）。
        let trimmed = rest.trim_start_matches('/');
        let slashes = rest.len() - trimmed.len();
        let relative = if slashes == 0 {
            rest != "~" && !rest.starts_with("~/")
        } else {
            slashes <= 3 && is_dot_relative(trimmed)
        };
        if relative {
            return format!("file:{}", base.join(trimmed).display());
        }
        return spec.to_string();
    }
    if spec.starts_with('.') {
        return base.join(spec).display().to_string();
    }
    spec.to_string()
}

/// `.` か `..` で、`/` か末尾が続く形（`./x` `../x` `.` `..`）。
fn is_dot_relative(p: &str) -> bool {
    let first = p.split('/').next().unwrap_or("");
    first == "." || first == ".."
}

/// `workdir`（既存の空 dir）に tarball を取り、`workdir/extract/package` に展開する。
/// 相対 path の toolset は、npm pack の cwd（workdir）ではなく起動した dir から解く。
/// 新記法（`owner@repo[@version]`）は GitHub の既定の branch を取る（version は取得に使わない）。
/// 失敗した時は、この関数が workdir に作った物（tarball・extract）を消して返す。
pub fn fetch_toolset(npm: &Npm, toolset: &str, workdir: &Path) -> Result<FetchedToolset> {
    let (npm_spec, source) = match parse_spec(toolset)? {
        ToolsetSpec::Legacy(s) => {
            let cwd = std::env::current_dir().context("起動した dir を取れない")?;
            let resolved = resolve_toolset(&s, &cwd);
            (resolved.clone(), Source::Npm(resolved))
        }
        spec @ ToolsetSpec::GitHub { .. } => {
            let npm_spec = spec.npm_spec();
            let ToolsetSpec::GitHub { owner, repo, .. } = spec else {
                unreachable!()
            };
            (npm_spec, Source::GitHub { owner, repo })
        }
    };
    let (dir, packed, tarball) = pack_and_extract(npm, &npm_spec, workdir)?;
    let manifest = match read_manifest(&dir) {
        Ok(m) => m,
        Err(e) => {
            let _ = fs::remove_dir_all(workdir.join("extract"));
            let _ = fs::remove_file(&tarball);
            return Err(e);
        }
    };
    Ok(FetchedToolset {
        dir,
        name: packed.name,
        version: packed.version,
        tarball,
        source,
        manifest,
    })
}

/// `npm pack <spec>` を `dest` に取り、`dest/extract/package` に展開する。失敗したら作った物を消す。
fn pack_and_extract(npm: &Npm, spec: &str, dest: &Path) -> Result<(PathBuf, PackResult, PathBuf)> {
    let packed = npm.pack(OsStr::new(spec), dest, dest)?;
    if Path::new(&packed.filename).file_name() != Some(OsStr::new(&packed.filename)) {
        bail!("npm pack の返した filename が file の名前でない");
    }
    let tarball = dest.join(&packed.filename);
    let extract = dest.join("extract");
    let unpack = || -> Result<PathBuf> {
        fs::create_dir_all(&extract)?;
        let gz =
            File::open(&tarball).with_context(|| format!("{} を開けない", tarball.display()))?;
        Archive::new(GzDecoder::new(gz))
            .unpack(&extract)
            .with_context(|| format!("{} を展開できない", tarball.display()))?;
        let dir = extract.join("package");
        if !dir.is_dir() {
            bail!("tarball に package/ が無い: {}", tarball.display());
        }
        Ok(dir)
    };
    match unpack() {
        Ok(dir) => Ok((dir, packed, tarball)),
        Err(e) => {
            let _ = fs::remove_dir_all(&extract);
            let _ = fs::remove_file(&tarball);
            Err(e)
        }
    }
}

/// `dir` の root の `.superbash.json` の文面。無ければ None。普通の file でなければ誤り（symlink を辿らない）。
fn read_manifest(dir: &Path) -> Result<Option<String>> {
    let path = dir.join(MANIFEST_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("{} を調べられない", path.display())),
    };
    if !meta.is_file() {
        bail!("{} が普通の file でない", path.display());
    }
    fs::read_to_string(&path)
        .map(Some)
        .with_context(|| format!("{} を読めない", path.display()))
}

/// local の定義 file（`--toolset-file`）を読む。toolset の root は **定義 file の親 dir**
/// （`tools/<name>/`・`package.json` はそこの物）。何も書かない・npm も git も起動しない。
/// 相対 path の `file` は process の cwd から解く。
pub fn fetch_local(file: &Path) -> Result<FetchedToolset> {
    let abs = std::path::absolute(file)
        .with_context(|| format!("{} を絶対 path にできない", file.display()))?;
    let meta = fs::metadata(&abs).with_context(|| format!("定義 file {} が無い", abs.display()))?;
    if !meta.is_file() {
        bail!("定義 file {} が file でない", abs.display());
    }
    let (Some(parent), Some(file_name)) = (abs.parent(), abs.file_name()) else {
        bail!("定義 file {} の親 dir が無い", abs.display());
    };
    let dir =
        fs::canonicalize(parent).with_context(|| format!("{} を解決できない", parent.display()))?;
    let path = dir.join(file_name);
    let manifest =
        fs::read_to_string(&path).with_context(|| format!("{} を読めない", path.display()))?;
    let pj_path = dir.join("package.json");
    let pj: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&pj_path).with_context(|| {
            format!(
                "{} を読めない（定義 file の親 dir に要る）",
                pj_path.display()
            )
        })?)
        .with_context(|| format!("{} が JSON でない", pj_path.display()))?;
    let field = |k: &str| -> Result<String> {
        match pj.get(k).and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => Ok(s.to_string()),
            _ => bail!("{} に {k} が無い", pj_path.display()),
        }
    };
    Ok(FetchedToolset {
        name: field("name")?,
        version: field("version")?,
        dir,
        tarball: PathBuf::new(),
        source: Source::LocalFile(path),
        manifest: Some(manifest),
    })
}

/// SHA 指定の tool の `tools/<tool>/` の dir を返す（docs/toolset-manifest.md 4 章）。
///
/// - `sha` は小文字の 16 進 40 桁だけ（短い SHA・branch・tag・大文字は誤り。git・npm に渡す前に拒む）。
/// - remote（`Source::GitHub`・git の repo を指す `Source::Npm`）: 既定の branch の履歴にその commit が
///   ある事を git で確かめてから、`npm pack <repo>#<sha>` で `workdir/sha/<sha>/` に取る。
/// - local（`Source::LocalFile`）: 定義 file の親 dir が Git の作業 tree の根で、commit が local の object に
///   ある時だけ、`git archive` で取り出す（remote には取りに行かない。作業 tree は触らない）。
/// - 同じ SHA は 1 回だけ取る（2 回目以降は `workdir/sha/<sha>/` をそのまま使う）。
/// - 失敗は誤りで返し、既定の branch の物で代えない。取り掛けの `workdir/sha/<sha>/` は消す。
pub fn fetch_tool_at(
    npm: &Npm,
    source: &Source,
    sha: &str,
    tool: &str,
    workdir: &Path,
) -> Result<PathBuf> {
    check_sha(sha)?;
    check_tool_name(tool)?;
    let base = workdir.join("sha").join(sha);
    let root = base.join("extract").join("package");
    let done = base.join(".done");
    if !done.is_file() {
        if base.exists() {
            fs::remove_dir_all(&base)?;
        }
        fs::create_dir_all(&base)?;
        let fetched = match source {
            Source::LocalFile(file) => local_commit(npm, file, sha, &root),
            _ => remote_commit(npm, source, sha, &base),
        }
        .and_then(|()| Ok(fs::write(&done, b"")?));
        if let Err(e) = fetched {
            let _ = fs::remove_dir_all(&base);
            return Err(e.context(format!(
                "tool {tool:?} の sha {sha} を取れない（既定の branch の物では代えない）"
            )));
        }
    }
    tool_dir(&root, tool).with_context(|| format!("commit {sha} の tool {tool:?} を使えない"))
}

/// `fetch_tool_at` が取った commit `sha` の root（その commit の `package.json`（あれば）と `tools/` がある）。
pub fn commit_root(workdir: &Path, sha: &str) -> PathBuf {
    workdir
        .join("sha")
        .join(sha)
        .join("extract")
        .join("package")
}

/// `root/tools/<tool>` が、symlink でない dir で、中の symlink が tool の dir の外を向かない事を確かめて返す。
/// SHA の無い tool（snapshot・local の親 dir）にも使える。
pub fn tool_dir(root: &Path, tool: &str) -> Result<PathBuf> {
    check_tool_name(tool)?;
    let tools = root.join("tools");
    let dir = tools.join(tool);
    for p in [&tools, &dir] {
        let meta = fs::symlink_metadata(p).with_context(|| format!("{} が無い", p.display()))?;
        if !meta.is_dir() {
            bail!("{} が dir でない（symlink は辿らない）", p.display());
        }
    }
    let real = fs::canonicalize(&dir)?;
    check_no_escape(&real, &real)?;
    Ok(dir)
}

fn check_no_escape(real_root: &Path, dir: &Path) -> Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        let ft = e.file_type()?;
        if ft.is_symlink() {
            let target = fs::canonicalize(&p)
                .with_context(|| format!("symlink {} の先が無い", p.display()))?;
            if !target.starts_with(real_root) {
                bail!("symlink {} が tool の dir の外を向いている", p.display());
            }
        } else if ft.is_dir() {
            check_no_escape(real_root, &p)?;
        }
    }
    Ok(())
}

fn check_sha(sha: &str) -> Result<()> {
    if sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Ok(());
    }
    bail!(
        "sha {sha:?} が不正（小文字の 16 進 40 桁の commit SHA だけ。短い SHA・branch・tag は不可）"
    )
}

fn check_tool_name(tool: &str) -> Result<()> {
    if tool.is_empty() || tool == "." || tool == ".." || tool.contains(['/', '\\', '\0']) {
        bail!("tool の名前 {tool:?} が不正（path の 1 要素だけ）");
    }
    Ok(())
}

/// SHA の取得に使う、git の URL と npm に渡す指定（`<repo>#<sha>`）。
/// git の repo だと分かる出どころだけ（registry の package・local の dir・ref 付きの指定は拒む）。
fn remote_of(source: &Source, sha: &str) -> Result<(String, String)> {
    let github = |owner: &str, repo: &str| {
        (
            format!("https://github.com/{owner}/{repo}.git"),
            format!("github:{owner}/{repo}#{sha}"),
        )
    };
    match source {
        Source::GitHub { owner, repo } => Ok(github(owner, repo)),
        Source::Npm(spec) => {
            if spec.contains('#') {
                bail!("ref（#…）の付いた toolset の指定では、SHA 指定の tool を取れない");
            }
            if let Some(url) = spec.strip_prefix("git+") {
                return Ok((url.to_string(), format!("{spec}#{sha}")));
            }
            let short = spec.strip_prefix("github:").unwrap_or(spec);
            let ok = |s: &str| {
                !s.is_empty()
                    && s != "."
                    && s != ".."
                    && s.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
            };
            if let Some((owner, repo)) = short.split_once('/')
                && ok(owner)
                && ok(repo)
            {
                return Ok(github(owner, repo));
            }
            bail!(
                "この toolset の指定からは SHA 指定の tool を取れない（git の repo の指定が要る: owner@repo・github:owner/repo・git+…）"
            )
        }
        Source::LocalFile(_) => unreachable!("local は local_commit で扱う"),
    }
}

fn run_git(npm: &Npm, dir: &Path, args: &[&str]) -> Result<Output> {
    npm.git()
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(args)
        .output()
        .context("git を起動できない")
}

/// remote の repo の commit `sha` を `base` に取って展開する（`base/extract/package`）。
fn remote_commit(npm: &Npm, source: &Source, sha: &str, base: &Path) -> Result<()> {
    let (url, npm_spec) = remote_of(source, sha)?;
    let verify = base.join("verify.git");
    let checked = verify_on_default_branch(npm, &url, sha, &verify);
    let _ = fs::remove_dir_all(&verify);
    checked?;
    pack_and_extract(npm, &npm_spec, base)?;
    Ok(())
}

/// `sha` が repo の既定の branch（remote の HEAD）の履歴にある事を確かめる。
/// URL に認証の情報が入り得るので、git の出力は誤りの文に入れない。
fn verify_on_default_branch(npm: &Npm, url: &str, sha: &str, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    if !run_git(npm, dir, &["init", "-q", "--bare", "."])?
        .status
        .success()
    {
        bail!("git init が失敗");
    }
    let fetch = run_git(npm, dir, &["fetch", "-q", "--no-tags", "--", url, "HEAD"])?;
    if !fetch.status.success() {
        bail!(
            "repo の既定の branch を git fetch できない（{}）",
            fetch.status
        );
    }
    let anc = run_git(
        npm,
        dir,
        &["merge-base", "--is-ancestor", sha, "FETCH_HEAD"],
    )?;
    if anc.status.success() {
        return Ok(());
    }
    bail!(
        "commit {sha} が repo の既定の branch の履歴に無い（届かない SHA・別の repo の SHA・別の ref の commit）"
    )
}

/// local の repo の commit `sha` の `tools/` を `root`（`…/extract/package`）に取り出す。
fn local_commit(npm: &Npm, file: &Path, sha: &str, root: &Path) -> Result<()> {
    let Some(dir) = file.parent() else {
        bail!("定義 file の親 dir が無い");
    };
    let refuse = "local の定義の sha は、定義 file の親 dir が Git の作業 tree の根の時だけ使える（remote には取りに行かない）";
    let top = run_git(npm, dir, &["rev-parse", "--show-toplevel"])?;
    if !top.status.success() {
        bail!("{refuse}: {} は Git の作業 tree でない", dir.display());
    }
    let top = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim_end_matches(['\n', '\r']));
    let same = match (fs::canonicalize(&top), fs::canonicalize(dir)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        bail!("{refuse}: {} は作業 tree の根でない", dir.display());
    }
    let commit = format!("{sha}^{{commit}}");
    if !run_git(npm, dir, &["cat-file", "-e", &commit])?
        .status
        .success()
    {
        bail!("commit {sha} が local の repo に無い（remote には取りに行かない）");
    }
    let archive = run_git(npm, dir, &["archive", "--format=tar", sha, "tools"])?;
    if !archive.status.success() {
        bail!("commit {sha} に tools/ が無い");
    }
    fs::create_dir_all(root)?;
    Archive::new(Cursor::new(archive.stdout))
        .unpack(root)
        .context("git archive の出力を展開できない")?;
    // dependencies の照合（契約 4 章）に使う。その commit に package.json が無ければ置かない
    let pj = run_git(npm, dir, &["show", &format!("{sha}:package.json")])?;
    if pj.status.success() {
        fs::write(root.join("package.json"), &pj.stdout)?;
    }
    Ok(())
}

/// GitHub の repo の既定の branch の snapshot（#36。利用側の `source` の取得）。
/// 同じ repo は 1 回だけ取り、`path` ごとの取り出しは [`snapshot_subdir`] で行う。
pub struct RepoSnapshot {
    git_dir: PathBuf,
    /// 実際に取った commit の SHA
    pub sha: String,
}

/// `owner/repo` の既定の branch（remote の HEAD）を `dest/repo.git` に取る。
/// repo の root の `package.json` には頼らない（npm pack を使わない）。失敗したら作った物を消す。
/// URL に認証の情報が入り得るので、git の出力は誤りの文に入れない。
pub fn fetch_repo_snapshot(
    npm: &Npm,
    owner: &str,
    repo: &str,
    dest: &Path,
) -> Result<RepoSnapshot> {
    let url = format!("https://github.com/{owner}/{repo}.git");
    let git_dir = dest.join("repo.git");
    let fetched = (|| -> Result<String> {
        fs::create_dir_all(&git_dir)?;
        if !run_git(npm, &git_dir, &["init", "-q", "--bare", "."])?
            .status
            .success()
        {
            bail!("git init が失敗");
        }
        let fetch = run_git(
            npm,
            &git_dir,
            &["fetch", "-q", "--no-tags", "--depth=1", "--", &url, "HEAD"],
        )?;
        if !fetch.status.success() {
            bail!(
                "{owner}@{repo} の既定の branch を git fetch できない（{}）",
                fetch.status
            );
        }
        let head = run_git(
            npm,
            &git_dir,
            &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        )?;
        if !head.status.success() {
            bail!("{owner}@{repo} の取った commit を読めない");
        }
        let sha = String::from_utf8_lossy(&head.stdout).trim().to_string();
        check_sha(&sha)?;
        Ok(sha)
    })();
    match fetched {
        Ok(sha) => Ok(RepoSnapshot { git_dir, sha }),
        Err(e) => {
            let _ = fs::remove_dir_all(&git_dir);
            Err(e)
        }
    }
}

/// snapshot の `path`（無ければ root）の下を `dest` に取り出す（取り直さない）。
/// `path` は repo の中の dir だけ（絶対・`..`・symlink・file は誤り）。失敗したら `dest` を消す。
pub fn snapshot_subdir(
    npm: &Npm,
    snap: &RepoSnapshot,
    path: Option<&str>,
    dest: &Path,
) -> Result<PathBuf> {
    let tree = match path {
        Some(p) => {
            let ok = !p.is_empty()
                && !p.contains('\\')
                && !p.chars().any(char::is_control)
                && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..");
            if !ok {
                bail!("path が repo の中の相対 path でない: {p:?}");
            }
            format!("{}:{p}", snap.sha)
        }
        None => format!("{}^{{tree}}", snap.sha),
    };
    let shown = path.unwrap_or(".");
    // git は tree の path の途中の symlink を辿らない。symlink・file は tree でないので弾く。
    let kind = run_git(npm, &snap.git_dir, &["cat-file", "-t", &tree])?;
    if !kind.status.success() || String::from_utf8_lossy(&kind.stdout).trim() != "tree" {
        bail!("commit {} に dir {shown:?} が無い", snap.sha);
    }
    let archive = run_git(npm, &snap.git_dir, &["archive", "--format=tar", &tree])?;
    if !archive.status.success() {
        bail!("commit {} の {shown:?} を取り出せない", snap.sha);
    }
    let unpacked = fs::create_dir_all(dest)
        .map_err(anyhow::Error::from)
        .and_then(|()| {
            Archive::new(Cursor::new(archive.stdout))
                .unpack(dest)
                .context("git archive の出力を展開できない")
        });
    if let Err(e) = unpacked {
        let _ = fs::remove_dir_all(dest);
        return Err(e);
    }
    Ok(dest.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> String {
        resolve_toolset(s, Path::new("/work/proj"))
    }

    #[test]
    fn relative_paths_are_resolved_from_base() {
        assert_eq!(r("./probe-tools"), "/work/proj/./probe-tools");
        assert_eq!(r("../probe-tools"), "/work/proj/../probe-tools");
        assert_eq!(r("."), "/work/proj/.");
        assert_eq!(r("file:./x"), "file:/work/proj/./x");
        assert_eq!(r("file:../x"), "file:/work/proj/../x");
        assert_eq!(r("file:/./x"), "file:/work/proj/./x");
        assert_eq!(r("file:/../x"), "file:/work/proj/../x");
        assert_eq!(r("file:///../x"), "file:/work/proj/../x");
        assert_eq!(r("file:.."), "file:/work/proj/..");
        assert_eq!(r(".hid"), "/work/proj/.hid");
        assert_eq!(r("./.hid"), "/work/proj/./.hid");
        assert_eq!(r("file:x"), "file:/work/proj/x");
        assert_eq!(r("file:"), "file:/work/proj/");
        assert_eq!(r("file:///./x"), "file:/work/proj/./x");
    }

    #[test]
    fn absolute_and_non_local_specs_are_unchanged() {
        for s in [
            "/abs/tools",
            "~/tools",
            "file:/abs/x",
            "file:///abs/x",
            "~",
            "file:/.hid",
            "file:////../x",
            "file:~/x",
            "github:agent-hand/superbash-bantou",
            "agent-hand/superbash-bantou",
            "@example/tools@1.2.0",
            "tools@1.0.0",
            "tools",
        ] {
            assert_eq!(r(s), s);
        }
    }

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn remote_of_maps_git_sources_only() {
        let gh = (
            "https://github.com/o/r.git".to_string(),
            format!("github:o/r#{SHA}"),
        );
        let src = Source::GitHub {
            owner: "o".into(),
            repo: "r".into(),
        };
        assert_eq!(remote_of(&src, SHA).unwrap(), gh);
        assert_eq!(
            remote_of(&Source::Npm("github:o/r".into()), SHA).unwrap(),
            gh
        );
        assert_eq!(remote_of(&Source::Npm("o/r".into()), SHA).unwrap(), gh);
        assert_eq!(
            remote_of(&Source::Npm("git+file:///x/b.git".into()), SHA).unwrap(),
            (
                "file:///x/b.git".to_string(),
                format!("git+file:///x/b.git#{SHA}")
            )
        );
        for s in [
            "tools",
            "tools@1.0.0",
            "@scope/tools",
            "/abs/tools",
            "file:/abs/x",
            "https://example.com/t.tgz",
            "github:o/r#main",
            "git+file:///x/b.git#side",
        ] {
            assert!(remote_of(&Source::Npm(s.into()), SHA).is_err(), "{s}");
        }
    }

    #[test]
    fn sha_and_tool_name_forms() {
        assert!(check_sha(SHA).is_ok());
        for s in [
            "",
            "0123456",
            "main",
            &SHA.to_uppercase(),
            &format!("{SHA}0"),
            &format!(" {SHA}"),
        ] {
            assert!(check_sha(s).is_err(), "{s:?}");
        }
        assert!(check_tool_name("lint-cli").is_ok());
        for t in ["", ".", "..", "a/b", "a\\b", "../x"] {
            assert!(check_tool_name(t).is_err(), "{t:?}");
        }
    }

    #[test]
    fn parse_spec_is_the_contract_entry() {
        assert_eq!(
            parse_spec("agent-hand@superbash-bantou@0.1.1").unwrap(),
            ToolsetSpec::GitHub {
                owner: "agent-hand".into(),
                repo: "superbash-bantou".into(),
                version: Some("0.1.1".into())
            }
        );
        assert!(parse_spec("gitlab:owner@repo").is_err());
    }
}
