//! 共通 CredentialManager の保存（Issue #96）。
//! session は process の memory だけ。project は既存の credential root の下へ原子的に保存する。
//! provider 固有の処理・登録の状態遷移・event・UI はここには置かない。

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::mcp::exec::credential_scope_dir;

/// 対象を持たない credential が使う固定の `targetKey`（P-12）。
pub const DEFAULT_TARGET_KEY: &str = "default";

/// `Session` の文字列は MCP セッション ID（`session:` 接頭辞は含めない）。
/// `Project` の文字列は project 名（`project:` 接頭辞は含めない）。
/// project の scope dir は `credential_scope_dir`（`sha256("project:<name>")` の先頭 32 文字）をそのまま使う。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ScopeId {
    Session(String),
    Project(String),
}

/// 保存層の失敗。`code` は仕様 5.10 の小文字の名前。
/// `Display` / `Debug` に秘密の値と保存根の path は出さない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialError {
    NotRegistered,
    StoreFailed,
}

impl CredentialError {
    pub fn code(&self) -> &'static str {
        match self {
            CredentialError::NotRegistered => "not_registered",
            CredentialError::StoreFailed => "store_failed",
        }
    }
}

impl std::fmt::Display for CredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for CredentialError {}

#[derive(Clone, PartialEq, Eq, Hash)]
struct SessionKey {
    scope: String,
    credential_ref: String,
    target_key: String,
}

struct Memory {
    session: HashMap<SessionKey, Value>,
}

/// 接続間で共有する保存。`Clone` は同じ memory と同じ root を指す。
pub struct CredentialManager {
    root: Option<PathBuf>,
    memory: Arc<Mutex<Memory>>,
}

impl Clone for CredentialManager {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            memory: Arc::clone(&self.memory),
        }
    }
}

impl std::fmt::Debug for CredentialManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let entries = self.memory.lock().map(|m| m.session.len()).unwrap_or(0);
        f.debug_struct("CredentialManager")
            .field("root_set", &self.root.is_some())
            .field("session_entries", &entries)
            .finish()
    }
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

impl CredentialManager {
    pub fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            memory: Arc::new(Mutex::new(Memory {
                session: HashMap::new(),
            })),
        }
    }

    pub fn put(
        &self,
        scope: &ScopeId,
        credential_ref: &str,
        target_key: &str,
        credentials: &Value,
    ) -> Result<(), CredentialError> {
        match scope {
            ScopeId::Session(id) => {
                let mut mem = self
                    .memory
                    .lock()
                    .map_err(|_| CredentialError::StoreFailed)?;
                mem.session.insert(
                    SessionKey {
                        scope: id.clone(),
                        credential_ref: credential_ref.to_owned(),
                        target_key: target_key.to_owned(),
                    },
                    credentials.clone(),
                );
                Ok(())
            }
            ScopeId::Project(name) => {
                let root = self.root.as_deref().ok_or(CredentialError::StoreFailed)?;
                let _guard = self
                    .memory
                    .lock()
                    .map_err(|_| CredentialError::StoreFailed)?;
                store_project(root, name, credential_ref, target_key, credentials)
            }
        }
    }

    pub fn get(
        &self,
        scope: &ScopeId,
        credential_ref: &str,
        target_key: &str,
    ) -> Result<Value, CredentialError> {
        match scope {
            ScopeId::Session(id) => {
                let mem = self
                    .memory
                    .lock()
                    .map_err(|_| CredentialError::StoreFailed)?;
                mem.session
                    .get(&SessionKey {
                        scope: id.clone(),
                        credential_ref: credential_ref.to_owned(),
                        target_key: target_key.to_owned(),
                    })
                    .cloned()
                    .ok_or(CredentialError::NotRegistered)
            }
            ScopeId::Project(name) => {
                let root = self.root.as_deref().ok_or(CredentialError::StoreFailed)?;
                let _guard = self
                    .memory
                    .lock()
                    .map_err(|_| CredentialError::StoreFailed)?;
                load_project(root, name, credential_ref, target_key)
            }
        }
    }
}

