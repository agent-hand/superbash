//! 登録の POST form を、利用者が押して送る中継 page の HTML にする（Issue #193）。
//!
//! 受け持つのは HTML と CSP の文字列だけ。HTTP の型・待ちの記録・id の消費・通信は持たない。
//! 根拠: `docs/specs/github-app-manifest-registration.md` 3.2・3.3。

pub const FORM_HTML_REJECTED: &str = "<!doctype html><html><head><meta charset=\"utf-8\"><title>superbash</title></head><body><p>This form link is not valid.</p></body></html>";
/// 自動で送る page の固定の script（ADR 0008）。値を持たない。最上位の画面で、prerender の途中で無い時だけ送る。
/// 欄の名前が form の method を隠しても動くよう、prototype の submit を呼ぶ。変えたら AUTO_SUBMIT_SHA256 も変える。
const AUTO_SUBMIT_SCRIPT: &str = "if(window.top===window.self&&document.prerendering!==true){document.querySelector(\"button\").disabled=true;HTMLFormElement.prototype.submit.call(document.forms[0])}";
/// 上の script の CSP の hash（sha256 の base64）。
const AUTO_SUBMIT_SHA256: &str = "cytxaE+UVJEWtKzan2hICgZ3B1+neBxFGR0aku6tBE4=";
/// 断る時の CSP。
pub const FORM_CSP_REJECTED: &str = "default-src 'none'; form-action 'none'";

pub struct Page {
    pub html: String,
    pub csp: String,
}

/// HTML の本文・属性値の両方で安全な escape（`&` `<` `>` `"` `'` を実体参照にする）。
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// `https://authority` を返す（scheme と authority は小文字にしない・path/query/fragment は捨てる）。
/// https で無い、authority が空、authority に `@`・空白・制御文字・引用符・`;`・`,` が在る時は None。
pub fn https_origin(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty()
        || authority.chars().any(|c| {
            c == '@'
                || c.is_whitespace()
                || c.is_control()
                || c == '"'
                || c == '\''
                || c == ';'
                || c == ','
        })
    {
        return None;
    }
    Some(format!("https://{authority}"))
}

/// 中継 page を作る。action が https で無い・origin を作れない時は None。
pub fn render(form: &super::registration_events::PostForm) -> Option<Page> {
    let origin = https_origin(&form.action)?;
    let mut html = String::from(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>superbash</title></head><body><p>Continue to finish registration.</p><form method=\"post\" action=\"",
    );
    html.push_str(&escape(&form.action));
    html.push_str("\">");
    for (name, value) in &form.fields {
        html.push_str("<input type=\"hidden\" name=\"");
        html.push_str(&escape(name));
        html.push_str("\" value=\"");
        html.push_str(&escape(value));
        html.push_str("\">");
    }
    html.push_str("<button type=\"submit\">Continue</button></form></body></html>");
    Some(Page {
        html,
        csp: format!("default-src 'none'; form-action {origin}"),
    })
}

