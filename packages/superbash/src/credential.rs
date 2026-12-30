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

/// 登録の `target` と実行引数の対象識別子を、同じ規則で `targetKey` にする（#89 P-2、U-1）。
/// http・https の URL として読める値は `<scheme>://<host>[:<port>]<path>` にする。
/// scheme と host は小文字、既定の port は付けない、path の末尾の `/` は全て除く（Gitea の登録仕様 6.1 と同じ項目）。
/// userinfo・query・fragment のある値と、URL として読めない値（owner、package の名前、`default`）は変えない。
/// 変えない値は、文字列として同じ時だけ同じ対象になる。
pub fn normalize_target_key(raw: &str) -> String {
    let Ok(u) = url::Url::parse(raw) else {
        return raw.to_owned();
    };
    if !matches!(u.scheme(), "http" | "https") {
        return raw.to_owned();
    }
    if !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return raw.to_owned();
    }
    let Some(host) = u.host_str() else {
        return raw.to_owned();
    };
    let mut out = format!("{}://{}", u.scheme(), host);
    if let Some(port) = u.port() {
        out.push_str(&format!(":{port}"));
    }
    out.push_str(u.path().trim_end_matches('/'));
    out
}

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
    // root 自身は設定された正規の path として扱う（無ければ作る。権限は変えない）。
    fs::create_dir_all(root).map_err(|_| CredentialError::StoreFailed)?;
    if !walk_below_root(root, parent, true)? {
        return Err(CredentialError::StoreFailed);
    }
    // 既に在る record が symlink・file でない物なら、書く前に拒否する。
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_file() => {}
        Ok(_) => return Err(CredentialError::StoreFailed),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(CredentialError::StoreFailed),
    }
    let tmp = parent.join(format!(
        ".tmp-{}-{}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let wrote = (|| -> Result<(), CredentialError> {
        write_temp(&tmp, &bytes)?;
        fs::rename(&tmp, &path).map_err(|_| CredentialError::StoreFailed)?;
        // 一時 file を 0600 で作って rename するので、path を辿る chmod はしない。
        let _ = File::open(parent).and_then(|d| d.sync_all());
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
    let parent = path.parent().ok_or(CredentialError::StoreFailed)?;
    if !walk_below_root(root, parent, false)? {
        return Err(CredentialError::NotRegistered);
    }
    // link を辿らずに確かめる。symlink の record は読まない。
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_file() => {}
        Ok(_) => return Err(CredentialError::StoreFailed),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(CredentialError::NotRegistered);
        }
        Err(_) => return Err(CredentialError::StoreFailed),
    }
    let bytes = fs::read(&path).map_err(|_| CredentialError::StoreFailed)?;
    serde_json::from_slice(&bytes).map_err(|_| CredentialError::StoreFailed)
}

/// `root` 自身は設定された正規の path として信頼し、権限も変えない
/// （呼出し側が 0500 などで失敗を再現できるようにする）。
/// `root` の下は 1 段ずつ、link を辿らずに確かめる。symlink と directory でない物は `store_failed`。
/// 作成と chmod（0700）は、その段を確かめた後にだけ行う。
/// `create` が false で、無い段が在れば `Ok(false)` を返す。
fn walk_below_root(root: &Path, dir: &Path, create: bool) -> Result<bool, CredentialError> {
    let rel = dir
        .strip_prefix(root)
        .map_err(|_| CredentialError::StoreFailed)?;
    let mut cur = root.to_path_buf();
    for comp in rel.components() {
        let std::path::Component::Normal(name) = comp else {
            return Err(CredentialError::StoreFailed);
        };
        cur.push(name);
        let meta = match fs::symlink_metadata(&cur) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(false);
                }
                make_private_dir(&cur)?;
                fs::symlink_metadata(&cur).map_err(|_| CredentialError::StoreFailed)?
            }
            Err(_) => return Err(CredentialError::StoreFailed),
        };
        if !meta.file_type().is_dir() {
            return Err(CredentialError::StoreFailed);
        }
        if create {
            set_private_mode(&cur, &meta)?;
        }
    }
    Ok(true)
}

fn make_private_dir(dir: &Path) -> Result<(), CredentialError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .mode(0o700)
            .create(dir)
            .map_err(|_| CredentialError::StoreFailed)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir(dir).map_err(|_| CredentialError::StoreFailed)
    }
}

