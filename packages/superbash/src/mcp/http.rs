//! Streamable HTTP の待ち受け（endpoint は `/mcp`）。
//!
//! MCP の仕様が localhost の server に求める DNS rebinding の対策（Host と Origin の確かめ）は、
//! rmcp の設定で有効にする。認証は仕様に無いので足さない。
//!
//! `--host` が CIDR（`<address>/<prefix>`）の時は、その範囲に入る自 host の address 1 つで待ち受け、
//! 繋いで来た TCP の相手（peer）の address がその範囲に入る要求だけを通す。
//! 転送 header（`X-Forwarded-For` など）は見ない。範囲を読めない・prefix が 0・合う address が無い・複数ある・link-local だけの時は起動しない。

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use axum::extract::{ConnectInfo, Path, Request};
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::TcpListener;

use super::registration_events::{
    CALLBACK_HTML_OK, CALLBACK_HTML_REJECTED, CALLBACK_PATH, Delivered, Events, FORM_PATH_PREFIX,
    FormRequest, parse_callback_query,
};
use super::relay_form::{self, FORM_CSP_REJECTED, FORM_HTML_REJECTED};
use super::server::{ConnectionServer, SuperbashServer, repo_from_uri};

pub const ENDPOINT: &str = "/mcp";

/// 接続元の範囲（`--host` の CIDR）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cidr {
    net: IpAddr,
    prefix: u8,
}

/// address を (値, bit 幅) にする。
fn bits(ip: IpAddr) -> (u128, u8) {
    match ip {
        IpAddr::V4(a) => (u128::from(u32::from(a)), 32),
        IpAddr::V6(a) => (u128::from(a), 128),
    }
}

impl Cidr {
    /// `<address>/<prefix>` を読む。prefix が 0・幅を超える・数字で無い・host の bit が立っている物は誤り。
    fn parse(s: &str) -> Result<Self> {
        let Some((addr, prefix)) = s.split_once('/') else {
            bail!("--host: CIDR で無い: {s}");
        };
        let addr = addr.trim_start_matches('[').trim_end_matches(']');
        let Ok(net) = addr.parse::<IpAddr>() else {
            bail!("--host: CIDR の address を読めない: {s}");
        };
        let width = bits(net).1;
        if prefix.is_empty() || prefix.len() > 3 || !prefix.bytes().all(|b| b.is_ascii_digit()) {
            bail!("--host: CIDR の prefix を読めない: {s}");
        }
        let prefix: u8 = match prefix.parse::<u16>() {
            Ok(p) if p <= u16::from(width) => p as u8,
            _ => bail!("--host: CIDR の prefix が 1〜{width} で無い: {s}"),
        };
        // prefix 0 は全部の接続元を通す範囲になるので、IPv4・IPv6 とも受け付けない（#25 の Sam の回答 (a)）
        if prefix == 0 {
            bail!("--host: CIDR の prefix 0 は使えない（全部の接続元を通す範囲になる）: {s}");
        }
        let c = Cidr { net, prefix };
        if bits(net).0 & c.mask() != bits(net).0 {
            bail!("--host: CIDR の address に prefix より下の bit が立っている: {s}");
        }
        Ok(c)
    }

    fn mask(&self) -> u128 {
        let width = bits(self.net).1;
        // parse は prefix 0 を受け付けないので、ここには来ない。下の shift の量が幅と同じにならない為に残す
        if self.prefix == 0 {
            return 0;
        }
        let all = !0u128 >> (128 - u32::from(width));
        all & (!0u128 << (u32::from(width) - u32::from(self.prefix)))
    }

    /// `ip` が範囲に入るか。IPv4 を写した IPv6（`::ffff:a.b.c.d`）は IPv4 として比べる。family が違えば入らない。
    fn contains(&self, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        if ip.is_ipv4() != self.net.is_ipv4() {
            return false;
        }
        bits(ip).0 & self.mask() == bits(self.net).0
    }
}

/// 範囲の指定が無ければ全部通す（従来どおり）。あれば、peer が範囲に入る時だけ通す。
fn peer_allowed(allow: Option<Cidr>, peer: IpAddr) -> bool {
    allow.is_none_or(|c| c.contains(peer))
}

