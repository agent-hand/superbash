//! 共通 CredentialManager の保存（Issue #96、ADR 0001）。
//! 保存の軸は、接続元キー（project）と解決済みの最上位 command 名の 2 つだけ。
//! 対象（targetKey）と MCP セッション ID は保存の軸に使わない。memory だけの保存は持たない。
//! provider 固有の処理・登録の状態遷移・event・UI はここには置かない。

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::mcp::exec::credential_scope_dir;

/// 接続元キー。`Project` の文字列は project 名（`project:` 接頭辞は含めない）。
/// scope dir は `credential_scope_dir`（`sha256("project:<name>")` の先頭 32 文字）をそのまま使う。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ScopeId {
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

/// 接続間で共有する保存。`Clone` は同じ lock と同じ root を指す。
pub struct CredentialManager {
    root: Option<PathBuf>,
    /// 同じ process の中の保存と読込を直列にする。
    lock: Arc<Mutex<()>>,
    /// 試験だけの観測: `put` が呼ばれた回数（成否を問わない）。通常の build には無い。
    #[cfg(test)]
    put_calls: Arc<std::sync::atomic::AtomicUsize>,
}

impl Clone for CredentialManager {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            lock: Arc::clone(&self.lock),
            #[cfg(test)]
            put_calls: Arc::clone(&self.put_calls),
        }
    }
}

impl std::fmt::Debug for CredentialManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CredentialManager")
            .field("root_set", &self.root.is_some())
            .finish()
    }
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

impl CredentialManager {
    pub fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            lock: Arc::new(Mutex::new(())),
            #[cfg(test)]
            put_calls: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        }
    }

    /// 試験だけの観測口: この manager（と、その `Clone`）で `put` が呼ばれた回数。
    #[cfg(test)]
    pub(crate) fn put_calls(&self) -> usize {
        self.put_calls.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// `command_name` は解決済みの最上位 command の名前。
    pub fn put(
        &self,
        scope: &ScopeId,
        command_name: &str,
        credentials: &Value,
    ) -> Result<(), CredentialError> {
        #[cfg(test)]
        self.put_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let ScopeId::Project(name) = scope;
        // 相対 path の根には保存も読込もしない（server の作業 dir の下へ書かない）。
        let root = self
            .root
            .as_deref()
            .filter(|r| r.is_absolute())
            .ok_or(CredentialError::StoreFailed)?;
        let _guard = self.lock.lock().map_err(|_| CredentialError::StoreFailed)?;
        store_project(root, name, command_name, credentials)
    }

    /// 登録の途中で、登録専用の値だけを保存する（Issue #230）。record が在れば最上位の `registration` だけを替え、
    /// 他の欄は変えない。無ければ `registration` だけの record を作る（`is_registered` は false）。
    pub fn put_registration(
        &self,
        scope: &ScopeId,
        command_name: &str,
        registration: &Value,
    ) -> Result<(), CredentialError> {
        let ScopeId::Project(name) = scope;
        let root = self
            .root
            .as_deref()
            .filter(|r| r.is_absolute())
            .ok_or(CredentialError::StoreFailed)?;
        let _guard = self.lock.lock().map_err(|_| CredentialError::StoreFailed)?;
        let mut record = match load_project(root, name, command_name) {
            Ok(Value::Object(m)) => m,
            Ok(_) => return Err(CredentialError::StoreFailed),
            Err(CredentialError::NotRegistered) => serde_json::Map::new(),
            Err(e) => return Err(e),
        };
        record.insert(REGISTRATION_FIELD.into(), registration.clone());
        store_project(root, name, command_name, &Value::Object(record))
    }

    /// `command_name` は解決済みの最上位 command の名前。
    pub fn get(&self, scope: &ScopeId, command_name: &str) -> Result<Value, CredentialError> {
        let ScopeId::Project(name) = scope;
        // 相対 path の根には保存も読込もしない（server の作業 dir の下へ書かない）。
        let root = self
            .root
            .as_deref()
            .filter(|r| r.is_absolute())
            .ok_or(CredentialError::StoreFailed)?;
        let _guard = self.lock.lock().map_err(|_| CredentialError::StoreFailed)?;
        load_project(root, name, command_name)
    }
}

/// record の最上位の、登録の時だけ使う予約欄の名前（Issue #194、仕様 6.4）。
/// 共通側はこの欄の中身を解釈しない。
pub const REGISTRATION_FIELD: &str = "registration";

/// 通常の実行で葉へ渡す形。最上位が object の時だけ、最上位の `registration` を除く。
/// 他の欄は値も並び順も変えない。object でない値・入れ子の同名の欄はそのまま。
pub fn without_registration(mut record: Value) -> Value {
    if let Value::Object(map) = &mut record {
        // `preserve_order` の Map。並び順を保つ除き方を使う（`remove` は末尾と入れ替える）。
        map.shift_remove(REGISTRATION_FIELD);
    }
    record
}