fn hex_sha256(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 入力文字列は path に使わない。`credentialRef` と `targetKey` は sha256 の hex だけにする。
fn record_path(root: &Path, project: &str, credential_ref: &str, target_key: &str) -> PathBuf {
    credential_scope_dir(root, project)
        .join(hex_sha256(credential_ref))
        .join(format!("{}.json", hex_sha256(target_key)))
}

fn store_project(
    root: &Path,
    project: &str,
    credential_ref: &str,
    target_key: &str,
    credentials: &Value,
) -> Result<(), CredentialError> {
    let mut bytes = serde_json::to_vec(credentials).map_err(|_| CredentialError::StoreFailed)?;
    bytes.push(b'\n');
    let path = record_path(root, project, credential_ref, target_key);
    let parent = path.parent().ok_or(CredentialError::StoreFailed)?;
    fs::create_dir_all(parent).map_err(|_| CredentialError::StoreFailed)?;
    tighten_below_root(root, parent)?;
    if !stays_inside(root, parent)? {
        return Err(CredentialError::StoreFailed);
    }
    let tmp = parent.join(format!(
        ".tmp-{}-{}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let wrote = (|| -> Result<(), CredentialError> {
        write_temp(&tmp, &bytes)?;
        fs::rename(&tmp, &path).map_err(|_| CredentialError::StoreFailed)?;
        let _ = File::open(parent).and_then(|d| d.sync_all());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&path)
                .map_err(|_| CredentialError::StoreFailed)?
                .permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&path, perms).map_err(|_| CredentialError::StoreFailed)?;
        }
        Ok(())
    })();
    if wrote.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(CredentialError::StoreFailed);
    }
    Ok(())
}

fn write_temp(tmp: &Path, bytes: &[u8]) -> Result<(), CredentialError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(tmp)
            .map_err(|_| CredentialError::StoreFailed)?;
        f.write_all(bytes)
            .map_err(|_| CredentialError::StoreFailed)?;
        f.sync_all().map_err(|_| CredentialError::StoreFailed)?;
        let mut perms = f
            .metadata()
            .map_err(|_| CredentialError::StoreFailed)?
            .permissions();
        perms.set_mode(0o600);
        f.set_permissions(perms)
            .map_err(|_| CredentialError::StoreFailed)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(tmp)
            .map_err(|_| CredentialError::StoreFailed)?;
        f.write_all(bytes)
            .map_err(|_| CredentialError::StoreFailed)?;
        f.sync_all().map_err(|_| CredentialError::StoreFailed)?;
        Ok(())
    }
}

fn load_project(
    root: &Path,
    project: &str,
    credential_ref: &str,
    target_key: &str,
) -> Result<Value, CredentialError> {
    let path = record_path(root, project, credential_ref, target_key);
    match fs::metadata(&path) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Err(CredentialError::StoreFailed),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(CredentialError::NotRegistered);
        }
        Err(_) => return Err(CredentialError::StoreFailed),
    }
    if !stays_inside(root, &path)? {
        return Err(CredentialError::StoreFailed);
    }
    let bytes = fs::read(&path).map_err(|_| CredentialError::StoreFailed)?;
    serde_json::from_slice(&bytes).map_err(|_| CredentialError::StoreFailed)
}

fn stays_inside(root: &Path, path: &Path) -> Result<bool, CredentialError> {
    let root_c = fs::canonicalize(root).map_err(|_| CredentialError::StoreFailed)?;
    let path_c = fs::canonicalize(path).map_err(|_| CredentialError::StoreFailed)?;
    Ok(path_c.starts_with(&root_c))
}