/// 範囲に入る自 host の address を 1 つ選ぶ。無い・複数ある時は誤り（どちらも待ち受けない）。
fn pick_bind(cidr: Cidr, shown: &str, addrs: &[IpAddr]) -> Result<IpAddr> {
    let hit: Vec<IpAddr> = addrs
        .iter()
        .copied()
        .filter(|a| cidr.contains(*a))
        .collect();
    match hit.as_slice() {
        // link-local は zone が要り、address だけでは待ち受けられない
        [IpAddr::V6(v6)] if v6.is_unicast_link_local() => {
            bail!("--host: {shown} に入る address は link-local（{v6}）だけで、待ち受けに使えない")
        }
        [one] => Ok(*one),
        [] => bail!("--host: {shown} に入る address を持つ interface が無い"),
        many => bail!(
            "--host: {shown} に入る address が複数ある（{}）。1 つに絞れる範囲を指定する",
            many.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// 動いている interface の address（重複無し）。
fn local_addrs() -> std::io::Result<Vec<IpAddr>> {
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs は成功時に head へ list の先頭を書く。失敗時は使わない。
    if unsafe { libc::getifaddrs(&mut head) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut out = Vec::new();
    let mut cur = head;
    while !cur.is_null() {
        // SAFETY: cur は getifaddrs の返した list の要素で、freeifaddrs まで有効。
        let ifa = unsafe { &*cur };
        let up = ifa.ifa_flags & (libc::IFF_UP as libc::c_uint) != 0;
        if up && !ifa.ifa_addr.is_null() {
            // SAFETY: ifa_addr は null で無く、sa_family の示す型の sockaddr を指す。
            // 位置合わせを仮定しないよう read_unaligned で写す。
            unsafe {
                match libc::c_int::from((&raw const (*ifa.ifa_addr).sa_family).read_unaligned()) {
                    libc::AF_INET => {
                        let sin = ifa.ifa_addr.cast::<libc::sockaddr_in>().read_unaligned();
                        out.push(IpAddr::V4(Ipv4Addr::from(u32::from_be(
                            sin.sin_addr.s_addr,
                        ))));
                    }
                    libc::AF_INET6 => {
                        let sin6 = ifa.ifa_addr.cast::<libc::sockaddr_in6>().read_unaligned();
                        out.push(IpAddr::V6(Ipv6Addr::from(sin6.sin6_addr.s6_addr)));
                    }
                    _ => {}
                }
            }
        }
        cur = ifa.ifa_next;
    }
    // SAFETY: head は getifaddrs の返した list で、ここより後では使わない。
    unsafe { libc::freeifaddrs(head) };
    out.sort();
    out.dedup();
    Ok(out)
}

/// `--host` を、待ち受ける host と接続元の範囲に解く。
/// CIDR で無ければ今までどおり（その host で待ち受け、接続元は絞らない）。
fn resolve(host: &str) -> Result<(String, Option<Cidr>)> {
    if !host.contains('/') {
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        return Ok((bare.to_string(), None));
    }
    let cidr = Cidr::parse(host)?;
    let addrs = local_addrs().context("--host: interface の address を調べられない")?;
    let ip = pick_bind(cidr, host, &addrs)?;
    Ok((ip.to_string(), Some(cidr)))
}

/// Host と Origin の許可（loopback）。`host` が loopback で無ければ、その host も足す。
fn config(host: &str) -> StreamableHttpServerConfig {
    let mut hosts = vec!["localhost".to_string(), "127.0.0.1".into(), "::1".into()];
    let mut origins = vec![
        "http://localhost:*".to_string(),
        "http://127.0.0.1:*".into(),
        "http://[::1]:*".into(),
    ];
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if !hosts.iter().any(|h| h == bare) {
        hosts.push(bare.to_string());
        let shown = if bare.contains(':') {
            format!("[{bare}]")
        } else {
            bare.to_string()
        };
        origins.push(format!("http://{shown}:*"));
    }
    StreamableHttpServerConfig::default()
        .with_allowed_hosts(hosts)
        .with_allowed_origins(origins)
}

/// 外部認可の callback の受領（`GET /credential/callback`。Issue #50。oauth-authorization-flow 6.10.4）。
/// state が、callback を待つ期限内の登録の物と一致する時だけ 200。他（query が無い・読めない・
/// state が未知・消費済み・期限切れ・取消済み）は全て同じ 400。応答は固定の HTML だけで、受けた値を埋め込まない。
/// ここでは登録コマンドを起こさない（再開は `register_status` の側）。
fn callback_response(events: &Events, query: Option<&str>, now: Instant) -> Response {
    let accepted = query
        .and_then(parse_callback_query)
        .is_some_and(|(state, params)| {
            events.deliver_callback(&state, params, now) == Delivered::Accepted
        });
    let (status, html) = if accepted {
        (StatusCode::OK, CALLBACK_HTML_OK)
    } else {
        (StatusCode::BAD_REQUEST, CALLBACK_HTML_REJECTED)
    };
    (
        status,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::REFERRER_POLICY, "no-referrer"),
        ],
        html,
    )
        .into_response()
}

/// id の形（空で無い・長さ 128 以下・ASCII の英数字だけ）。合わなければ記録を見ない。
fn form_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// 中継 page への要求の種類（ADR 0008）。header が同じ名前で複数在る時は、全部が合う時だけ合うと読む。
/// `Sec-Fetch-Dest` の無い要求は、`Sec-Fetch-Mode` の値に関わらず Unknown（手動）。Node の fetch は
/// `Sec-Fetch-Mode: cors` だけを自分で付けるので、断ると、それで中継する Host から手動の page も開けない。
fn form_request(method: &Method, headers: &HeaderMap) -> FormRequest {
    let is = |name: &str, want: &str| {
        let mut values = headers.get_all(name).iter().peekable();
        values.peek()?;
        Some(values.all(|v| v.as_bytes() == want.as_bytes()))
    };
    let mode = is("sec-fetch-mode", "navigate");
    let dest = is("sec-fetch-dest", "document");
    if method != Method::GET
        || headers.contains_key("sec-purpose")
        || headers.contains_key("purpose")
        || dest == Some(false)
        || (dest.is_some() && mode == Some(false))
    {
        FormRequest::NotNavigation
    } else if mode.is_some() && dest.is_some() {
        FormRequest::Navigation
    } else {
        FormRequest::Unknown
    }
}

/// 中継 page（`GET /credential/form/<id>`。Issue #193）。
/// 待ちが有効で、まだ消費しておらず、action が https の時だけ 200。他は全て同じ 400（受けた値は埋め込まない）。
/// 自動で送る page は、葉が宣言した form への画面遷移の要求にだけ返す（ADR 0008）。
fn form_page(events: &Events, id: &str, request: FormRequest, now: Instant) -> Response {
    let rejected = (
        StatusCode::BAD_REQUEST,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::REFERRER_POLICY, "no-referrer"),
            (header::CONTENT_SECURITY_POLICY, FORM_CSP_REJECTED),
        ],
        FORM_HTML_REJECTED,
    )
        .into_response();
    if !form_id_ok(id) {
        return rejected;
    }
    let Some((form, auto)) = events.take_form_for(id, request, now) else {
        return rejected;
    };
    let page = if auto {
        relay_form::render_auto(&form)
    } else {
        relay_form::render(&form)
    };
    let Some(page) = page else {
        return rejected;
    };
    let Ok(csp) = header::HeaderValue::from_str(&page.csp) else {
        return rejected;
    };
    let mut resp = (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::REFERRER_POLICY, "no-referrer"),
        ],
        page.html,
    )
        .into_response();
    resp.headers_mut()
        .insert(header::CONTENT_SECURITY_POLICY, csp);
    resp
}