/// 利用できる資格情報を持つ record か。登録専用の `registration` だけの record（途中保存）は未登録として扱う（Issue #230）。
pub fn is_registered(record: &Value) -> bool {
    match record {
        Value::Object(m) => m.len() != 1 || !m.contains_key(REGISTRATION_FIELD),
        _ => true,
    }
}

/// 登録の開始で葉へ渡す値。最上位の `registration` の複製。無ければ None。
pub fn registration_of(record: &Value) -> Option<Value> {
    record.as_object()?.get(REGISTRATION_FIELD).cloned()
}

fn hex_sha256(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 入力文字列は path に使わない。command 名は sha256 の hex だけにする。
fn record_path(root: &Path, project: &str, command_name: &str) -> PathBuf {
    credential_scope_dir(root, project).join(format!("{}.json", hex_sha256(command_name)))
}

fn store_project(
    root: &Path,
    project: &str,
    command_name: &str,
    credentials: &Value,
) -> Result<(), CredentialError> {
    let mut bytes = serde_json::to_vec(credentials).map_err(|_| CredentialError::StoreFailed)?;
    bytes.push(b'\n');
    let path = record_path(root, project, command_name);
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

fn load_project(root: &Path, project: &str, command_name: &str) -> Result<Value, CredentialError> {
    let path = record_path(root, project, command_name);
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

    #[test]
    fn put_calls_counts_every_call_across_clones() {
        let m = CredentialManager::new(None);
        assert_eq!(m.put_calls(), 0);
        // 失敗する put（root の無い project）も、Clone 越しの呼出しも数える
        let p = ScopeId::Project("p".to_string());
        assert!(m.put(&p, "probe", &json!({"v": "synthetic"})).is_err());
        assert!(m.clone().put(&p, "probe", &json!({"v": 1})).is_err());
        assert_eq!(m.put_calls(), 2);
    }

    #[test]
    fn without_registration_removes_only_the_top_level_field_and_keeps_order() {
        let record = json!({
            "token": "synthetic-token-194",
            "registration": {"app": {"clientSecret": "synthetic-marker-194"}},
            "host": "h",
            "extra": [1, {"registration": 2}],
        });
        let out = without_registration(record);
        assert_eq!(
            out.to_string(),
            r#"{"token":"synthetic-token-194","host":"h","extra":[1,{"registration":2}]}"#
        );
        assert!(!out.to_string().contains("synthetic-marker-194"));
    }

    #[test]
    fn without_registration_leaves_old_records_byte_identical() {
        for record in [
            json!({"token": "t", "host": "h"}),
            json!({}),
            json!({"a": {"registration": 1}}),
            json!([{"registration": 1}]),
            json!("registration"),
            Value::Null,
        ] {
            let before = serde_json::to_vec(&record).unwrap();
            let out = without_registration(record.clone());
            assert_eq!(out, record);
            assert_eq!(serde_json::to_vec(&out).unwrap(), before);
        }
    }

    /// 途中保存（Issue #230）: 登録専用の欄だけを替え、それだけの record は未登録として扱う。
    #[test]
    fn put_registration_touches_only_the_registration_field() {
        let dir = std::env::temp_dir().join(format!("sb-cred-checkpoint-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let m = mgr(&dir);
        let scope = ScopeId::Project("p".into());
        let first = json!({ "discovery": { "id": 1 } });
        m.put_registration(&scope, "github", &first).unwrap();
        let saved = m.get(&scope, "github").unwrap();
        assert_eq!(saved, json!({ "registration": first }));
        assert!(!is_registered(&saved));
        // 他の scope・command には出ない
        for (s, c) in [("q", "github"), ("p", "gitea")] {
            assert_eq!(
                m.get(&ScopeId::Project(s.into()), c),
                Err(CredentialError::NotRegistered)
            );
        }
        let full = json!({ "token": "t", "registration": { "app": 1 }, "x": [1] });
        m.put(&scope, "github", &full).unwrap();
        m.put_registration(&scope, "github", &json!({ "app": 2 }))
            .unwrap();
        let merged = m.get(&scope, "github").unwrap();
        assert_eq!(
            merged,
            json!({ "token": "t", "registration": { "app": 2 }, "x": [1] })
        );
        assert!(is_registered(&merged));
        assert!(is_registered(&json!({ "token": "t" })));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn registration_of_returns_the_top_level_value_only() {
        let inner = json!({"app": {"slug": "s", "n": [1, null]}});
        let record = json!({"token": "t", "registration": inner.clone()});
        assert_eq!(registration_of(&record), Some(inner));
        // 値の型は問わない（解釈しない）。null も在る物として返す。
        assert_eq!(
            registration_of(&json!({"registration": null})),
            Some(Value::Null)
        );
        assert_eq!(registration_of(&json!({"token": "t"})), None);
        assert_eq!(registration_of(&json!({"a": {"registration": 1}})), None);
        assert_eq!(registration_of(&json!([1])), None);
        assert_eq!(registration_of(&Value::Null), None);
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

    /// 保存が rename の前で失敗した時、既存の record の bytes と権限は変わらず、一時 file も残らない（Issue #194 T3）。
    #[cfg(unix)]
    #[test]
    fn failed_put_keeps_the_existing_record_bytes_and_leaves_no_temp_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("sb-cred-keep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let m = mgr(&dir);
        let project = ScopeId::Project("proj-a".into());
        let old = json!({
            "token": "synthetic-old-194",
            "registration": {"app": {"clientSecret": "synthetic-marker-194"}},
        });
        m.put(&project, "probe", &old).unwrap();
        let record = record_path(&dir, "proj-a", "probe");
        let before = fs::read(&record).unwrap();
        // 一時 file の名前を先に塞ぎ、`write_temp` の `create_new`（rename の前）で失敗させる。
        // 並行する他の試験が番号を進めても外れない幅を取る。
        let parent = record.parent().unwrap().to_path_buf();
        let from = TEMP_SEQ.load(Ordering::Relaxed);
        let blockers: Vec<PathBuf> = (from..from + 512)
            .map(|n| parent.join(format!(".tmp-{}-{n}", std::process::id())))
            .collect();
        for b in &blockers {
            fs::write(b, b"").unwrap();
        }
        let err = m
            .put(&project, "probe", &json!({"token": "synthetic-new-194"}))
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert!(!err.to_string().contains("synthetic"));
        for b in &blockers {
            let _ = fs::remove_file(b);
        }
        assert_eq!(
            fs::read(&record).unwrap(),
            before,
            "既存の record が変わった"
        );
        assert_eq!(m.get(&project, "probe").unwrap(), old);
        let mode = fs::metadata(&record).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(
            files_under(&dir),
            vec![record.clone()],
            "record 以外の file が残った"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn key_is_project_and_command_only() {
        let dir = std::env::temp_dir().join(format!("sb-cred-key-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let m = mgr(&dir);
        let a = ScopeId::Project("proj-a".into());
        let b = ScopeId::Project("proj-b".into());
        let secret = json!({"token": "synthetic-secret-96"});
        assert_eq!(m.get(&a, "probe").unwrap_err().code(), "not_registered");
        m.put(&a, "probe", &secret).unwrap();
        assert_eq!(m.get(&a, "probe").unwrap(), secret);
        assert_eq!(m.get(&b, "probe").unwrap_err().code(), "not_registered");
        assert_eq!(m.get(&a, "other").unwrap_err().code(), "not_registered");
        // 同じ project・同じ command の record は 1 つで、後の保存が置き換える
        let next = json!({"token": "synthetic-secret-96-b"});
        m.put(&a, "probe", &next).unwrap();
        assert_eq!(m.get(&a, "probe").unwrap(), next);
        assert_eq!(files_under(&dir).len(), 1, "record が 1 つでない");
        let shared = m.clone();
        assert_eq!(shared.get(&a, "probe").unwrap(), next);
        let dbg = format!("{m:?}");
        assert!(!dbg.contains("synthetic-secret"));
        assert!(!dbg.contains(&dir.display().to_string()));
        let err = m.get(&b, "probe").unwrap_err();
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
        let secret = json!({"secret": "synthetic-secret-96"});
        m.put(&project, "probe", &secret).unwrap();
        assert_eq!(m.get(&project, "probe").unwrap(), secret);
        assert_eq!(m.get(&other, "probe").unwrap_err().code(), "not_registered");
        assert_eq!(
            m.get(&project, "probe2").unwrap_err().code(),
            "not_registered"
        );
        let reopened = CredentialManager::new(Some(dir.clone()));
        assert_eq!(reopened.get(&project, "probe").unwrap(), secret);

        let sneaky = "../../etc/passwd";
        m.put(&project, sneaky, &json!({"v": "x"})).unwrap();
        assert_eq!(m.get(&project, sneaky).unwrap(), json!({"v": "x"}));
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
        m.put(&project, "probe", &replaced).unwrap();
        assert_eq!(m.get(&project, "probe").unwrap(), replaced);
        let err = CredentialError::StoreFailed;
        assert_eq!(err.code(), "store_failed");
        assert!(!format!("{err}").contains(&dir.display().to_string()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn relative_root_is_store_failed_and_nothing_is_written() {
        let rel = PathBuf::from(format!("sb-cred-relative-{}", std::process::id()));
        assert!(!rel.is_absolute());
        let _ = fs::remove_dir_all(&rel);
        let m = CredentialManager::new(Some(rel.clone()));
        let project = ScopeId::Project("proj-a".into());
        let err = m
            .put(&project, "probe", &json!({"v": "synthetic"}))
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert!(!err.to_string().contains("synthetic"));
        assert_eq!(m.get(&project, "probe").unwrap_err().code(), "store_failed");
        assert!(
            fs::symlink_metadata(&rel).is_err(),
            "相対 path の根が作られた"
        );
    }

    #[test]
    fn project_without_root_is_store_failed_and_unwritable_root_leaves_no_file() {
        let m = CredentialManager::new(None);
        let project = ScopeId::Project("proj-a".into());
        let err = m.put(&project, "probe", &json!({"v": 1})).unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(m.get(&project, "probe").unwrap_err().code(), "store_failed");

        let dir = std::env::temp_dir().join(format!("sb-cred-ro-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
            let m = mgr(&dir);
            let err = m
                .put(&project, "probe", &json!({"v": "synthetic"}))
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
        let outside_record = outside.join(format!("{}.json", hex_sha256("probe")));
        fs::write(&outside_record, b"{\"secret\":\"synthetic-outside\"}\n").unwrap();
        fs::set_permissions(&outside, fs::Permissions::from_mode(0o755)).unwrap();
        let before = dir_state(&outside);
        let m = mgr(&root);
        let project = ScopeId::Project("proj-a".into());
        let scope_dir = credential_scope_dir(&root, "proj-a");

        // 1. scope の dir が外部への symlink
        symlink(&outside, &scope_dir).unwrap();
        let err = m
            .put(&project, "probe", &json!({"secret": "synthetic-secret-96"}))
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(m.get(&project, "probe").unwrap_err().code(), "store_failed");
        assert_eq!(dir_state(&outside), before, "外部の dir が変わった (scope)");
        fs::remove_file(&scope_dir).unwrap();

        // 2. scope の dir は本物で、record が外部の file への symlink
        fs::create_dir(&scope_dir).unwrap();
        let record = record_path(&root, "proj-a", "probe");
        symlink(&outside_record, &record).unwrap();
        let err = m
            .put(&project, "probe", &json!({"secret": "synthetic-secret-96"}))
            .unwrap_err();
        assert_eq!(err.code(), "store_failed");
        assert_eq!(m.get(&project, "probe").unwrap_err().code(), "store_failed");
        assert_eq!(
            dir_state(&outside),
            before,
            "外部の dir が変わった (record)"
        );
        fs::remove_file(&record).unwrap();

        // link を除けば通常どおり保存できる
        let secret = json!({"secret": "synthetic-secret-96"});
        m.put(&project, "probe", &secret).unwrap();
        assert_eq!(m.get(&project, "probe").unwrap(), secret);
        assert_eq!(dir_state(&outside), before);
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn project_symlink_to_another_scope_or_command_is_refused() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("sb-cred-link-in-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let m = mgr(&root);
        let a = ScopeId::Project("proj-a".into());
        let b = ScopeId::Project("proj-b".into());
        let secret = json!({"secret": "synthetic-secret-96-a"});
        m.put(&a, "probe", &secret).unwrap();
        let a_record = record_path(&root, "proj-a", "probe");
        let a_bytes = fs::read(&a_record).unwrap();

        // 1. 別 project の scope の dir への symlink
        let b_scope = credential_scope_dir(&root, "proj-b");
        symlink(credential_scope_dir(&root, "proj-a"), &b_scope).unwrap();
        assert_eq!(m.get(&b, "probe").unwrap_err().code(), "store_failed");
        assert_eq!(
            m.put(&b, "probe", &json!({"secret": "synthetic-b"}))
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
        m.put(&b, "other", &json!({"secret": "synthetic-b2"}))
            .unwrap();
        let b_record = record_path(&root, "proj-b", "probe");
        symlink(&a_record, &b_record).unwrap();
        assert_eq!(m.get(&b, "probe").unwrap_err().code(), "store_failed");
        assert_eq!(
            m.put(&b, "probe", &json!({"secret": "synthetic-b"}))
                .unwrap_err()
                .code(),
            "store_failed"
        );
        assert_eq!(
            fs::read(&a_record).unwrap(),
            a_bytes,
            "別 scope の record が変わった"
        );

        // 3. 同じ project の別 command の record への symlink
        let a_other = record_path(&root, "proj-a", "probe9");
        symlink(&a_record, &a_other).unwrap();
        assert_eq!(m.get(&a, "probe9").unwrap_err().code(), "store_failed");

        // 元の record は読める
        assert_eq!(m.get(&a, "probe").unwrap(), secret);
        let _ = fs::remove_dir_all(&root);
    }
}