/// `meta` は link を辿らずに取った、directory と確かめた後の物。
fn set_private_mode(dir: &Path, meta: &fs::Metadata) -> Result<(), CredentialError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o777 != 0o700 {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
                .map_err(|_| CredentialError::StoreFailed)?;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (dir, meta);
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

    /// 外部の dir の mode と中身（名前と内容）。
    #[cfg(unix)]
    fn dir_state(dir: &Path) -> (u32, Vec<(String, Vec<u8>)>) {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(dir).unwrap().permissions().mode() & 0o7777;
        let mut entries: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| {
                let body = fs::read(e.path()).unwrap_or_default();
                (e.file_name().to_string_lossy().into_owned(), body)
            })
            .collect();
        entries.sort();
        (mode, entries)
    }

    #[cfg(unix)]
    #[test]
    fn project_symlink_below_root_is_refused_and_outside_dir_is_untouched() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let base = std::env::temp_dir().join(format!("sb-cred-link-out-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let root = base.join("root");
        let outside = base.join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("keep.txt"), b"keep").unwrap();
        // 外部に、読めてしまうと値が返る形の record を置く
        fs::write(
            outside.join(format!("{}.json", hex_sha256("t1"))),
            b"{\"secret\":\"synthetic-outside\"}\n",
        )
        .unwrap();
        fs::set_permissions(&outside, fs::Permissions::from_mode(0o755)).unwrap();
        let before = dir_state(&outside);
        let m = mgr(&root);
        let project = ScopeId::Project("proj-a".into());
        let scope_dir = credential_scope_dir(&root, "proj-a");

        // 1. scope の dir が外部への symlink
        symlink(&outside, &scope_dir).unwrap();
        let err = m
            .put(
                &project,
                "probe",
                "t1",
                &json!({"secret": "synthetic-secret-96"}),
            )
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(
            m.get(&project, "probe", "t1").unwrap_err().code(),
            "store_failed"
        );
        assert_eq!(dir_state(&outside), before, "外部の dir が変わった (scope)");
        fs::remove_file(&scope_dir).unwrap();

        // 2. scope の dir は本物で、credentialRef の dir が外部への symlink
        fs::create_dir(&scope_dir).unwrap();
        let ref_dir = scope_dir.join(hex_sha256("probe"));
        symlink(&outside, &ref_dir).unwrap();
        let err = m
            .put(
                &project,
                "probe",
                "t1",
                &json!({"secret": "synthetic-secret-96"}),
            )
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(
            m.get(&project, "probe", "t1").unwrap_err().code(),
            "store_failed"
        );
        assert_eq!(dir_state(&outside), before, "外部の dir が変わった (ref)");
        fs::remove_file(&ref_dir).unwrap();

        // link を除けば通常どおり保存できる
        let secret = json!({"secret": "synthetic-secret-96"});
        m.put(&project, "probe", "t1", &secret).unwrap();
        assert_eq!(m.get(&project, "probe", "t1").unwrap(), secret);
        assert_eq!(dir_state(&outside), before);
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn project_symlink_to_another_scope_or_target_is_refused() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("sb-cred-link-in-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let m = mgr(&root);
        let a = ScopeId::Project("proj-a".into());
        let b = ScopeId::Project("proj-b".into());
        let secret = json!({"secret": "synthetic-secret-96-a"});
        m.put(&a, "probe", "t1", &secret).unwrap();
        let a_record = record_path(&root, "proj-a", "probe", "t1");
        let a_bytes = fs::read(&a_record).unwrap();

        // 1. 別 project の scope の dir への symlink
        let b_scope = credential_scope_dir(&root, "proj-b");
        symlink(credential_scope_dir(&root, "proj-a"), &b_scope).unwrap();
        assert_eq!(m.get(&b, "probe", "t1").unwrap_err().code(), "store_failed");
        assert_eq!(
            m.put(&b, "probe", "t1", &json!({"secret": "synthetic-b"}))
                .unwrap_err()
                .code(),
            "store_failed"
        );
        assert_eq!(
            fs::read(&a_record).unwrap(),
            a_bytes,
            "別 scope の record が変わった"
        );
        fs::remove_file(&b_scope).unwrap();

        // 2. 別 project の record への symlink
        m.put(&b, "probe", "t2", &json!({"secret": "synthetic-b2"}))
            .unwrap();
        let b_record = record_path(&root, "proj-b", "probe", "t1");
        symlink(&a_record, &b_record).unwrap();
        assert_eq!(m.get(&b, "probe", "t1").unwrap_err().code(), "store_failed");
        assert_eq!(
            m.put(&b, "probe", "t1", &json!({"secret": "synthetic-b"}))
                .unwrap_err()
                .code(),
            "store_failed"
        );
        assert_eq!(
            fs::read(&a_record).unwrap(),
            a_bytes,
            "別 scope の record が変わった"
        );

        // 3. 同じ project の別 target の record への symlink
        let a_other = record_path(&root, "proj-a", "probe", "t9");
        symlink(&a_record, &a_other).unwrap();
        assert_eq!(m.get(&a, "probe", "t9").unwrap_err().code(), "store_failed");

        // 元の record は読める
        assert_eq!(m.get(&a, "probe", "t1").unwrap(), secret);
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod target_key_tests {
    use super::normalize_target_key as n;

    #[test]
    fn http_url_is_normalized_and_the_result_is_stable() {
        let cases = [
            ("https://Git.Example.com/", "https://git.example.com"),
            ("https://git.example.com:443", "https://git.example.com"),
            ("http://git.example.com:80//", "http://git.example.com"),
            ("http://127.0.0.1:3000/", "http://127.0.0.1:3000"),
            (
                "https://git.example.com:8443/Sub-A/",
                "https://git.example.com:8443/Sub-A",
            ),
            (
                "HTTPS://git.example.com/a/b///",
                "https://git.example.com/a/b",
            ),
        ];
        for (raw, want) in cases {
            assert_eq!(n(raw), want, "{raw}");
            assert_eq!(n(want), want, "2 回目で変わる: {want}");
        }
    }

    #[test]
    fn different_targets_stay_different() {
        let base = n("https://git.example.com/sub-a");
        for other in [
            "http://git.example.com/sub-a",
            "https://git.example.com:8443/sub-a",
            "https://git.example.com/sub-b",
            "https://git.example.com",
            "https://git.example.com/Sub-A",
            "https://other.example.com/sub-a",
        ] {
            assert_ne!(n(other), base, "{other}");
        }
    }

    #[test]
    fn values_that_are_not_plain_http_urls_are_unchanged() {
        for raw in [
            "default",
            "acme",
            "@acme/tool",
            "acme/tool",
            "localhost:3000",
            "ssh://git@git.example.com/x",
            "https://user:pw@git.example.com/",
            "https://git.example.com/?q=1",
            "https://git.example.com/#f",
            "",
        ] {
            assert_eq!(n(raw), raw, "{raw}");
        }
    }
}