/// 待ち受けた socket（address を知ってから動かす。試験は空き port で使う）。
pub struct Bound {
    listener: TcpListener,
    /// 解いた待ち受けの host（Host と Origin の確かめに使う）
    bind: String,
    allow: Option<Cidr>,
    /// 外部認可イベントの相関（既定は callback URL 無しの空の物。どの callback も受けない）
    events: Events,
    pub addr: SocketAddr,
}

/// `--host`・`--port` で待ち受ける（要求を受けるのは `run_*` から）。
pub async fn bind(host: &str, port: u16) -> Result<Bound> {
    let (bind, allow) = resolve(host)?;
    let listener = TcpListener::bind((bind.as_str(), port))
        .await
        .with_context(|| format!("{host}:{port} で待ち受けられない"))?;
    let addr: SocketAddr = listener.local_addr()?;
    Ok(Bound {
        listener,
        bind,
        allow,
        events: Events::new(None),
        addr,
    })
}

impl Bound {
    /// 外部認可イベントの相関を差し替える（登録の側と同じ `Events` を共有する。Issue #50）。
    pub fn with_events(mut self, events: Events) -> Self {
        self.events = events;
        self
    }

    /// 接続 URL の `repo` で toolset を選ぶ（契約 6 章）。toolset の指定無しで動き、接続 0 でも待ち受ける。
    pub async fn run_connections(self, server: ConnectionServer) -> Result<()> {
        self.run(move || server.for_session(), true).await
    }

    /// 起動の時に決めた toolset 1 つで動かす（今の起動経路。親の合流で `run_connections` に替わる）。
    async fn run_fixed(self, server: SuperbashServer) -> Result<()> {
        self.run(move || server.clone(), false).await
    }

