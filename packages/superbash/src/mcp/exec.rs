//! command の実行（設計 4 章）。
//!
//! `<node> <wrapper> <name> <args の JSON>` を shell・npx・npm を経ずに起動し（`docs/exec-contract.md` 5 章）、
//! foreground は時間の上限で止める。background は出力を file に書き、実行の id と path を返す（上限は掛けない）。

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{FileExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde_json::json;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::sync::Notify;

use crate::config::split_seq;
use crate::prepared::PreparedToolset;
use crate::sandbox::{SANDBOX_ENV, Sandbox};

/// 時間の上限の既定（全 command 共通）。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// 呼ぶ時の timeout（ミリ秒。省略時は既定）。
pub fn resolve_timeout(timeout_ms: Option<u64>) -> Duration {
    timeout_ms.map_or(DEFAULT_TIMEOUT, Duration::from_millis)
}

/// 止めた後に、読み取りの task が残りの出力を渡すのを待つ上限。
const DRAIN_WAIT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    /// shell と同じく、signal で終わった時は 128 + signal
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

/// 登録 step の結果。stderr の本文は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedOutcome {
    pub stdout: Vec<u8>,
    pub stderr_bytes: usize,
    pub stdout_exceeded: bool,
    pub stderr_exceeded: bool,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

#[derive(Debug, Clone)]
pub struct Background {
    pub id: String,
    /// stdout と stderr を合わせた出力
    pub output: PathBuf,
    /// 状態（running / exited / failed）と終了 code の JSON
    pub status: PathBuf,
}

/// MCP で返す量の上限。offset と next_offset は UTF-8 の文字数ではなく byte 数。
pub const MAX_BACKGROUND_BYTES: usize = 65536;

struct JobRecord {
    // 発行時に開いた file だけを読む。後から path を差し替えても別の file は読まない。
    output: File,
    status: Arc<Mutex<serde_json::Value>>,
}

pub struct BackgroundRead {
    pub status: serde_json::Value,
    pub output: String,
    pub next_offset: u64,
    pub available_bytes: u64,
}

/// tool の process へ渡す project 名の env（正しい値の時だけ）。
pub const PROJECT_ENV: &str = "SUPERBASH_PROJECT";
/// header の状態の env（`valid`・`missing`・`invalid`）。値そのものは入れない。
pub const PROJECT_STATE_ENV: &str = "SUPERBASH_PROJECT_STATE";
/// 資格情報の保存の根の env。server が決めた絶対 path だけを渡す（request・args・server の env からは決めない）。
pub const CREDENTIAL_ROOT_ENV: &str = "SUPERBASH_CREDENTIAL_ROOT";

/// 資格情報の保存の根を server の環境から決める: `$XDG_STATE_HOME`（絶対 path の時だけ）、
/// 無ければ `$HOME/.local/state` の下の `superbash/credentials`。どちらも使えなければ None
/// （env を渡さず、tool の側が拒否する）。npm cache の下には置かない。
pub fn credential_root_from(
    xdg_state_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let abs = |v: Option<&std::ffi::OsStr>| v.map(PathBuf::from).filter(|p| p.is_absolute());
    let state =
        abs(xdg_state_home).or_else(|| abs(home).map(|h| h.join(".local").join("state")))?;
    Some(state.join("superbash").join("credentials"))
}

/// project の資格情報の scope dir: `<root>/<sha256("project:<name>") の hex 先頭 32 文字>`。
/// commands の `src/lib/credentials.ts` と同じ算出（command ごとの dir はこの下）。
pub fn credential_scope_dir(root: &std::path::Path, project: &str) -> PathBuf {
    use sha2::{Digest, Sha256};
    let hex: String = Sha256::digest(format!("project:{project}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    root.join(&hex[..32])
}

/// 利用側が header `X-Superbash-Project` で指定した project 名を、server 側で確かめた結果（request ごと）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProjectScope {
    /// header が無い
    #[default]
    Missing,
    /// 型に合わない・空・複数ある
    Invalid,
    /// 型に合う値（1〜64 文字、先頭は英数字、以降は英数字と `.` `_` `-`）
    Valid(String),
}

fn valid_project_name(v: &[u8]) -> bool {
    (1..=64).contains(&v.len())
        && v[0].is_ascii_alphanumeric()
        && v.iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

impl ProjectScope {
    /// 同じ名前の header の値の列から決める。前後の空白の除去や正規化はしない。
    pub fn from_header_values(values: &[&[u8]]) -> Self {
        match values {
            [] => ProjectScope::Missing,
            [v] if valid_project_name(v) => {
                ProjectScope::Valid(String::from_utf8_lossy(v).into_owned())
            }
            _ => ProjectScope::Invalid,
        }
    }

    pub fn state(&self) -> &'static str {
        match self {
            ProjectScope::Missing => "missing",
            ProjectScope::Invalid => "invalid",
            ProjectScope::Valid(_) => "valid",
        }
    }
}

pub struct Runner {
    jobs: Mutex<HashMap<String, JobRecord>>,
    /// 準備済みの toolset（node・wrapper・package_root と定義）。`Runner` は key ごとに 1 つ
    prepared: Arc<PreparedToolset>,
    runs_dir: PathBuf,
    seq: AtomicU64,
    /// `--sandbox` の時の方針（command の名前から tool を引く木は `prepared` の定義）
    sandbox: Option<Sandbox>,
    /// 資格情報の保存の根（server が決めた絶対 path）。無い時は env を渡さず、tool の側が拒否する
    credential_root: Option<PathBuf>,
    /// 共通の資格情報の保存（Issue #96）。server が読み書きし、tool の process へは場所を渡さない
    credentials: Option<Arc<crate::credential::CredentialManager>>,
    /// 共通の保存の根。sandbox の中の tool からの読取り・書込みを拒否する
    credential_deny: Option<PathBuf>,
}

/// `node`・`wrapper`・`package_root` が無い時は明示の誤り（npx・npm でやり直さない）。
fn check_prepared(p: &PreparedToolset) -> Result<()> {
    for (what, path, is_dir) in [
        ("package_root", &p.package_root, true),
        ("node", &p.node, false),
        ("wrapper", &p.wrapper, false),
    ] {
        if !path.is_absolute() {
            bail!("{what} が絶対 path でない: {}", path.display());
        }
        let found = if is_dir {
            path.is_dir()
        } else {
            path.is_file()
        };
        if !found {
            bail!(
                "{what} が無い: {}（npx・npm ではやり直さない）",
                path.display()
            );
        }
    }
    if !p.wrapper.starts_with(&p.package_root) {
        bail!(
            "wrapper が package_root の下に無い: {}",
            p.wrapper.display()
        );
    }
    Ok(())
}

/// drop した時に、process group ごと止める（要求の取り消しでも残さない）。
struct GroupKill(Option<u32>);

impl GroupKill {
    fn new(child: &Child) -> Self {
        GroupKill(child.id())
    }

    fn kill(&self) {
        if let Some(pid) = self.0 {
            // SAFETY: killpg は引数の整数だけを使う。対象は自分が作った process group。
            unsafe {
                libc::killpg(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }

    fn disarm(mut self) {
        self.0 = None;
    }
}

impl Drop for GroupKill {
    fn drop(&mut self) {
        self.kill();
    }
}

fn exit_code(status: ExitStatus) -> Option<i32> {
    status.code().or_else(|| status.signal().map(|s| 128 + s))
}

impl Runner {
    pub fn new(prepared: Arc<PreparedToolset>, runs_dir: PathBuf) -> Self {
        Runner {
            jobs: Mutex::new(HashMap::new()),
            prepared,
            runs_dir,
            seq: AtomicU64::new(0),
            sandbox: None,
            credential_root: None,
            credentials: None,
            credential_deny: None,
        }
    }

    /// 共通の資格情報の保存を渡す（Issue #96）。`root` はその保存の根で、tool の process へは
    /// env でも渡さず、sandbox の中からは読めず・書けない場所にする。
    pub fn with_credentials(
        mut self,
        manager: Arc<crate::credential::CredentialManager>,
        root: Option<PathBuf>,
    ) -> Self {
        self.credentials = Some(manager);
        self.credential_deny = root;
        self
    }

    /// 共通の資格情報の保存（渡されていない時は None）。
    pub fn credentials(&self) -> Option<&Arc<crate::credential::CredentialManager>> {
        self.credentials.as_ref()
    }

    /// 資格情報の保存の根を決める（絶対 path。tool の process へ `SUPERBASH_CREDENTIAL_ROOT` で渡す）。
    pub fn with_credential_root(mut self, root: PathBuf) -> Self {
        self.credential_root = Some(root);
        self
    }

    /// tool の process を sandbox の中で起こす（wrapper に prefix を渡す）。
    pub fn with_sandbox(mut self, sandbox: Sandbox) -> Self {
        self.sandbox = Some(sandbox);
        self
    }

    /// 同一性の key（契約 3.3）。
    pub fn key(&self) -> &str {
        &self.prepared.key
    }

    fn command(&self, name: &str, args_json: &str, project: &ProjectScope) -> Result<Command> {
        let p = &self.prepared;
        check_prepared(p)?;
        let mut c = Command::new(&p.node);
        if let Some(sb) = &self.sandbox {
            // 名前が引けない時は wrapper も引けず、tool を起こさずに使い方の誤りで終わる。
            let top = split_seq(name)
                .first()
                .and_then(|w| p.commands().iter().find(|c| c.name == *w));
            if let Some(top) = top {
                // 資格情報は project の scope dir だけ書ける（保存の根の全体は write に入れない）。
                // sandbox の仕組みは無い path を扱えないことがあるので、渡す前に 0700 で作る。
                let mut extra = Vec::new();
                if let (Some(root), ProjectScope::Valid(v)) = (&self.credential_root, project)
                    && root.is_absolute()
                {
                    use std::os::unix::fs::DirBuilderExt;
                    let dir = credential_scope_dir(root, v);
                    std::fs::DirBuilder::new()
                        .recursive(true)
                        .mode(0o700)
                        .create(&dir)
                        .with_context(|| {
                            format!("資格情報の scope dir を作れない: {}", dir.display())
                        })?;
                    extra.push(dir);
                }
                // 共通の保存の根は、tool の process からは読めず・書けない（Issue #96）
                let deny: Vec<PathBuf> = self.credential_deny.iter().cloned().collect();
                let prefix: Vec<String> = sb
                    .prefix_for_deny(top.tool_name(), &extra, &deny)?
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect();
                c.env(SANDBOX_ENV, serde_json::to_string(&prefix)?);
            }
        }
        // server の env から継いだ値を scope と誤認させない。正しい値の時だけ渡す。
        c.env_remove(PROJECT_ENV);
        if let ProjectScope::Valid(v) = project {
            c.env(PROJECT_ENV, v);
        }
        c.env(PROJECT_STATE_ENV, project.state());
        // 保存の根も server の env からは継がない。server が決めた絶対 path の時だけ渡す。
        c.env_remove(CREDENTIAL_ROOT_ENV);
        if let Some(root) = &self.credential_root {
            if !root.is_absolute() {
                bail!("資格情報の保存の根が絶対 path でない: {}", root.display());
            }
            c.env(CREDENTIAL_ROOT_ENV, root);
        }
        c.arg(&p.wrapper).arg(name).arg(args_json);
        c.stdin(Stdio::null()).process_group(0);
        Ok(c)
    }

    /// 登録の葉を起こす。保存の根は渡さず、scope dir も write に足さない（資格情報 I/F 5.5・P-6）。
    fn command_registration(
        &self,
        name: &str,
        args_json: &str,
        project: &ProjectScope,
    ) -> Result<Command> {
        let p = &self.prepared;
        check_prepared(p)?;
        let mut c = Command::new(&p.node);
        if let Some(sb) = &self.sandbox {
            let top = split_seq(name)
                .first()
                .and_then(|w| p.commands().iter().find(|c| c.name == *w));
            if let Some(top) = top {
                // 共通の保存の根は、登録コマンドからも読めず・書けない（Issue #96、T-40）
                let deny: Vec<PathBuf> = self.credential_deny.iter().cloned().collect();
                let prefix: Vec<String> = sb
                    .prefix_for_deny(top.tool_name(), &[], &deny)?
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect();
                c.env(SANDBOX_ENV, serde_json::to_string(&prefix)?);
            }
        }
        c.env_remove(PROJECT_ENV);
        if let ProjectScope::Valid(v) = project {
            c.env(PROJECT_ENV, v);
        }
        c.env(PROJECT_STATE_ENV, project.state());
        c.env_remove(CREDENTIAL_ROOT_ENV);
        c.arg(&p.wrapper).arg(name).arg(args_json);
        c.stdin(Stdio::null()).process_group(0);
        Ok(c)
    }

    /// 登録の 1 step。stdout・stderr は byte 上限で切り、超えたら process group を止める。
    /// stderr の本文は返さない。既存の `run_scoped_stdin` は呼ばない。
    pub async fn run_registration_bounded(
        &self,
        name: &str,
        args_json: &str,
        timeout: Duration,
        project: &ProjectScope,
        stdin: &[u8],
        stdout_limit: usize,
        stderr_limit: usize,
    ) -> Result<BoundedOutcome> {
        let mut cmd = self.command_registration(name, args_json, project)?;
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::piped());
        let mut child = cmd.spawn().context("node を起動できない")?;
        let guard = GroupKill::new(&child);
        if let Some(mut pipe) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            let _ = pipe.write_all(stdin).await;
            let _ = pipe.shutdown().await;
        }

        let out = Arc::new(Mutex::new(Vec::new()));
        let err = Arc::new(Mutex::new(Vec::new()));
        let out_ex = Arc::new(AtomicBool::new(false));
        let err_ex = Arc::new(AtomicBool::new(false));
        let notify = Arc::new(Notify::new());
        let t_out = tokio::spawn(pump_capped(
            child.stdout.take().unwrap(),
            out.clone(),
            stdout_limit,
            out_ex.clone(),
            notify.clone(),
        ));
        let t_err = tokio::spawn(pump_capped(
            child.stderr.take().unwrap(),
            err.clone(),
            stderr_limit,
            err_ex.clone(),
            notify.clone(),
        ));

        let waited = {
            let wait = child.wait();
            tokio::pin!(wait);
            tokio::time::timeout(timeout, async {
                loop {
                    tokio::select! {
                        status = &mut wait => return Ok(status),
                        _ = notify.notified() => {
                            if out_ex.load(Ordering::Relaxed) || err_ex.load(Ordering::Relaxed) {
                                return Err(());
                            }
                        }
                    }
                }
            })
            .await
        };

        let (exit, timed_out, exceeded) = match waited {
            Ok(Ok(status)) => (exit_code(status?), false, false),
            Ok(Err(())) => {
                guard.kill();
                let _ = child.wait().await;
                (None, false, true)
            }
            Err(_) => {
                guard.kill();
                let _ = child.wait().await;
                (None, true, false)
            }
        };
        guard.disarm();
        let _ = tokio::time::timeout(DRAIN_WAIT, async {
            let _ = t_out.await;
            let _ = t_err.await;
        })
        .await;
        let stdout_exceeded = exceeded && out_ex.load(Ordering::Relaxed);
        let stderr_exceeded = exceeded && err_ex.load(Ordering::Relaxed);
        let stdout = out.lock().unwrap().clone();
        let stderr_bytes = err.lock().unwrap().len();
        Ok(BoundedOutcome {
            stdout,
            stderr_bytes,
            stdout_exceeded,
            stderr_exceeded,
            exit_code: exit,
            timed_out,
        })
    }

    /// 完了するか時間切れまで待ち、その時までの出力を返す。
    pub async fn run(&self, name: &str, args_json: &str, timeout: Duration) -> Result<Outcome> {
        self.run_scoped(name, args_json, timeout, &ProjectScope::Missing)
            .await
    }

    /// `run` と同じ。project 名の scope（request ごと）を tool の process へ渡す。
    pub async fn run_scoped(
        &self,
        name: &str,
        args_json: &str,
        timeout: Duration,
        project: &ProjectScope,
    ) -> Result<Outcome> {
        self.run_scoped_stdin(name, args_json, timeout, project, None)
            .await
    }

    /// `run_scoped` と同じ。`stdin` がある時は、その bytes を tool の stdin へ書いて閉じる。
    /// 秘密は argv・env に載せず、ここで渡す。
    pub async fn run_scoped_stdin(
        &self,
        name: &str,
        args_json: &str,
        timeout: Duration,
        project: &ProjectScope,
        stdin: Option<&[u8]>,
    ) -> Result<Outcome> {
        let mut cmd = self.command(name, args_json, project)?;
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        if stdin.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let mut child = cmd.spawn().context("node を起動できない")?;
        let guard = GroupKill::new(&child);
        if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
            use tokio::io::AsyncWriteExt;
            // 相手が読まずに終わっても誤りにしない（結果は終了 code で見る）
            let _ = pipe.write_all(bytes).await;
            let _ = pipe.shutdown().await;
        }

        let out = Arc::new(Mutex::new(Vec::new()));
        let err = Arc::new(Mutex::new(Vec::new()));
        let t_out = tokio::spawn(pump(child.stdout.take().unwrap(), out.clone()));
        let t_err = tokio::spawn(pump(child.stderr.take().unwrap(), err.clone()));

        let waited = tokio::time::timeout(timeout, child.wait()).await;
        let (exit, timed_out) = match waited {
            Ok(status) => (exit_code(status?), false),
            Err(_) => {
                guard.kill();
                let _ = child.wait().await;
                (None, true)
            }
        };
        guard.disarm();
        // 孫が pipe を握ったままでも、待ちは上限で切る。
        let _ = tokio::time::timeout(DRAIN_WAIT, async {
            let _ = t_out.await;
            let _ = t_err.await;
        })
        .await;
        let text =
            |b: &Arc<Mutex<Vec<u8>>>| String::from_utf8_lossy(&b.lock().unwrap()).into_owned();
        Ok(Outcome {
            stdout: text(&out),
            stderr: text(&err),
            exit_code: exit,
            timed_out,
        })
    }

    /// background で起動する。出力は file に書く。
    pub async fn start_background(&self, name: &str, args_json: &str) -> Result<Background> {
        self.start_background_scoped(name, args_json, &ProjectScope::Missing)
            .await
    }

    /// `start_background` と同じ。project 名の scope（request ごと）を tool の process へ渡す。
    pub async fn start_background_scoped(
        &self,
        name: &str,
        args_json: &str,
        project: &ProjectScope,
    ) -> Result<Background> {
        self.start_background_scoped_stdin(name, args_json, project, None)
            .await
    }

    /// `start_background_scoped` と同じ。`stdin` がある時は、その bytes を tool の stdin へ書いて閉じる。
    pub async fn start_background_scoped_stdin(
        &self,
        name: &str,
        args_json: &str,
        project: &ProjectScope,
        stdin: Option<&[u8]>,
    ) -> Result<Background> {
        // 起動できない指定では、job の dir を作る前に誤りで返す。
        check_prepared(&self.prepared)?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let id = format!(
            "bg-{millis}-{}-{}",
            std::process::id(),
            self.seq.fetch_add(1, Ordering::Relaxed)
        );
        let dir = self.runs_dir.join(&id);
        fs::create_dir_all(&self.runs_dir)?;
        // 最後の dir は既存なら拒否する。過去の job や symlink を再利用しない。
        fs::DirBuilder::new()
            .create(&dir)
            .with_context(|| "job の dir を作れない")?;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        let bg = Background {
            id: id.clone(),
            output: dir.join("output"),
            status: dir.join("status.json"),
        };
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&bg.output)?;
        let reader = file.try_clone()?;

        let mut cmd = self.command(name, args_json, project)?;
        cmd.stdout(Stdio::from(file.try_clone()?))
            .stderr(Stdio::from(file));
        if stdin.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let mut child = cmd.spawn().context("node を起動できない")?;
        let guard = GroupKill::new(&child);
        if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
            use tokio::io::AsyncWriteExt;
            // 相手が読まずに終わっても誤りにしない（結果は job の状態で見る）
            let _ = pipe.write_all(bytes).await;
            let _ = pipe.shutdown().await;
        }
        write_status(&bg.status, &id, "running", None)?;

        let live_status = Arc::new(Mutex::new(json!({
            "id": id, "state": "running", "exit_code": null,
        })));
        self.jobs.lock().unwrap().insert(
            id.clone(),
            JobRecord {
                output: reader,
                status: live_status.clone(),
            },
        );
        let status_path = bg.status.clone();
        tokio::spawn(async move {
            let (state, code) = match child.wait().await {
                Ok(s) => ("exited", exit_code(s)),
                Err(_) => ("failed", None),
            };
            guard.disarm();
            let _ = write_status(&status_path, &id, state, code);
            *live_status.lock().unwrap() = json!({
                "id": id, "state": state, "exit_code": code,
            });
        });
        Ok(bg)
    }

    /// この server が発行した job だけを読む。path は受け取らず、disk の走査もしない。
    pub fn read_background(
        &self,
        id: &str,
        offset: u64,
        max_bytes: usize,
    ) -> Result<BackgroundRead> {
        if !(1..=MAX_BACKGROUND_BYTES).contains(&max_bytes) {
            bail!("max_bytes は 1..=65536");
        }
        let (file, status) = {
            let jobs = self.jobs.lock().unwrap();
            let job = jobs
                .get(id)
                .context("この server が発行した job ではない（再起動前の job も対象外）")?;
            (job.output.try_clone()?, job.status.clone())
        };
        // 完了状態を先に取得してから出力を読む。終了した直後の出力の取りこぼしを防ぐ。
        let status = status.lock().unwrap().clone();
        let available_bytes = file.metadata()?.len();
        if offset > available_bytes {
            bail!("offset が現在の出力サイズを超えている");
        }
        let mut bytes =
            vec![
                0;
                max_bytes.min((available_bytes - offset).min(MAX_BACKGROUND_BYTES as u64) as usize)
            ];
        let n = file.read_at(&mut bytes, offset)?;
        bytes.truncate(n);
        Ok(BackgroundRead {
            status,
            output: String::from_utf8_lossy(&bytes).into_owned(),
            next_offset: offset + n as u64,
            available_bytes,
        })
    }
}

