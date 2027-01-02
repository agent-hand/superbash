//! 登録処理の外部認可イベント（callback・poll）の相関（Issue #50）。
//!
//! 受け持つのは、callback の state の発行・照合・消費、callback / poll の event と登録の結び付け、
//! 待ちの期限、取消との競合、再開時点の排他だけ。登録の state machine（#47）・UI（#48）・保管（#96）は持たない。
//! 根拠: `docs/specs/oauth-authorization-flow.md` 6.10.4（P-HK-14〜P-HK-19）、
//! `docs/specs/credential-interface.md` 5.2・5.4・5.5。
//!
//! 使い方（#47 の側から）:
//! 1. step を起こす前に `prepare_state` で新しい state を得て、`start` に入れて渡す（P-HK-17）。
//! 2. step が待ちを返したら `open`（最初）か `finish_resume`（再開の後）に `Wait` を渡す。
//!    callback を待つ時だけ、その起動で渡した state が有効になる。他の時、呼ぶ側は state を捨てる。
//! 3. `register_status` の先頭で `take_due` を呼ぶ。`Resume` は 1 つの呼出しだけが得る。
//! 4. `finish_resume` が `Err(Cancelled)` を返したら、呼ぶ側は保管（put）をしない。
//! 5. callback 待ちの間だけ `attach_form` で中継の form を結び、`take_form` で 1 回だけ取り出す。
//!
//! 時刻は全て引数で受ける（この module は `Instant::now()` を呼ばない）。
//! state・callback の値・中継 form の id と fields は、`Debug` と誤りの文に出さない。

use std::collections::HashMap;
use std::fmt;
use std::io::Read;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// 待ちの期限の既定（最初の `open` の時刻から）。
pub const DEFAULT_DEADLINE: Duration = Duration::from_secs(600);
/// provider の poll の間隔の下限と上限（ミリ秒）。
pub const POLL_MIN_MS: u64 = 1000;
pub const POLL_MAX_MS: u64 = 30000;
/// callback の route（`GET`。P-HK-14）。
pub const CALLBACK_PATH: &str = "/credential/callback";
/// callback を受けた時の固定の HTML（値を埋め込まない）。
pub const CALLBACK_HTML_OK: &str = "<!doctype html><html><head><meta charset=\"utf-8\"><title>superbash</title></head><body><p>Authorization received. You can close this window.</p></body></html>";
/// callback を受けなかった時（state が無い・知らない・期限切れ・消費済み）の固定の HTML（400 と共に返す。P-HK-15）。
pub const CALLBACK_HTML_REJECTED: &str = "<!doctype html><html><head><meta charset=\"utf-8\"><title>superbash</title></head><body><p>This authorization link is not valid.</p></body></html>";
/// callback の query の長さの上限（bytes）。超えれば受けない。
pub const MAX_CALLBACK_QUERY: usize = 8192;
/// 中継 page の path の前置（`GET`。後ろに 1 回用 id が続く）
pub const FORM_PATH_PREFIX: &str = "/credential/form/";
/// `post.fields` の名前と値の bytes の合計の上限
pub const MAX_POST_FIELDS_BYTES: usize = 16384;

const STATE_BYTES: usize = 32;

/// 中継する form。`action` は送り先、`fields` は名前と値。値は `Debug` に出さない。
#[derive(Clone, PartialEq, Eq)]
pub struct PostForm {
    pub action: String,
    pub fields: Vec<(String, String)>,
}

impl fmt::Debug for PostForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PostForm({} fields)", self.fields.len())
    }
}

/// 中継 page への要求の種類（ADR 0008）。自動で送ってよい form の扱いだけが、これで変わる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormRequest {
    /// browser の最上位の画面遷移と確かめられた。
    Navigation,
    /// 確かめられない（header が無い）。
    Unknown,
    /// 画面遷移で無い（prefetch・HEAD・iframe・fetch など）。
    NotNavigation,
}

/// step が返した待ち方。
#[derive(Clone, PartialEq, Eq)]
pub enum Wait {
    /// callback を待つ。`state` は、その step の起動に渡した物（`prepare_state` の値）。
    Callback { state: String },
    /// 指定の時間の後に照会する。
    Poll { retry_after_ms: u64 },
}

impl fmt::Debug for Wait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wait::Callback { .. } => f.write_str("Callback"),
            Wait::Poll { retry_after_ms } => write!(f, "Poll({retry_after_ms}ms)"),
        }
    }
}

/// 再開の event。callback の `params` に state は入らない。
#[derive(Clone, PartialEq, Eq)]
pub enum Event {
    Callback { params: Vec<(String, String)> },
    Poll,
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Callback { params } => write!(f, "Callback({} params)", params.len()),
            Event::Poll => f.write_str("Poll"),
        }
    }
}

/// `take_due` の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    /// 未知の ID・別の接続（区別しない）。
    NotFound,
    /// 再開する物が無い（event が未着・照会の時刻の前・再開の step が走行中）。
    Waiting,
    /// 再開する。この値を得た呼出しだけが step を起こし、後で `finish_resume` を呼ぶ。
    Resume(Event),
    Expired,
    Cancelled,
    /// 終端（`Next::Terminal` か、待ちの誤りで閉じた）。状態は #47 の側が持つ。
    Finished,
}