    async fn run<S>(
        self,
        factory: impl Fn() -> S + Send + Sync + 'static,
        by_repo: bool,
    ) -> Result<()>
    where
        S: rmcp::ServerHandler + Send + 'static,
    {
        let allow = self.allow;
        let service = StreamableHttpService::new(
            move || Ok(factory()),
            Arc::new(LocalSessionManager::default()),
            // Host と Origin の確かめは、解いた待ち受けの address に対して行う
            config(&self.bind),
        );
        // 接続元の範囲は TCP の peer の address だけで決める（header は見ない）。範囲の外は 403。
        // 接続単位の時は、どの method でも先に URL を検査する（契約 1 章）。誤りは 400 と理由。
        // callback と中継 page は MCP のセッションも `repo` も持たない GET。接続元の範囲の確かめは同じに掛かる。
        let events = self.events.clone();
        let form_events = self.events.clone();
        let form_path = format!("{FORM_PATH_PREFIX}{{id}}");
        let app = axum::Router::new()
            .route_service(ENDPOINT, service)
            .route(
                CALLBACK_PATH,
                axum::routing::get(move |uri: Uri| async move {
                    callback_response(&events, uri.query(), Instant::now())
                }),
            )
            .route(
                &form_path,
                axum::routing::get(
                    move |method: Method, Path(id): Path<String>, headers: HeaderMap| async move {
                        let request = form_request(&method, &headers);
                        form_page(&form_events, &id, request, Instant::now())
                    },
                ),
            )
            .layer(
            axum::middleware::from_fn(
                move |ConnectInfo(peer): ConnectInfo<SocketAddr>, req: Request, next: Next| async move {
                    if !peer_allowed(allow, peer.ip()) {
                        return StatusCode::FORBIDDEN.into_response();
                    }
                    if by_repo && req.uri().path() != CALLBACK_PATH && !req.uri().path().starts_with(FORM_PATH_PREFIX) && let Err(e) = repo_from_uri(req.uri()) {
 return (StatusCode::BAD_REQUEST, e).into_response();
 }
                    // MCP セッションも project の header も無い道具の呼出しは、資格情報の scope が決まらない。
                    // transport の拒否に任せず、道具の結果の形で scope_unbound を返す（Issue #96）。
                    let unbound = req.method() == axum::http::Method::POST
                        && !req.headers().contains_key("mcp-session-id")
                        && !req.headers().contains_key(super::server::PROJECT_HEADER);
                    if unbound {
                        // 止めるのは、rmcp が session 無しで拒否した道具の呼出しだけ。session を持たない版
                        // （2026-07-28 以降）の要求は rmcp が通すので、scope の判定は道具の側に任せる。
                        const SESSION_REQUIRED: &[u8] = b"Bad Request: Session ID is required";
                        let (parts, body) = req.into_parts();
                        let Ok(bytes) = axum::body::to_bytes(body, 16 * 1024 * 1024).await else {
                            return StatusCode::PAYLOAD_TOO_LARGE.into_response();
                        };
                        let call_id = serde_json::from_slice::<serde_json::Value>(&bytes)
                            .ok()
                            .filter(|v| {
                                v.get("method").and_then(serde_json::Value::as_str)
                                    == Some("tools/call")
                            })
                            .map(|v| v.get("id").cloned().unwrap_or(serde_json::Value::Null));
                        let req = Request::from_parts(parts, axum::body::Body::from(bytes));
                        let resp = next.run(req).await;
                        let Some(id) = call_id else {
                            return resp;
                        };
                        if resp.status() != StatusCode::BAD_REQUEST {
                            return resp;
                        }
                        let (head, body) = resp.into_parts();
                        let Ok(text) = axum::body::to_bytes(body, 64 * 1024).await else {
                            return StatusCode::BAD_REQUEST.into_response();
                        };
                        if text.as_ref() != SESSION_REQUIRED {
                            return axum::response::Response::from_parts(
                                head,
                                axum::body::Body::from(text),
                            );
                        }
                        let reply = serde_json::json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "content": [{ "type": "text", "text": "scope_unbound: MCP セッションも project の指定も無い" }],
                                "structuredContent": { "code": "scope_unbound" },
                                "isError": true
                            }
                        });
                        return (
                            StatusCode::OK,
                            [(axum::http::header::CONTENT_TYPE, "application/json")],
                            reply.to_string(),
                        )
                            .into_response();
                    }
                    next.run(req).await
                },
            ),
        );
        axum::serve(
            self.listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .context("MCP server が異常終了")
    }
}

/// 信号が来たら、開いたままの接続（SSE など）を待たずに抜ける。抜けると server が落ち、
/// background で走っている command も止まる（exec.rs の GroupKill）。
async fn until_signal(run: impl Future<Output = Result<()>>) -> Result<()> {
    tokio::select! {
        r = run => r,
        () = shutdown_signal() => Ok(()),
    }
}

/// 待ち受けを始め、address を 1 行（stdout）出し、SIGINT / SIGTERM まで動く。
pub async fn serve(server: SuperbashServer, host: &str, port: u16) -> Result<()> {
    let bound = bind(host, port).await?;
    println!("superbash: listening on http://{}{ENDPOINT}", bound.addr);
    until_signal(bound.run_fixed(server)).await
}