async fn pump_capped<R: tokio::io::AsyncRead + Unpin>(
    mut r: R,
    into: Arc<Mutex<Vec<u8>>>,
    limit: usize,
    exceeded: Arc<AtomicBool>,
    notify: Arc<Notify>,
) {
    let mut buf = [0u8; 8192];
    while let Ok(n) = r.read(&mut buf).await {
        if n == 0 {
            break;
        }
        let mut guard = into.lock().unwrap();
        let room = limit.saturating_sub(guard.len());
        if n > room {
            guard.extend_from_slice(&buf[..room]);
            drop(guard);
            exceeded.store(true, Ordering::Relaxed);
            notify.notify_one();
            break;
        }
        guard.extend_from_slice(&buf[..n]);
    }
}

async fn pump<R: tokio::io::AsyncRead + Unpin>(mut r: R, into: Arc<Mutex<Vec<u8>>>) {
    let mut buf = [0u8; 8192];
    while let Ok(n) = r.read(&mut buf).await {
        if n == 0 {
            break;
        }
        into.lock().unwrap().extend_from_slice(&buf[..n]);
    }
}

/// 途中の状態を読まれても壊れないよう、一時 file に書いてから置き換える。
fn write_status(path: &Path, id: &str, state: &str, code: Option<i32>) -> Result<()> {
    let body = json!({
        "id": id,
        "state": state,
        "exit_code": code,
    });
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&body)? + "\n")?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_timeout_is_ten_minutes() {
        assert_eq!(resolve_timeout(None), Duration::from_secs(600));
        assert_eq!(resolve_timeout(Some(1500)), Duration::from_millis(1500));
    }
}