/// 自動で送る中継 page。手動の page に固定の script を足し、CSP でその script だけを許す（ADR 0008）。
pub fn render_auto(form: &super::registration_events::PostForm) -> Option<Page> {
    let page = render(form)?;
    let html = page.html.strip_suffix("</body></html>")?;
    Some(Page {
        html: format!("{html}<script>{AUTO_SUBMIT_SCRIPT}</script></body></html>"),
        csp: format!(
            "{}; script-src 'sha256-{AUTO_SUBMIT_SHA256}'; frame-ancestors 'none'",
            page.csp
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::super::registration_events::PostForm;
    use super::*;

    fn page(action: &str, fields: Vec<(&str, &str)>) -> Option<Page> {
        render(&PostForm {
            action: action.to_string(),
            fields: fields
                .into_iter()
                .map(|(n, v)| (n.to_string(), v.to_string()))
                .collect(),
        })
    }

    #[test]
    fn escape_replaces_all_five_characters() {
        assert_eq!(escape("&<>\"'"), "&amp;&lt;&gt;&quot;&#39;");
    }

    #[test]
    fn attribute_values_cannot_break_out() {
        let page = page(
            "https://example.test/continue",
            vec![("x", "\"><script>alert(1)</script>'&\n")],
        )
        .unwrap();
        assert!(
            page.html
                .contains("value=\"&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;&#39;&amp;\n\"")
        );
        assert!(!page.html.contains("<script"));
        assert!(!page.html.contains("value=\"\""));
    }

    #[test]
    fn names_are_escaped() {
        let page = page("https://example.test/continue", vec![("a\"b<c", "v")]).unwrap();
        assert!(page.html.contains("name=\"a&quot;b&lt;c\""));
        assert!(!page.html.contains("name=\"a\""));
    }

    #[test]
    fn action_query_ampersand_is_escaped() {
        let page = page("https://example.test/continue?a=1&b=2", vec![]).unwrap();
        assert!(
            page.html
                .contains("action=\"https://example.test/continue?a=1&amp;b=2\"")
        );
        assert!(
            !page
                .html
                .contains("action=\"https://example.test/continue?a=1&b=2\"")
        );
    }

    #[test]
    fn csp_is_origin_only() {
        let page = page("https://Host.Example:8443/a/b?q=1#f", vec![]).unwrap();
        assert_eq!(
            page.csp,
            "default-src 'none'; form-action https://Host.Example:8443"
        );
        assert!(!page.csp.contains("/a/b"));
        assert!(!page.csp.contains('?'));
        assert!(!page.csp.contains('#'));
    }

    #[test]
    fn non_https_or_unsafe_authority_is_none() {
        assert!(page("http://example.test/continue", vec![]).is_none());
        assert!(page("https://example.test;default-src", vec![]).is_none());
        assert!(page("https://example.test evil/continue", vec![]).is_none());
        assert!(https_origin("https://user@example.test").is_none());
        assert!(https_origin("https://").is_none());
    }

    #[test]
    fn page_has_no_script_or_handlers() {
        let page = page("https://example.test/continue", vec![("n", "v")]).unwrap();
        assert!(!page.html.contains("<script"));
        assert!(!page.html.contains("onload"));
        assert!(!page.html.contains("onsubmit"));
        assert!(!page.html.contains("autofocus"));
    }

    /// sha256 の base64（試験だけで使う）。
    fn sha256_base64(s: &str) -> String {
        use sha2::{Digest, Sha256};
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for c in Sha256::digest(s.as_bytes()).chunks(3) {
            let n = (u32::from(c[0]) << 16)
                | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
                | u32::from(*c.get(2).unwrap_or(&0));
            for i in 0..4 {
                let sextet = (n >> (18 - 6 * i)) & 63;
                out.push(if i <= c.len() {
                    char::from(T[sextet as usize])
                } else {
                    '='
                });
            }
        }
        out
    }

    #[test]
    fn auto_page_is_manual_page_plus_one_hashed_script() {
        let form = PostForm {
            action: "https://example.test/continue?a=1&b=2".to_string(),
            fields: vec![(
                "x".to_string(),
                "</body></html><script>1</script>".to_string(),
            )],
        };
        let manual = render(&form).unwrap();
        let auto = render_auto(&form).unwrap();
        let script = format!("<script>{AUTO_SUBMIT_SCRIPT}</script>");
        assert_eq!(auto.html.matches("<script").count(), 1);
        assert_eq!(auto.html.replace(&script, ""), manual.html);
        assert_eq!(AUTO_SUBMIT_SHA256, sha256_base64(AUTO_SUBMIT_SCRIPT));
        assert_eq!(
            auto.csp,
            format!(
                "default-src 'none'; form-action https://example.test; script-src 'sha256-{AUTO_SUBMIT_SHA256}'; frame-ancestors 'none'"
            )
        );
    }

    #[test]
    fn empty_fields_still_have_form_and_button() {
        let page = page("https://example.test/continue", vec![]).unwrap();
        assert!(page.html.contains("<form method=\"post\""));
        assert!(
            page.html
                .contains("<button type=\"submit\">Continue</button>")
        );
        assert!(!page.html.contains("<input"));
    }
}