/// 登録開始の要求の接続先 Host（`host` か `host:port`）から callback URL を作る（Issue #177）。
/// 受けるのは Host の文字列と、実際に待ち受けた port だけ（`Forwarded`・`X-Forwarded-*`・Origin は引数に無い）。
/// host は IPv4・括弧付きの IPv6（zone は不可）・英数字と `.` `-` の名前。port は省略なら 80 と読み、
/// 待ち受けた port と一致する時だけ採る。合わない・読めない時は None（推測で補わない）。
/// ここは Host の許可を広げない（許可は rmcp の Host の確かめと peer の範囲の確かめが先に行う）。
pub(crate) fn host_callback_url(host: &str, bound_port: u16) -> Option<String> {
    let (name_ok, port) = if let Some(rest) = host.strip_prefix('[') {
        let (addr, tail) = rest.split_once(']')?;
        let port = match tail {
            "" => None,
            t => Some(t.strip_prefix(':')?),
        };
        (addr.parse::<Ipv6Addr>().is_ok(), port)
    } else {
        let (name, port) = match host.rsplit_once(':') {
            Some((name, port)) => (name, Some(port)),
            None => (host, None),
        };
        let ok = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
        (ok, port)
    };
    if !name_ok {
        return None;
    }
    let port: u16 = match port {
        None => 80,
        Some(p)
            if !p.is_empty() && !p.starts_with('0') && p.bytes().all(|b| b.is_ascii_digit()) =>
        {
            p.parse().ok()?
        }
        Some(_) => return None,
    };
    (port == bound_port).then(|| format!("http://{host}{CALLBACK_PATH}"))
}

/// `--callback-base-url` の値から callback URL を作る（Issue #177）。
/// 絶対 URL（scheme は http・https だけ、authority 有り）で、userinfo・query・fragment を持たない物だけ読む。
/// path の prefix は保ち、末尾の `/` を除いて固定の route を足す。誤りの文に値は出さない（userinfo が入り得る）。
pub fn callback_url_from_base(base: &str) -> Result<String> {
    const OPT: &str = "--callback-base-url";
    let bad = |b: u8| {
        b.is_ascii_whitespace() || b.is_ascii_control() || matches!(b, b'?' | b'#' | b'@' | b'\\')
    };
    if base.is_empty() || base.bytes().any(bad) {
        bail!("{OPT}: 空、または使えない文字（空白・`?`・`#`・`@`）を含む");
    }
    let Ok(uri) = base.parse::<Uri>() else {
        bail!("{OPT}: URL を読めない");
    };
    let scheme = match uri.scheme_str() {
        Some(s @ ("http" | "https")) => s,
        _ => bail!("{OPT}: http か https の絶対 URL で無い"),
    };
    let Some(authority) = uri
        .authority()
        .map(|a| a.as_str())
        .filter(|a| !a.is_empty())
    else {
        bail!("{OPT}: host が無い");
    };
    let prefix = uri.path().trim_end_matches('/');
    Ok(format!("{scheme}://{authority}{prefix}{CALLBACK_PATH}"))
}

/// `serve` の接続単位の版（toolset は接続 URL の `repo` で選ぶ）。
pub async fn serve_connections(server: ConnectionServer, host: &str, port: u16) -> Result<()> {
    let bound = bind(host, port).await?;
    // 明示の callback URL（`--callback-base-url`）が無い時は、登録ごとに、登録開始の要求の接続先 Host から作る（Issue #177）。
    // loopback に限らず、`--host` が CIDR でも同じ。ここで渡すのは、照合に使う実際の待ち受け port だけ。
    let server = if server.events().callback_url().is_none() {
        server.with_events(Events::direct_http(bound.addr.port()))
    } else {
        server
    };
    // callback の route と登録の記録は、同じ `Events` を見る（Issue #50。別々だと callback が登録へ届かない）。
    let bound = bound.with_events(server.events().clone());
    println!("superbash: listening on http://{}{ENDPOINT}", bound.addr);
    until_signal(bound.run_connections(server)).await
}

