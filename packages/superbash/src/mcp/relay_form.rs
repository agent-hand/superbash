//! 登録の POST form を、利用者が押して送る中継 page の HTML にする（Issue #193）。
//!
//! 受け持つのは HTML と CSP の文字列だけ。HTTP の型・待ちの記録・id の消費・通信は持たない。
//! 根拠: `docs/specs/github-app-manifest-registration.md` 3.2・3.3。

pub const FORM_HTML_REJECTED: &str = "<!doctype html><html><head><meta charset=\"utf-8\"><title>superbash</title></head><body><p>This form link is not valid.</p></body></html>";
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