/// `root` 自身の権限は変えない（呼出し側が 0500 などで失敗を再現できるようにする）。
/// その下に作った directory だけ 0700 にする。
fn tighten_below_root(root: &Path, dir: &Path) -> Result<(), CredentialError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut cur = dir.to_path_buf();
        loop {
            if cur == root {
                break;
            }
            let mut perms = fs::metadata(&cur)
                .map_err(|_| CredentialError::StoreFailed)?
                .permissions();
            perms.set_mode(0o700);
            fs::set_permissions(&cur, perms).map_err(|_| CredentialError::StoreFailed)?;
            if cur.parent() == Some(root) || cur.parent().is_none() {
                break;
            }
            cur = cur.parent().unwrap().to_path_buf();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (root, dir);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn mgr(dir: &Path) -> CredentialManager {
        CredentialManager::new(Some(dir.to_path_buf()))
    }

    fn files_under(root: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            let Ok(rd) = fs::read_dir(dir) else {
                return;
            };
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    walk(&p, out);
                } else {
                    out.push(p);
                }
            }
        }
        walk(root, &mut out);
        out.sort();
        out
    }

    #[test]
    fn session_roundtrip_overwrite_and_isolation() {
        let dir = std::env::temp_dir().join(format!("sb-cred-sess-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let m = mgr(&dir);
        let s1 = ScopeId::Session("s1".into());
        let s2 = ScopeId::Session("s2".into());
        let secret = json!({"token": "synthetic-secret-96"});
        assert_eq!(
            m.get(&s1, "probe", "t1").unwrap_err().code(),
            "not_registered"
        );
        m.put(&s1, "probe", "t1", &secret).unwrap();
        assert_eq!(m.get(&s1, "probe", "t1").unwrap(), secret);
        assert_eq!(
            m.get(&s2, "probe", "t1").unwrap_err().code(),
            "not_registered"
        );
        assert_eq!(
            m.get(&s1, "probe", "t2").unwrap_err().code(),
            "not_registered"
        );
        assert_eq!(
            m.get(&s1, "other", "t1").unwrap_err().code(),
            "not_registered"
        );
        let next = json!({"token": "synthetic-secret-96-b"});
        m.put(&s1, "probe", "t1", &next).unwrap();
        assert_eq!(m.get(&s1, "probe", "t1").unwrap(), next);
        let shared = m.clone();
        assert_eq!(shared.get(&s1, "probe", "t1").unwrap(), next);
        assert!(files_under(&dir).is_empty(), "session が disk へ書いた");
        let dbg = format!("{m:?}");
        assert!(!dbg.contains("synthetic-secret"));
        let err = m.get(&s2, "probe", "t1").unwrap_err();
        assert!(!err.to_string().contains("synthetic"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn project_persists_modes_and_does_not_escape() {
        let dir = std::env::temp_dir().join(format!("sb-cred-proj-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let m = mgr(&dir);
        let project = ScopeId::Project("proj-a".into());
        let other = ScopeId::Project("proj-b".into());
        let session = ScopeId::Session("proj-a".into());
        let secret = json!({"secret": "synthetic-secret-96"});
        m.put(&project, "probe", "t1", &secret).unwrap();
        assert_eq!(m.get(&project, "probe", "t1").unwrap(), secret);
        assert_eq!(
            m.get(&other, "probe", "t1").unwrap_err().code(),
            "not_registered"
        );
        assert_eq!(
            m.get(&project, "probe", "t2").unwrap_err().code(),
            "not_registered"
        );
        assert_eq!(
            m.get(&session, "probe", "t1").unwrap_err().code(),
            "not_registered"
        );
        let reopened = CredentialManager::new(Some(dir.clone()));
        assert_eq!(reopened.get(&project, "probe", "t1").unwrap(), secret);

        let sneaky_ref = "../../etc/passwd";
        let sneaky_key = "..\\..//scope";
        m.put(&project, sneaky_ref, sneaky_key, &json!({"v": "x"}))
            .unwrap();
        assert_eq!(
            m.get(&project, sneaky_ref, sneaky_key).unwrap(),
            json!({"v": "x"})
        );
        let root_c = fs::canonicalize(&dir).unwrap();
        let files = files_under(&dir);
        assert!(!files.is_empty());
        for p in &files {
            let name = p.file_name().unwrap().to_string_lossy();
            assert!(!name.starts_with(".tmp-"), "一時 file が残った");
            assert!(
                fs::canonicalize(p).unwrap().starts_with(&root_c),
                "保存根の外へ出た"
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(p).unwrap().permissions().mode() & 0o777;
                assert_eq!(mode, 0o600);
                let parent = p.parent().unwrap();
                let dmode = fs::metadata(parent).unwrap().permissions().mode() & 0o777;
                assert_eq!(dmode, 0o700);
            }
        }
        let replaced = json!({"secret": "synthetic-secret-96-c"});
        m.put(&project, "probe", "t1", &replaced).unwrap();
        assert_eq!(m.get(&project, "probe", "t1").unwrap(), replaced);
        let err = CredentialError::StoreFailed;
        assert_eq!(err.code(), "store_failed");
        assert!(!format!("{err}").contains(&dir.display().to_string()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn project_without_root_is_store_failed_and_unwritable_root_leaves_no_file() {
        let m = CredentialManager::new(None);
        let project = ScopeId::Project("proj-a".into());
        let err = m
            .put(&project, "probe", "t1", &json!({"v": 1}))
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(
            m.get(&project, "probe", "t1").unwrap_err().code(),
            "store_failed"
        );

        let dir = std::env::temp_dir().join(format!("sb-cred-ro-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
            let m = mgr(&dir);
            let err = m
                .put(&project, "probe", "t1", &json!({"v": "synthetic"}))
                .unwrap_err();
            assert_eq!(err.code(), "store_failed");
            assert!(!err.to_string().contains("synthetic"));
            assert!(!err.to_string().contains(&dir.display().to_string()));
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
            assert!(files_under(&dir).is_empty(), "失敗の後に file が残った");
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