async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate()).expect("SIGTERM を扱えない");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn host_callback_url_follows_the_connected_host() {
        for (host, port, want) in [
            (
                "192.168.1.203:3000",
                3000,
                "http://192.168.1.203:3000/credential/callback",
            ),
            (
                "localhost:7391",
                7391,
                "http://localhost:7391/credential/callback",
            ),
            (
                "127.0.0.1:7391",
                7391,
                "http://127.0.0.1:7391/credential/callback",
            ),
            ("[::1]:7391", 7391, "http://[::1]:7391/credential/callback"),
            // port の省略は 80 と読む（待ち受けが 80 の時だけ合う）
            ("sb.local", 80, "http://sb.local/credential/callback"),
            ("[::1]", 80, "http://[::1]/credential/callback"),
            (
                "192.168.1.203:80",
                80,
                "http://192.168.1.203:80/credential/callback",
            ),
        ] {
            assert_eq!(
                host_callback_url(host, port).as_deref(),
                Some(want),
                "{host}"
            );
        }
    }

    #[test]
    fn host_callback_url_refuses_what_it_cannot_read() {
        for host in [
            "",
            // port の省略（80）・違う port は、待ち受けた port と合わない
            "192.168.1.203",
            "192.168.1.203:3001",
            "[::1]",
            "user@192.168.1.203:3000",
            "192.168.1.203:3000/mcp",
            "192.168.1.203 :3000",
            " 192.168.1.203:3000",
            "[fe80::1%eth0]:3000",
            "[::1]x:3000",
            "[::1",
            "::1:3000",
            ":3000",
            "sb.local:",
            "sb.local:03000",
            "sb.local:+3000",
            "sb.local:65536",
            "sb_local:3000",
            "http://sb.local:3000",
        ] {
            assert_eq!(host_callback_url(host, 3000), None, "{host:?}");
        }
    }

    #[test]
    fn callback_base_url_keeps_the_prefix() {
        for (base, want) in [
            (
                "https://sb.example.com/tools",
                "https://sb.example.com/tools/credential/callback",
            ),
            (
                "https://sb.example.com/tools/",
                "https://sb.example.com/tools/credential/callback",
            ),
            (
                "https://sb.example.com",
                "https://sb.example.com/credential/callback",
            ),
            (
                "http://192.168.1.203:3000/",
                "http://192.168.1.203:3000/credential/callback",
            ),
        ] {
            assert_eq!(callback_url_from_base(base).unwrap(), want, "{base}");
        }
    }

    #[test]
    fn callback_base_url_rejects_invalid_values_without_echoing_them() {
        for base in [
            "",
            "sb.example.com",
            "/tools",
            "ftp://sb.example.com",
            "https://user:hidden@sb.example.com",
            "https://sb.example.com/?a=1",
            "https://sb.example.com/#f",
            "https://sb.example.com/a b",
            "https://",
        ] {
            let e = format!("{:#}", callback_url_from_base(base).unwrap_err());
            assert!(e.starts_with("--callback-base-url"), "{base:?}: {e}");
            assert!(!e.contains("hidden"), "{e}");
        }
    }

    #[test]
    fn cidr_parses_valid_forms() {
        let c = Cidr::parse("192.0.2.0/24").unwrap();
        assert_eq!((c.net, c.prefix), (ip("192.0.2.0"), 24));
        assert_eq!(Cidr::parse("127.0.0.1/32").unwrap().prefix, 32);
        assert_eq!(Cidr::parse("2001:db8::/32").unwrap().prefix, 32);
        assert_eq!(Cidr::parse("[::1]/128").unwrap().net, ip("::1"));
    }

    #[test]
    fn cidr_rejects_invalid_forms() {
        for s in [
            "192.0.2.0/33",
            "192.0.2.0/",
            "192.0.2.0/-1",
            "192.0.2.0/+8",
            "192.0.2.0/8x",
            "192.0.2.0/24/1",
            "192.0.2.5/24",
            "/24",
            "example.com/24",
            "2001:db8::/129",
            "2001:db8::1/32",
            "192.0.2.0/0024",
            "0.0.0.0/0",
            "192.0.2.0/00",
            "::/0",
            "[::]/0",
        ] {
            assert!(Cidr::parse(s).is_err(), "{s}");
        }
    }

    #[test]
    fn cidr_contains_only_its_range() {
        let c = Cidr::parse("192.0.2.0/24").unwrap();
        assert!(c.contains(ip("192.0.2.1")));
        assert!(c.contains(ip("192.0.2.255")));
        assert!(!c.contains(ip("192.0.3.1")));
        assert!(!c.contains(ip("127.0.0.1")));
        // IPv4 を写した IPv6 は IPv4 として比べる。他の IPv6 は入らない
        assert!(c.contains(ip("::ffff:192.0.2.9")));
        assert!(!c.contains(ip("::1")));

        let one = Cidr::parse("127.0.0.1/32").unwrap();
        assert!(one.contains(ip("127.0.0.1")));
        assert!(!one.contains(ip("127.0.0.2")));

        let v6 = Cidr::parse("2001:db8::/32").unwrap();
        assert!(v6.contains(ip("2001:db8::1")));
        assert!(!v6.contains(ip("2001:db9::1")));
        assert!(!v6.contains(ip("192.0.2.1")));
    }

    #[test]
    fn peer_check_is_off_without_cidr_and_strict_with_it() {
        assert!(peer_allowed(None, ip("203.0.113.7")));
        let c = Some(Cidr::parse("192.0.2.0/24").unwrap());
        assert!(peer_allowed(c, ip("192.0.2.10")));
        assert!(!peer_allowed(c, ip("203.0.113.7")));
        assert!(!peer_allowed(c, ip("127.0.0.1")));
    }

    #[test]
    fn bind_address_must_be_unique_in_range() {
        let c = Cidr::parse("192.0.2.0/24").unwrap();
        let addrs = [ip("127.0.0.1"), ip("192.0.2.4"), ip("::1")];
        assert_eq!(
            pick_bind(c, "192.0.2.0/24", &addrs).unwrap(),
            ip("192.0.2.4")
        );

        let none = pick_bind(c, "192.0.2.0/24", &[ip("127.0.0.1")]).unwrap_err();
        assert!(format!("{none:#}").contains("interface が無い"), "{none:#}");

        let two = [ip("192.0.2.4"), ip("192.0.2.5")];
        let many = pick_bind(c, "192.0.2.0/24", &two).unwrap_err();
        assert!(format!("{many:#}").contains("複数ある"), "{many:#}");
    }

    #[test]
    fn plain_host_keeps_old_behavior() {
        assert_eq!(
            resolve("127.0.0.1").unwrap(),
            ("127.0.0.1".to_string(), None)
        );
        assert_eq!(resolve("[::1]").unwrap(), ("::1".to_string(), None));
        assert_eq!(
            resolve("localhost").unwrap(),
            ("localhost".to_string(), None)
        );
        assert!(resolve("192.0.2.0/33").is_err());
    }

    #[test]
    fn loopback_addresses_are_listed() {
        let addrs = local_addrs().unwrap();
        assert!(addrs.contains(&ip("127.0.0.1")), "{addrs:?}");
    }
}