/// 再開の step の後の行き先。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Wait(Wait),
    /// 再開の step が入力を求めた（待ちは無い。後で `open` で次の待ちを始められる）
    Idle,
    Terminal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventError {
    /// callback を待つ応答だが、明示の callback URL が無い。
    NoCallbackUrl,
    /// `retryAfterMs` が範囲の外。
    InvalidRetryAfter,
    /// 未知の ID・別の接続。
    NotFound,
    Cancelled,
    Expired,
    /// 呼ぶ順が合わない（走行中の `open`、走行中でない `finish_resume`）。
    OutOfOrder,
    /// state を作れない・state が空。
    Internal,
}

impl EventError {
    /// 固定の code（値・理由の文は入らない）。
    pub fn code(&self) -> &'static str {
        match self {
            EventError::NotFound => "not_found",
            EventError::Cancelled => "cancelled",
            EventError::Expired => "expired",
            EventError::NoCallbackUrl
            | EventError::InvalidRetryAfter
            | EventError::OutOfOrder
            | EventError::Internal => "registration_failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivered {
    Accepted,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cancel {
    Cancelled,
    NotFound,
    AlreadyTerminal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Finished,
    Expired,
    Cancelled,
}

enum Phase {
    AwaitCallback {
        state: String,
        /// 中継 form。1 回用 id と組。最初の取出しで `None` に戻す。phase が替わると無効。
        /// 3 つ目は、自動で送ってよいか（ADR 0008）。
        form: Option<(String, PostForm, bool)>,
    },
    CallbackReady {
        params: Vec<(String, String)>,
    },
    AwaitPoll {
        at: Instant,
    },
    /// 再開の step が走行中（同時に 1 つだけ。P-HK-16）
    Running,
    /// 待ちを抜けて入力待ちへ戻った（event を待たない。期限は最初の `open` から続く）
    Idle,
    /// 終端。state は持たない。`purge_at` を過ぎたら記録を落とす
    Ended {
        end: End,
        purge_at: Instant,
    },
}

struct Record {
    owner: String,
    deadline: Instant,
    phase: Phase,
}

/// 外部認可イベントの相関の記録（memory だけ。file へ書かない）。
#[derive(Clone)]
pub struct Events {
    inner: Arc<Mutex<HashMap<String, Record>>>,
    callback_url: Option<Arc<str>>,
    /// 直接 HTTP の時の、実際に待ち受けた port（callback URL は登録ごとに、登録の側が決める。Issue #177）
    direct_port: Option<u16>,
    deadline: Duration,
}

impl fmt::Debug for Events {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Events")
    }
}

fn end_error(end: End) -> EventError {
    match end {
        End::Finished => EventError::NotFound,
        End::Expired => EventError::Expired,
        End::Cancelled => EventError::Cancelled,
    }
}

/// 長さの他は、比べる時間が中身に依らない比較。
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn random_state() -> Result<String, EventError> {
    let mut buf = [0u8; STATE_BYTES];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .map_err(|_| EventError::Internal)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

impl Events {
    /// `callback_url` は呼び手が渡す値だけ。この型は待ち受けの host・port から推測しない（P-HK-14）。
    /// `Some` は server 単位の明示の値（`--callback-base-url` から作った物）で、全部の登録が使う。
    /// `None` は callback URL 無し（callback を待つ応答は `NoCallbackUrl`）。
    pub fn new(callback_url: Option<String>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            callback_url: callback_url.map(Arc::from),
            direct_port: None,
            deadline: DEFAULT_DEADLINE,
        }
    }

    /// 直接 HTTP の待ち受け用（Issue #177）。server 単位の callback URL は持たない（`callback_url` は None）。
    /// URL は登録ごとに、登録開始の要求の接続先 Host から登録の側が決めて記録に固定する。
    /// この型は callback 待ちを拒まない（URL の無い登録の callback 待ちは、登録の側が失敗にする）。
    /// `port` は実際に待ち受けた port（Host の port との照合に使う）。
    pub fn direct_http(port: u16) -> Self {
        Self {
            direct_port: Some(port),
            ..Self::new(None)
        }
    }

    /// 直接 HTTP の時の、実際に待ち受けた port。他は None。
    pub fn direct_port(&self) -> Option<u16> {
        self.direct_port
    }

    /// 期限を替える（試験の内部注入。公開設定は無い）。
    pub fn with_deadline(mut self, d: Duration) -> Self {
        self.deadline = d;
        self
    }

    pub fn callback_url(&self) -> Option<&str> {
        self.callback_url.as_deref()
    }

    /// step の起動に渡す新しい state。callback URL が無い時は None（`start` を渡さない）。
    /// この時点では有効でない。`open`・`finish_resume` に `Wait::Callback` で渡した時だけ有効になる。
    pub fn prepare_state(&self) -> Result<Option<String>, EventError> {
        if self.callback_url.is_none() {
            return Ok(None);
        }
        random_state().map(Some)
    }

    /// `begin` の context に渡す state（`StartContext` は state が必須）。callback URL が無くても出す。
    /// `prepare_state` と同じく、この時点では有効でない。callback URL が無い時は、`open` が
    /// `Wait::Callback` を `NoCallbackUrl` で拒むので、有効にならない。
    pub fn issue_state(&self) -> Result<String, EventError> {
        random_state()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Record>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ended(&self, end: End, now: Instant) -> Phase {
        Phase::Ended {
            end,
            purge_at: now + self.deadline,
        }
    }

    /// 期限を過ぎた待ちを expired にする（走行中の step は止めない）。
    fn expire(&self, rec: &mut Record, now: Instant) {
        if !matches!(rec.phase, Phase::Running | Phase::Ended { .. }) && now >= rec.deadline {
            rec.phase = self.ended(End::Expired, now);
        }
    }

    fn phase_of(&self, wait: Wait, now: Instant) -> Result<Phase, EventError> {
        match wait {
            Wait::Callback { state } => {
                if self.callback_url.is_none() && self.direct_port.is_none() {
                    return Err(EventError::NoCallbackUrl);
                }
                if state.is_empty() {
                    return Err(EventError::Internal);
                }
                Ok(Phase::AwaitCallback { state, form: None })
            }
            Wait::Poll { retry_after_ms } => {
                if !(POLL_MIN_MS..=POLL_MAX_MS).contains(&retry_after_ms) {
                    return Err(EventError::InvalidRetryAfter);
                }
                Ok(Phase::AwaitPoll {
                    at: now + Duration::from_millis(retry_after_ms),
                })
            }
        }
    }

    /// 待ちを始める（step が待ちを返した時）。期限は、その登録の最初の `open` の時刻から数える。
    /// 既に待っている登録なら待ち方を置き換える（前の state は無効になる）。
    /// 待ち方が誤りの時は、記録を作らない（在る記録は終端にする）。
    pub fn open(
        &self,
        registration_id: &str,
        owner: &str,
        wait: Wait,
        now: Instant,
    ) -> Result<(), EventError> {
        let mut recs = self.lock();
        // 掃除: 期限を過ぎた待ちを閉じ、保持の時間を過ぎた終端の記録を落とす
        recs.retain(|_, r| {
            self.expire(r, now);
            !matches!(r.phase, Phase::Ended { purge_at, .. } if purge_at <= now)
        });
        let Some(rec) = recs.get_mut(registration_id) else {
            let phase = self.phase_of(wait, now)?;
            recs.insert(
                registration_id.to_string(),
                Record {
                    owner: owner.to_string(),
                    deadline: now + self.deadline,
                    phase,
                },
            );
            return Ok(());
        };
        if rec.owner != owner {
            return Err(EventError::NotFound);
        }
        match rec.phase {
            Phase::Ended { end, .. } => Err(end_error(end)),
            Phase::Running => Err(EventError::OutOfOrder),
            _ => match self.phase_of(wait, now) {
                Ok(p) => {
                    rec.phase = p;
                    Ok(())
                }
                Err(e) => {
                    rec.phase = self.ended(End::Finished, now);
                    Err(e)
                }
            },
        }
    }

    /// callback の受領。state が、callback を待つ期限内の記録の物と一致する時だけ、state を消費して値を置く。
    /// 合わない時は何も変えない。ここでは step を起こさない（P-HK-15）。
    pub fn deliver_callback(
        &self,
        state: &str,
        params: Vec<(String, String)>,
        now: Instant,
    ) -> Delivered {
        if state.is_empty() {
            return Delivered::Ignored;
        }
        let mut recs = self.lock();
        let found = recs
            .values_mut()
            .find(|r| matches!(&r.phase, Phase::AwaitCallback { state: s, .. } if same(s, state)));
        let Some(rec) = found else {
            return Delivered::Ignored;
        };
        self.expire(rec, now);
        if matches!(rec.phase, Phase::Ended { .. }) {
            return Delivered::Ignored;
        }
        rec.phase = Phase::CallbackReady { params };
        Delivered::Accepted
    }

    /// 再開の時点（`register_status` の先頭）。callback が届いている、または照会の時刻を過ぎていれば、
    /// `Resume` を 1 つの呼出しだけに渡す。走行中の間、他の呼出しは `Waiting`。
    pub fn take_due(&self, registration_id: &str, owner: &str, now: Instant) -> Due {
        let mut recs = self.lock();
        let Some(rec) = recs.get_mut(registration_id).filter(|r| r.owner == owner) else {
            return Due::NotFound;
        };
        self.expire(rec, now);
        match &rec.phase {
            Phase::Ended { end, .. } => match end {
                End::Finished => Due::Finished,
                End::Expired => Due::Expired,
                End::Cancelled => Due::Cancelled,
            },
            Phase::Running | Phase::Idle | Phase::AwaitCallback { .. } => Due::Waiting,
            Phase::AwaitPoll { at } => {
                if now < *at {
                    return Due::Waiting;
                }
                rec.phase = Phase::Running;
                Due::Resume(Event::Poll)
            }
            Phase::CallbackReady { .. } => {
                let Phase::CallbackReady { params } =
                    std::mem::replace(&mut rec.phase, Phase::Running)
                else {
                    unreachable!()
                };
                Due::Resume(Event::Callback { params })
            }
        }
    }

    /// 再開の step の後。走行中に取消されていれば `Err(Cancelled)`（呼ぶ側は保管しない）。
    /// 次の待ちが誤り・期限切れの時は、記録を終端にして誤りを返す。
    pub fn finish_resume(
        &self,
        registration_id: &str,
        next: Next,
        now: Instant,
    ) -> Result<(), EventError> {
        let mut recs = self.lock();
        let Some(rec) = recs.get_mut(registration_id) else {
            return Err(EventError::NotFound);
        };
        match rec.phase {
            Phase::Ended { end, .. } => return Err(end_error(end)),
            Phase::Running => {}
            _ => return Err(EventError::OutOfOrder),
        }
        let wait = match next {
            Next::Terminal => {
                rec.phase = self.ended(End::Finished, now);
                return Ok(());
            }
            Next::Wait(w) => Some(w),
            Next::Idle => None,
        };
        if now >= rec.deadline {
            rec.phase = self.ended(End::Expired, now);
            return Err(EventError::Expired);
        }
        let Some(wait) = wait else {
            rec.phase = Phase::Idle;
            return Ok(());
        };
        match self.phase_of(wait, now) {
            Ok(p) => {
                rec.phase = p;
                Ok(())
            }
            Err(e) => {
                rec.phase = self.ended(End::Finished, now);
                Err(e)
            }
        }
    }

    /// 取消。開始した接続だけが取消せる。走行中の step が在っても取消済みにする。
    pub fn cancel(&self, registration_id: &str, owner: &str, now: Instant) -> Cancel {
        let mut recs = self.lock();
        let Some(rec) = recs.get_mut(registration_id).filter(|r| r.owner == owner) else {
            return Cancel::NotFound;
        };
        self.expire(rec, now);
        match rec.phase {
            Phase::Ended {
                end: End::Cancelled,
                ..
            } => Cancel::Cancelled,
            Phase::Ended { .. } => Cancel::AlreadyTerminal,
            _ => {
                rec.phase = self.ended(End::Cancelled, now);
                Cancel::Cancelled
            }
        }
    }

    /// callback を待つ登録（`Phase::AwaitCallback`）に form を結び付け、新しい 1 回用 id を返す。
    /// id は callback の state とは別の乱数。同じ待ちに再度呼ぶと、前の id は無効になる。
    /// `auto_submit` は、自動で送ってよい form か（ADR 0008）。
    pub fn attach_form_with(
        &self,
        registration_id: &str,
        owner: &str,
        form: PostForm,
        auto_submit: bool,
        now: Instant,
    ) -> Result<String, EventError> {
        let mut recs = self.lock();
        let Some(rec) = recs.get_mut(registration_id).filter(|r| r.owner == owner) else {
            return Err(EventError::NotFound);
        };
        self.expire(rec, now);
        if let Phase::Ended { end, .. } = rec.phase {
            return Err(end_error(end));
        }
        let Phase::AwaitCallback { form: slot, .. } = &mut rec.phase else {
            return Err(EventError::OutOfOrder);
        };
        let id = random_state()?;
        *slot = Some((id.clone(), form, auto_submit));
        Ok(id)
    }

    /// 1 回用 id で form を取り出す。待ちが有効な間の最初の 1 回だけ `Some`。
    /// state と callback 待ちは残す。合わない id では何も変えない。
    /// 2 つ目は、自動の page を返してよいか。自動で送ってよい form への画面遷移で無い要求は、取り出さずに断る（ADR 0008）。
    pub fn take_form_for(
        &self,
        id: &str,
        request: FormRequest,
        now: Instant,
    ) -> Option<(PostForm, bool)> {
        if id.is_empty() {
            return None;
        }
        let mut recs = self.lock();
        let found = recs.values_mut().find(|r| {
            matches!(&r.phase, Phase::AwaitCallback { form: Some((fid, ..)), .. } if same(fid, id))
        });
        let rec = found?;
        self.expire(rec, now);
        let Phase::AwaitCallback { form: slot, .. } = &mut rec.phase else {
            return None;
        };
        if request == FormRequest::NotNavigation && matches!(slot, Some((_, _, true))) {
            return None;
        }
        slot.take()
            .map(|(_, form, auto)| (form, auto && request == FormRequest::Navigation))
    }

    /// 試験用: 手で押す form を結ぶ。
    #[cfg(test)]
    pub(crate) fn attach_form(
        &self,
        registration_id: &str,
        owner: &str,
        form: PostForm,
        now: Instant,
    ) -> Result<String, EventError> {
        self.attach_form_with(registration_id, owner, form, false, now)
    }

    /// 試験用: 種類を確かめられない要求として取り出す。
    #[cfg(test)]
    pub(crate) fn take_form(&self, id: &str, now: Instant) -> Option<PostForm> {
        self.take_form_for(id, FormRequest::Unknown, now)
            .map(|(form, _)| form)
    }
}

/// query の 1 片を解く（`+` は空白）。
fn decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = bytes.get(i + 1..i + 3)?;
                if !hex.iter().all(u8::is_ascii_hexdigit) {
                    return None;
                }
                out.push(u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// callback の query から state を取り出し、残りを params にする（他の値は解釈しない）。
/// state が無い・空・重複、encoding が不正、長過ぎる時は None。
pub fn parse_callback_query(query: &str) -> Option<(String, Vec<(String, String)>)> {
    if query.len() > MAX_CALLBACK_QUERY {
        return None;
    }
    let mut state = None;
    let mut params = Vec::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let (k, v) = (decode(k)?, decode(v)?);
        if k == "state" {
            if state.is_some() {
                return None;
            }
            state = Some(v);
        } else {
            params.push((k, v));
        }
    }
    let state = state.filter(|s| !s.is_empty())?;
    Some((state, params))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "reg-1";
    const OWNER: &str = "conn-a";

    fn events() -> Events {
        Events::new(Some("http://127.0.0.1:1/credential/callback".to_string()))
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn code() -> Vec<(String, String)> {
        vec![("code".to_string(), "synthetic".to_string())]
    }

    fn open_callback(ev: &Events, t: Instant) -> String {
        let state = ev.prepare_state().unwrap().unwrap();
        ev.open(
            ID,
            OWNER,
            Wait::Callback {
                state: state.clone(),
            },
            t,
        )
        .unwrap();
        state
    }

    #[test]
    fn state_is_random_and_long() {
        let ev = events();
        let a = ev.prepare_state().unwrap().unwrap();
        let b = ev.prepare_state().unwrap().unwrap();
        assert_eq!(a.len(), STATE_BYTES * 2);
        assert_ne!(a, b);
        assert_eq!(Events::new(None).prepare_state(), Ok(None));
    }

    #[test]
    fn prepared_state_is_not_valid_until_opened() {
        let ev = events();
        let t = Instant::now();
        let s = ev.prepare_state().unwrap().unwrap();
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Ignored);
    }

    #[test]
    fn callback_resumes_exactly_once() {
        let ev = events();
        let t = Instant::now();
        let s = open_callback(&ev, t);
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Waiting);
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Accepted);
        assert_eq!(
            ev.take_due(ID, OWNER, t),
            Due::Resume(Event::Callback { params: code() })
        );
        // 走行中の間、他の呼出しは起こさない
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Waiting);
        assert_eq!(ev.finish_resume(ID, Next::Terminal, t), Ok(()));
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Finished);
    }

    #[test]
    fn wrong_and_consumed_state_are_ignored() {
        let ev = events();
        let t = Instant::now();
        let s = open_callback(&ev, t);
        assert_eq!(ev.deliver_callback("nope", code(), t), Delivered::Ignored);
        assert_eq!(ev.deliver_callback("", code(), t), Delivered::Ignored);
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Waiting);
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Accepted);
        // 消費済み: 2 度目は受けず、置いた値も変えない
        let other = vec![("code".to_string(), "other".to_string())];
        assert_eq!(ev.deliver_callback(&s, other, t), Delivered::Ignored);
        assert_eq!(
            ev.take_due(ID, OWNER, t),
            Due::Resume(Event::Callback { params: code() })
        );
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Ignored);
    }

    #[test]
    fn next_callback_uses_new_state() {
        let ev = events();
        let t = Instant::now();
        let s1 = open_callback(&ev, t);
        ev.deliver_callback(&s1, code(), t);
        assert!(matches!(ev.take_due(ID, OWNER, t), Due::Resume(_)));
        let s2 = ev.prepare_state().unwrap().unwrap();
        assert_ne!(s1, s2);
        // 走行中は、新しい state もまだ有効でない
        assert_eq!(ev.deliver_callback(&s2, code(), t), Delivered::Ignored);
        ev.finish_resume(ID, Next::Wait(Wait::Callback { state: s2.clone() }), t)
            .unwrap();
        assert_eq!(ev.deliver_callback(&s1, code(), t), Delivered::Ignored);
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Waiting);
        assert_eq!(ev.deliver_callback(&s2, code(), t), Delivered::Accepted);
        assert!(matches!(ev.take_due(ID, OWNER, t), Due::Resume(_)));
    }

    #[test]
    fn poll_resumes_after_the_time_once() {
        let ev = events();
        let t = Instant::now();
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 2000,
            },
            t,
        )
        .unwrap();
        assert_eq!(ev.take_due(ID, OWNER, t + ms(1999)), Due::Waiting);
        assert_eq!(
            ev.take_due(ID, OWNER, t + ms(2000)),
            Due::Resume(Event::Poll)
        );
        assert_eq!(ev.take_due(ID, OWNER, t + ms(2001)), Due::Waiting);
        ev.finish_resume(
            ID,
            Next::Wait(Wait::Poll {
                retry_after_ms: 1000,
            }),
            t + ms(2100),
        )
        .unwrap();
        assert_eq!(ev.take_due(ID, OWNER, t + ms(3099)), Due::Waiting);
        assert_eq!(
            ev.take_due(ID, OWNER, t + ms(3100)),
            Due::Resume(Event::Poll)
        );
    }

    #[test]
    fn other_owner_and_unknown_id_are_the_same() {
        let ev = events();
        let t = Instant::now();
        let s = open_callback(&ev, t);
        assert_eq!(ev.take_due(ID, "conn-b", t), Due::NotFound);
        assert_eq!(ev.take_due("unknown", OWNER, t), Due::NotFound);
        assert_eq!(ev.cancel(ID, "conn-b", t), Cancel::NotFound);
        assert_eq!(ev.cancel("unknown", OWNER, t), Cancel::NotFound);
        assert_eq!(
            ev.open(
                ID,
                "conn-b",
                Wait::Poll {
                    retry_after_ms: 1000
                },
                t
            ),
            Err(EventError::NotFound)
        );
        // 別の接続の操作で状態は変わらない
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Accepted);
    }

    #[test]
    fn deadline_expires_waiting() {
        let ev = events().with_deadline(ms(100));
        let t = Instant::now();
        let s = open_callback(&ev, t);
        assert_eq!(ev.take_due(ID, OWNER, t + ms(99)), Due::Waiting);
        assert_eq!(
            ev.deliver_callback(&s, code(), t + ms(100)),
            Delivered::Ignored
        );
        assert_eq!(ev.take_due(ID, OWNER, t + ms(100)), Due::Expired);
        assert_eq!(ev.cancel(ID, OWNER, t + ms(100)), Cancel::AlreadyTerminal);
        assert_eq!(
            ev.open(
                ID,
                OWNER,
                Wait::Poll {
                    retry_after_ms: 1000
                },
                t + ms(120)
            ),
            Err(EventError::Expired)
        );
    }

    #[test]
    fn deadline_counts_from_first_open() {
        let ev = events().with_deadline(ms(5000));
        let t = Instant::now();
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert_eq!(
            ev.take_due(ID, OWNER, t + ms(1000)),
            Due::Resume(Event::Poll)
        );
        ev.finish_resume(
            ID,
            Next::Wait(Wait::Poll {
                retry_after_ms: 3000,
            }),
            t + ms(3000),
        )
        .unwrap();
        // 次の照会の時刻（6000）より前に期限（5000）が来る
        assert_eq!(ev.take_due(ID, OWNER, t + ms(4999)), Due::Waiting);
        assert_eq!(ev.take_due(ID, OWNER, t + ms(6000)), Due::Expired);
    }

    #[test]
    fn resume_past_deadline_may_finish_but_not_wait() {
        let ev = events().with_deadline(ms(2000));
        let t = Instant::now();
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert!(matches!(
            ev.take_due(ID, OWNER, t + ms(1500)),
            Due::Resume(_)
        ));
        // 走行中は期限で止めない
        assert_eq!(ev.take_due(ID, OWNER, t + ms(2500)), Due::Waiting);
        assert_eq!(
            ev.finish_resume(
                ID,
                Next::Wait(Wait::Poll {
                    retry_after_ms: 1000
                }),
                t + ms(2500)
            ),
            Err(EventError::Expired)
        );
        assert_eq!(ev.take_due(ID, OWNER, t + ms(2500)), Due::Expired);

        let ev = events().with_deadline(ms(2000));
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert!(matches!(
            ev.take_due(ID, OWNER, t + ms(1500)),
            Due::Resume(_)
        ));
        assert_eq!(ev.finish_resume(ID, Next::Terminal, t + ms(2500)), Ok(()));
    }

    #[test]
    fn cancel_blocks_callback_and_status() {
        let ev = events();
        let t = Instant::now();
        let s = open_callback(&ev, t);
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
        assert_eq!(ev.deliver_callback(&s, code(), t), Delivered::Ignored);
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Cancelled);
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
    }

    #[test]
    fn cancel_during_resume_forbids_put() {
        let ev = events();
        let t = Instant::now();
        let s = open_callback(&ev, t);
        ev.deliver_callback(&s, code(), t);
        assert!(matches!(ev.take_due(ID, OWNER, t), Due::Resume(_)));
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
        assert_eq!(
            ev.finish_resume(ID, Next::Terminal, t),
            Err(EventError::Cancelled)
        );
        assert_eq!(
            ev.finish_resume(
                ID,
                Next::Wait(Wait::Poll {
                    retry_after_ms: 1000
                }),
                t
            ),
            Err(EventError::Cancelled)
        );
        assert_eq!(ev.take_due(ID, OWNER, t), Due::Cancelled);
    }

    #[test]
    fn cancel_stops_polling() {
        let ev = events();
        let t = Instant::now();
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
        assert_eq!(ev.take_due(ID, OWNER, t + ms(5000)), Due::Cancelled);
    }

    #[test]
    fn retry_after_out_of_range_is_an_error() {
        let ev = events();
        let t = Instant::now();
        for bad in [0, 999, 30001, u64::MAX] {
            assert_eq!(
                ev.open(
                    ID,
                    OWNER,
                    Wait::Poll {
                        retry_after_ms: bad
                    },
                    t
                ),
                Err(EventError::InvalidRetryAfter)
            );
            // 記録は作らない
            assert_eq!(ev.take_due(ID, OWNER, t), Due::NotFound);
        }
        for ok in [1000, 30000] {
            let id = format!("reg-{ok}");
            assert_eq!(
                ev.open(&id, OWNER, Wait::Poll { retry_after_ms: ok }, t),
                Ok(())
            );
        }
        // 再開の後の誤りは、記録を終端にする
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert!(matches!(
            ev.take_due(ID, OWNER, t + ms(1000)),
            Due::Resume(_)
        ));
        assert_eq!(
            ev.finish_resume(
                ID,
                Next::Wait(Wait::Poll {
                    retry_after_ms: 500
                }),
                t + ms(1000)
            ),
            Err(EventError::InvalidRetryAfter)
        );
        assert_eq!(ev.take_due(ID, OWNER, t + ms(1000)), Due::Finished);
        assert_eq!(EventError::InvalidRetryAfter.code(), "registration_failed");
    }

    #[test]
    fn direct_http_leaves_the_url_to_each_registration() {
        let ev = Events::direct_http(3000);
        let t = Instant::now();
        assert_eq!(ev.direct_port(), Some(3000));
        assert_eq!(Events::new(None).direct_port(), None);
        // server 単位の URL は持たない（登録の側が記録の値で決める）
        assert_eq!(ev.callback_url(), None);
        assert_eq!(ev.prepare_state(), Ok(None));
        assert_eq!(
            ev.open(
                ID,
                OWNER,
                Wait::Callback {
                    state: "x".to_string()
                },
                t
            ),
            Ok(())
        );
    }

    #[test]
    fn callback_wait_without_url_is_an_error() {
        let ev = Events::new(None);
        let t = Instant::now();
        assert_eq!(ev.callback_url(), None);
        assert_eq!(
            ev.open(
                ID,
                OWNER,
                Wait::Callback {
                    state: "x".to_string()
                },
                t
            ),
            Err(EventError::NoCallbackUrl)
        );
        assert_eq!(ev.take_due(ID, OWNER, t), Due::NotFound);
        // 照会型はそのまま進む
        assert_eq!(
            ev.open(
                ID,
                OWNER,
                Wait::Poll {
                    retry_after_ms: 1000
                },
                t
            ),
            Ok(())
        );
    }

    #[test]
    fn calls_out_of_order() {
        let ev = events();
        let t = Instant::now();
        assert_eq!(
            ev.finish_resume(ID, Next::Terminal, t),
            Err(EventError::NotFound)
        );
        let s = open_callback(&ev, t);
        assert_eq!(
            ev.finish_resume(ID, Next::Terminal, t),
            Err(EventError::OutOfOrder)
        );
        ev.deliver_callback(&s, code(), t);
        assert!(matches!(ev.take_due(ID, OWNER, t), Due::Resume(_)));
        assert_eq!(
            ev.open(
                ID,
                OWNER,
                Wait::Poll {
                    retry_after_ms: 1000
                },
                t
            ),
            Err(EventError::OutOfOrder)
        );
    }

    #[test]
    fn ended_records_are_swept() {
        let ev = events().with_deadline(ms(100));
        let t = Instant::now();
        open_callback(&ev, t);
        // 別の登録の open が掃除する: 期限切れにし、保持の時間の後に落とす
        ev.open(
            "other",
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t + ms(150),
        )
        .unwrap();
        assert_eq!(ev.take_due(ID, OWNER, t + ms(150)), Due::Expired);
        ev.open(
            "third",
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t + ms(300),
        )
        .unwrap();
        assert_eq!(ev.take_due(ID, OWNER, t + ms(300)), Due::NotFound);
    }

    #[test]
    fn debug_does_not_show_values() {
        let w = Wait::Callback {
            state: "SECRET-STATE".to_string(),
        };
        let e = Event::Callback {
            params: vec![("code".to_string(), "SECRET-CODE".to_string())],
        };
        let text = format!("{w:?} {e:?} {:?} {:?}", Due::Resume(e.clone()), events());
        assert!(!text.contains("SECRET"), "{text}");
        assert!(!CALLBACK_HTML_OK.contains('{') && !CALLBACK_HTML_REJECTED.contains('{'));
    }

    #[test]
    fn parse_query() {
        assert_eq!(
            parse_callback_query("code=a%2Fb&state=s1&x=1+2"),
            Some((
                "s1".to_string(),
                vec![
                    ("code".to_string(), "a/b".to_string()),
                    ("x".to_string(), "1 2".to_string())
                ]
            ))
        );
        assert_eq!(
            parse_callback_query("state=s1&flag"),
            Some(("s1".to_string(), vec![("flag".to_string(), String::new())]))
        );
        for bad in [
            "",
            "code=a",
            "state=",
            "state=a&state=b",
            "state=%zz",
            "state=a&code=%2",
            "state=%ff",
        ] {
            assert_eq!(parse_callback_query(bad), None, "{bad}");
        }
        let long = format!("state=s&x={}", "a".repeat(MAX_CALLBACK_QUERY));
        assert_eq!(parse_callback_query(&long), None);
    }

    fn post_form() -> PostForm {
        PostForm {
            action: "https://login.example/submit".to_string(),
            fields: vec![
                ("login".to_string(), "SECRET-FIELD".to_string()),
                ("token".to_string(), "SECRET-VALUE".to_string()),
            ],
        }
    }

    #[test]
    fn form_is_taken_once_and_id_differs_from_state() {
        let ev = events();
        let t = Instant::now();
        let state = open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_ne!(id, state);
        assert_eq!(id.len(), STATE_BYTES * 2);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(ev.take_form(&id, t), Some(post_form()));
        assert_eq!(ev.take_form(&id, t), None);
    }

    #[test]
    fn second_attach_replaces_the_form_id() {
        let ev = events();
        let t = Instant::now();
        open_callback(&ev, t);
        let first = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        let second = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_ne!(first, second);
        assert_eq!(ev.take_form(&first, t), None);
        assert_eq!(ev.take_form(&second, t), Some(post_form()));
    }

    #[test]
    fn auto_form_is_auto_only_for_navigation() {
        let t = Instant::now();
        for (auto, request, want) in [
            (true, FormRequest::Navigation, true),
            (true, FormRequest::Unknown, false),
            (false, FormRequest::Navigation, false),
            (false, FormRequest::Unknown, false),
            (false, FormRequest::NotNavigation, false),
        ] {
            let ev = events();
            open_callback(&ev, t);
            let id = ev
                .attach_form_with(ID, OWNER, post_form(), auto, t)
                .unwrap();
            assert_eq!(
                ev.take_form_for(&id, request, t),
                Some((post_form(), want)),
                "{auto} {request:?}"
            );
            assert_eq!(ev.take_form_for(&id, request, t), None);
        }
    }

    #[test]
    fn auto_form_is_not_consumed_by_non_navigation() {
        let ev = events().with_deadline(ms(100));
        let t = Instant::now();
        open_callback(&ev, t);
        let id = ev
            .attach_form_with(ID, OWNER, post_form(), true, t)
            .unwrap();
        for _ in 0..2 {
            assert_eq!(ev.take_form_for(&id, FormRequest::NotNavigation, t), None);
        }
        assert_eq!(
            ev.take_form_for(&id, FormRequest::Navigation, t),
            Some((post_form(), true))
        );
    }

    #[test]
    fn expired_or_cancelled_auto_form_is_none() {
        let ev = events().with_deadline(ms(100));
        let t = Instant::now();
        open_callback(&ev, t);
        let id = ev
            .attach_form_with(ID, OWNER, post_form(), true, t)
            .unwrap();
        assert_eq!(
            ev.take_form_for(&id, FormRequest::Navigation, t + ms(100)),
            None
        );
        let ev = events();
        open_callback(&ev, t);
        let id = ev
            .attach_form_with(ID, OWNER, post_form(), true, t)
            .unwrap();
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
        assert_eq!(ev.take_form_for(&id, FormRequest::Navigation, t), None);
    }

    #[test]
    fn unknown_form_id_is_none() {
        let ev = events();
        let t = Instant::now();
        open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_eq!(ev.take_form("nope", t), None);
        assert_eq!(ev.take_form("", t), None);
        // 合わない id では消費しない
        assert_eq!(ev.take_form(&id, t), Some(post_form()));
    }

    #[test]
    fn cancel_drops_form() {
        let ev = events();
        let t = Instant::now();
        open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_eq!(ev.cancel(ID, OWNER, t), Cancel::Cancelled);
        assert_eq!(ev.take_form(&id, t), None);
    }

    #[test]
    fn deadline_drops_form() {
        let ev = events().with_deadline(ms(100));
        let t = Instant::now();
        open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_eq!(ev.take_form(&id, t + ms(100)), None);
    }

    #[test]
    fn callback_drops_form() {
        let ev = events();
        let t = Instant::now();
        let state = open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_eq!(ev.deliver_callback(&state, code(), t), Delivered::Accepted);
        assert_eq!(ev.take_form(&id, t), None);
    }

    #[test]
    fn replaced_wait_drops_form() {
        let ev = events();
        let t = Instant::now();
        let state = open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        ev.deliver_callback(&state, code(), t);
        assert!(matches!(ev.take_due(ID, OWNER, t), Due::Resume(_)));
        let next = ev.prepare_state().unwrap().unwrap();
        ev.finish_resume(ID, Next::Wait(Wait::Callback { state: next }), t)
            .unwrap();
        assert_eq!(ev.take_form(&id, t), None);
    }

    #[test]
    fn take_form_leaves_callback_accepted() {
        let ev = events();
        let t = Instant::now();
        let state = open_callback(&ev, t);
        let id = ev.attach_form(ID, OWNER, post_form(), t).unwrap();
        assert_eq!(ev.take_form(&id, t), Some(post_form()));
        assert_eq!(ev.deliver_callback(&state, code(), t), Delivered::Accepted);
        assert!(matches!(
            ev.take_due(ID, OWNER, t),
            Due::Resume(Event::Callback { .. })
        ));
    }

    #[test]
    fn other_owner_cannot_attach_form() {
        let ev = events();
        let t = Instant::now();
        open_callback(&ev, t);
        assert_eq!(
            ev.attach_form(ID, "conn-b", post_form(), t),
            Err(EventError::NotFound)
        );
        assert_eq!(
            ev.attach_form("unknown", OWNER, post_form(), t),
            Err(EventError::NotFound)
        );
    }

    #[test]
    fn attach_form_on_poll_is_out_of_order() {
        let ev = events();
        let t = Instant::now();
        ev.open(
            ID,
            OWNER,
            Wait::Poll {
                retry_after_ms: 1000,
            },
            t,
        )
        .unwrap();
        assert_eq!(
            ev.attach_form(ID, OWNER, post_form(), t),
            Err(EventError::OutOfOrder)
        );
    }

    #[test]
    fn post_form_debug_hides_values() {
        let text = format!("{:?}", post_form());
        assert_eq!(text, "PostForm(2 fields)");
        assert!(!text.contains("SECRET"), "{text}");
        assert!(!text.contains("login.example"), "{text}");
    }
}