#[cfg(test)]
mod link_local_tests {
    use super::*;

    #[test]
    fn link_local_only_is_rejected() {
        let c = Cidr::parse("fe80::/10").unwrap();
        let e = pick_bind(c, "fe80::/10", &["fe80::1".parse().unwrap()]).unwrap_err();
        assert!(format!("{e:#}").contains("link-local"), "{e:#}");
    }
}

#[cfg(test)]
mod callback_tests {
    use super::super::registration_events::Wait;
    use super::*;

    fn waiting() -> (Events, String, Instant) {
        let ev = Events::new(Some("http://127.0.0.1:1/credential/callback".to_string()));
        let now = Instant::now();
        let state = ev.prepare_state().unwrap().unwrap();
        ev.open(
            "reg-1",
            "conn-a",
            Wait::Callback {
                state: state.clone(),
            },
            now,
        )
        .unwrap();
        (ev, state, now)
    }

    #[test]
    fn valid_state_is_accepted_once() {
        let (ev, state, now) = waiting();
        let q = format!("state={state}&code=synthetic");
        let r = callback_response(&ev, Some(&q), now);
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers()[header::REFERRER_POLICY], "no-referrer");
        // 同じ state の 2 度目は受けない
        let r = callback_response(&ev, Some(&q), now);
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn other_requests_get_the_same_rejection() {
        let (ev, state, now) = waiting();
        for q in [
            None,
            Some(String::new()),
            Some("code=synthetic".to_string()),
            Some("state=wrong-state-0000&code=synthetic".to_string()),
            Some(format!("state={state}&state={state}")),
            Some("state=%zz".to_string()),
        ] {
            let r = callback_response(&ev, q.as_deref(), now);
            assert_eq!(r.status(), StatusCode::BAD_REQUEST, "{q:?}");
        }
        // 受けなかった要求は、待ちの記録を変えない
        let q = format!("state={state}&code=synthetic");
        assert_eq!(
            callback_response(&ev, Some(&q), now).status(),
            StatusCode::OK
        );
    }

    #[test]
    fn default_events_accept_nothing() {
        let ev = Events::new(None);
        let r = callback_response(&ev, Some("state=abc&code=x"), Instant::now());
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
    }
}

#[cfg(test)]
mod form_tests {
    use super::super::registration_events::{PostForm, Wait};
    use super::*;

    fn waiting() -> (Events, Instant) {
        let ev = Events::new(Some("http://127.0.0.1:1/credential/callback".to_string()));
        let now = Instant::now();
        let state = ev.prepare_state().unwrap().unwrap();
        ev.open(
            "reg-1",
            "conn-a",
            Wait::Callback {
                state: state.clone(),
            },
            now,
        )
        .unwrap();
        (ev, now)
    }

    /// 種類を確かめられない要求（header が無い）への応答。
    fn form_response(events: &Events, id: &str, now: Instant) -> Response {
        form_page(events, id, FormRequest::Unknown, now)
    }

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (name, value) in pairs {
            h.append(*name, header::HeaderValue::from_static(value));
        }
        h
    }

    const NAV: [(&str, &str); 2] = [
        ("sec-fetch-mode", "navigate"),
        ("sec-fetch-dest", "document"),
    ];

    #[test]
    fn form_request_needs_every_navigation_mark() {
        let of = |m: &Method, p: &[(&'static str, &'static str)]| form_request(m, &headers(p));
        assert_eq!(of(&Method::GET, &NAV), FormRequest::Navigation);
        assert_eq!(of(&Method::GET, &[]), FormRequest::Unknown);
        assert_eq!(of(&Method::GET, &NAV[..1]), FormRequest::Unknown);
        assert_eq!(of(&Method::GET, &NAV[1..]), FormRequest::Unknown);
        assert_eq!(of(&Method::HEAD, &NAV), FormRequest::NotNavigation);
        assert_eq!(of(&Method::HEAD, &[]), FormRequest::NotNavigation);
        // Dest が無ければ、Mode の値に関わらず手動（Node の fetch は cors だけを付ける）
        for mode in ["cors", "no-cors", "navigate"] {
            let p = [("sec-fetch-mode", mode)];
            assert_eq!(of(&Method::GET, &p), FormRequest::Unknown, "{mode}");
        }
        // 両方在って片方でも違えば断る
        for (mode, dest) in [
            ("cors", "document"),
            ("navigate", "iframe"),
            ("cors", "empty"),
        ] {
            let p = [("sec-fetch-mode", mode), ("sec-fetch-dest", dest)];
            assert_eq!(
                of(&Method::GET, &p),
                FormRequest::NotNavigation,
                "{mode} {dest}"
            );
        }
        let p = [NAV[0], NAV[1], ("sec-fetch-mode", "cors")];
        assert_eq!(of(&Method::GET, &p), FormRequest::NotNavigation);
        for extra in [
            ("sec-purpose", "prefetch"),
            ("sec-purpose", "prefetch;prerender"),
            ("purpose", "prefetch"),
            ("sec-fetch-dest", "iframe"),
        ] {
            let p = [NAV[0], NAV[1], extra];
            assert_eq!(
                of(&Method::GET, &p),
                FormRequest::NotNavigation,
                "{extra:?}"
            );
            assert_eq!(
                of(&Method::GET, &[extra]),
                FormRequest::NotNavigation,
                "{extra:?}"
            );
        }
    }

    #[test]
    fn auto_form_page_and_manual_fallback() {
        let (ev, now) = waiting();
        let id = ev
            .attach_form_with("reg-1", "conn-a", sample(), true, now)
            .unwrap();
        assert_rejected(form_page(&ev, &id, FormRequest::NotNavigation, now));
        let r = form_page(&ev, &id, FormRequest::Navigation, now);
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers()[header::REFERRER_POLICY], "no-referrer");
        assert!(body(r).contains("<script>"));
        assert_rejected(form_page(&ev, &id, FormRequest::Navigation, now));

        let (ev, now) = waiting();
        let id = ev
            .attach_form_with("reg-1", "conn-a", sample(), true, now)
            .unwrap();
        let r = form_page(&ev, &id, FormRequest::Unknown, now);
        assert_eq!(
            r.headers()[header::CONTENT_SECURITY_POLICY],
            "default-src 'none'; form-action https://example.test"
        );
        assert_eq!(body(r), relay_form::render(&sample()).unwrap().html);
    }

    fn sample() -> PostForm {
        PostForm {
            action: "https://example.test/continue?a=1&b=2".to_string(),
            fields: vec![("token".to_string(), "a<b>&c".to_string())],
        }
    }

    fn body(resp: Response) -> String {
        let bytes = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(axum::body::to_bytes(resp.into_body(), 64 * 1024))
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn assert_rejected(r: Response) {
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            r.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers()[header::REFERRER_POLICY], "no-referrer");
        assert_eq!(
            r.headers()[header::CONTENT_SECURITY_POLICY],
            FORM_CSP_REJECTED
        );
        assert_eq!(body(r), FORM_HTML_REJECTED);
    }

    #[test]
    fn malformed_id_is_rejected_without_looking_up() {
        let (ev, now) = waiting();
        for id in ["", "ab/cd", "a.b", &"a".repeat(129)] {
            assert_rejected(form_response(&ev, id, now));
        }
    }

    #[test]
    fn unknown_id_is_rejected_with_fixed_html() {
        let (ev, now) = waiting();
        assert_rejected(form_response(&ev, "unknownid", now));
    }

    #[test]
    fn form_is_served_once_then_rejected() {
        let (ev, now) = waiting();
        let id = ev.attach_form("reg-1", "conn-a", sample(), now).unwrap();
        let r = form_response(&ev, &id, now);
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(
            r.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers()[header::REFERRER_POLICY], "no-referrer");
        assert_eq!(
            r.headers()[header::CONTENT_SECURITY_POLICY],
            "default-src 'none'; form-action https://example.test"
        );
        let html = body(r);
        assert!(html.contains("action=\"https://example.test/continue?a=1&amp;b=2\""));
        assert!(html.contains("value=\"a&lt;b&gt;&amp;c\""));
        assert!(!html.contains("<script"));
        assert_rejected(form_response(&ev, &id, now));
    }

    #[test]
    fn cancelled_registration_is_rejected() {
        let (ev, now) = waiting();
        let id = ev.attach_form("reg-1", "conn-a", sample(), now).unwrap();
        ev.cancel("reg-1", "conn-a", now);
        assert_rejected(form_response(&ev, &id, now));
    }
}

#[cfg(test)]
mod prefix_zero_tests {
    use super::*;

    #[test]
    fn prefix_zero_is_rejected_for_both_families() {
        for s in ["0.0.0.0/0", "::/0", "[::]/0"] {
            let e = Cidr::parse(s).unwrap_err();
            assert!(format!("{e:#}").contains("prefix 0"), "{s}: {e:#}");
            assert!(resolve(s).is_err(), "{s}");
        }
        // 1 は読める
        assert_eq!(Cidr::parse("128.0.0.0/1").unwrap().prefix, 1);
        assert_eq!(Cidr::parse("8000::/1").unwrap().prefix, 1);
    }
}
