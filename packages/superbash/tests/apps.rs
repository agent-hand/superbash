//! MCP Apps の登録画面（Issue #54）を、実際の superbash（HTTP）と MCP client で確かめる。
//! command は何もしないダミーで、宣言値だけを見る。認証・保存・送信は無い。

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;
use rmcp::model::{CallToolRequestParams, CallToolResult, ReadResourceRequestParams};
use serde_json::{Value, json};

const REGISTER_URI: &str = "ui://superbash/register";
const APP_MIME: &str = "text/html;profile=mcp-app";

fn toolset() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/register-tools")
}

async fn call_named(c: &Client, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

/// `resources/read` の結果（JSON の形）。error は文字列で返す。
async fn read(c: &Client, uri: &str) -> Result<Value, String> {
    c.read_resource(ReadResourceRequestParams::new(uri))
        .await
        .map(|r| serde_json::to_value(&r).unwrap())
        .map_err(|e| e.to_string())
}

async fn read_html(c: &Client, uri: &str) -> String {
    let r = read(c, uri).await.unwrap_or_else(|e| panic!("{uri}: {e}"));
    let contents = r["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1, "{uri}");
    assert_eq!(contents[0]["uri"], uri);
    assert_eq!(contents[0]["mimeType"], APP_MIME, "{uri}");
    contents[0]["text"].as_str().unwrap().to_string()
}

/// register_tool の結果から URI を取り出す（結果は URI だけ）。
async fn register_uri(c: &Client, command: &str) -> String {
    let r = call_named(c, "register_tool", json!({ "command": command })).await;
    assert!(!is_error(&r), "{command}: {}", text(&r));
    let sc = r.structured_content.clone().unwrap();
    let uri = sc["uri"].as_str().unwrap().to_string();
    // URI だけ（command の名前を別の項目で返さない）。text も同じ値
    assert_eq!(sc, json!({ "uri": uri }), "{command}");
    assert_eq!(text(&r), uri, "{command}");
    uri
}

#[tokio::test]
async fn register_screens_over_http() {
    let sb = Sandbox::new("apps-register");
    let c = start(&sb, toolset(), None).await;

    // 01: 道具は 4 つ。register_tool だけが共通 App の固定 URI を meta に持つ
    let tools = c.list_tools(None).await.expect("tools/list").tools;
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert_eq!(
        names,
        [
            "superbash-command",
            "tools_list",
            "register_tool",
            "register_submit",
            // Issue #219: 設定メニューの入口
            "open_settings"
        ]
    );
    let as_json: Vec<Value> = tools
        .iter()
        .map(|t| serde_json::to_value(t).unwrap())
        .collect();
    assert!(as_json[0].get("_meta").is_none(), "{}", as_json[0]);
    assert!(as_json[1].get("_meta").is_none(), "{}", as_json[1]);
    assert_eq!(as_json[2]["_meta"]["ui"]["resourceUri"], REGISTER_URI);
    assert_eq!(as_json[2]["inputSchema"]["required"], json!(["command"]));
    // 既存の道具の説明に command が並ぶ（既存の道具は変えない）
    let d = tools[0].description.clone().unwrap().to_string();
    assert!(d.contains("name: dummy-ready"), "{d}");
    assert!(d.contains("name: plain"), "{d}");

    // resources/list は固定 URI だけ
    let resources = serde_json::to_value(c.list_all_resources().await.unwrap()).unwrap();
    let resources = resources.as_array().unwrap();
    // Issue #219: 設定メニューの App の URI が加わる
    assert_eq!(resources.len(), 2, "{resources:?}");
    assert_eq!(resources[0]["uri"], REGISTER_URI);
    assert_eq!(resources[0]["mimeType"], APP_MIME);
    assert_eq!(resources[1]["uri"], "ui://superbash/settings");
    assert_eq!(resources[1]["mimeType"], APP_MIME);

    // 02: tools_list は宣言値どおり。URI は含めない。register の宣言の有無で絞らない
    // （仕様 docs/specs/tools-list.md の S-03・S-10・S-11。Issue #85）。
    // 順序は公開の保証では無い（S-12）ので名前順で比べる。tools_list の試験の本体は tests/tools_list.rs
    let r = call_named(&c, "tools_list", json!({})).await;
    assert!(!is_error(&r), "{}", text(&r));
    let listed = r.structured_content.clone().unwrap();
    let by_name = |mut v: Vec<Value>| {
        v.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        v
    };
    assert_eq!(
        by_name(listed["tools"].as_array().unwrap().clone()),
        by_name(vec![
            json!({ "name": "dummy-ready", "description": "何もしないダミー（利用できる宣言）。",
                    "available": true, "unavailable_reason": null }),
            json!({ "name": "dummy-blocked", "description": "何もしないダミー（利用できない宣言）。",
                    "available": false, "unavailable_reason": "ダミーの宣言: 利用できない" }),
            json!({ "name": "dummy", "description": "ダミーの群。",
                    "available": null, "unavailable_reason": null }),
            json!({ "name": "dummy nested", "description": "何もしないダミー（入れ子）。",
                    "available": true, "unavailable_reason": null }),
            json!({ "name": "plain", "description": "登録画面を宣言しないダミー。",
                    "available": null, "unavailable_reason": null }),
            json!({ "name": "receive",
                    "description": "画面の送信を受けるダミー（stdin の JSON を見て終了 code で答える）。",
                    "available": null, "unavailable_reason": null }),
        ])
    );
    assert!(!text(&r).contains("ui://"), "{}", text(&r));
    assert_eq!(serde_json::from_str::<Value>(&text(&r)).unwrap(), listed);
    let r = call_named(&c, "tools_list", json!({ "x": 1 })).await;
    assert!(is_error(&r));

    // 03: 02 で得た名前のうち、register を宣言した要素の名前を渡すと URI だけが返る。
    // command ごとに URI が変わる。tools_list は register を宣言しない要素も返す（仕様 S-03）ので、
    // 成功の対象は register を宣言した 3 件に限る。宣言しない要素（plain・dummy・receive）は
    // 下の異常の試験で拒否を確かめる
    let listed_names: Vec<String> = listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    let mut uris = Vec::new();
    for name in ["dummy-ready", "dummy-blocked", "dummy nested"] {
        assert!(
            listed_names.iter().any(|n| n == name),
            "{name} が tools_list に無い: {listed_names:?}"
        );
        uris.push(register_uri(&c, name).await);
    }
    assert_eq!(
        uris,
        [
            "ui://superbash/register?command=dummy-ready",
            "ui://superbash/register?command=dummy-blocked",
            "ui://superbash/register?command=dummy%20nested",
        ]
    );
    // 未指定・不正な名前・画面を宣言しない command・群は error
    for bad in [
        json!({}),
        json!({ "command": "" }),
        json!({ "command": 1 }),
        json!({ "command": "nope" }),
        json!({ "command": "plain" }),
        json!({ "command": "dummy" }),
        json!({ "command": "receive" }),
        json!({ "command": "dummy-ready", "extra": 1 }),
    ] {
        let r = call_named(&c, "register_tool", bad.clone()).await;
        assert!(is_error(&r), "{bad}");
        assert!(r.structured_content.is_none(), "{bad}");
    }

    // 04: 固定 URI は共通 App。03 の URI をそのまま渡すと、command の画面定義から作った HTML
    let app = read_html(&c, REGISTER_URI).await;
    assert!(app.contains("readServerResource"), "共通 App に処理が無い");
    assert!(app.contains("<div id=\"screen\" hidden></div>"));
    assert!(!app.contains("<iframe"), "共通 App に iframe がある");
    assert!(!app.contains("allow-same-origin"));
    assert!(app.contains("http-equiv=\"Content-Security-Policy\""));
    assert!(!app.contains("__SUPERBASH_"), "置き換えの印が残っている");

    let ready = read_html(&c, &uris[0]).await;
    for want in [
        "<h1 id=\"title\">dummy-ready の登録</h1>",
        "<p id=\"description\">ダミーの画面。入力しても何も起きない。</p>",
        "<label for=\"field-0\">アカウント</label>",
        "<input id=\"field-0\" name=\"account\" type=\"text\" required>",
        "<label for=\"field-1\">トークン</label>",
        "<input id=\"field-1\" name=\"token\" type=\"password\">",
        "<p class=\"hint\">ダミーの値</p>",
    ] {
        assert!(ready.contains(want), "{want} が無い:\n{ready}");
    }
    assert!(!ready.contains("field-2"), "{ready}");

    let blocked = read_html(&c, &uris[1]).await;
    for want in [
        "<h1 id=\"title\">dummy-blocked &lt;登録&gt; &amp; &quot;確認&quot;</h1>",
        "<label for=\"field-0\">&lt;b&gt;メモ&lt;/b&gt;</label>",
        "<input id=\"field-0\" name=\"note\" type=\"text\">",
    ] {
        assert!(blocked.contains(want), "{want} が無い:\n{blocked}");
    }
    assert!(!blocked.contains("field-1"), "{blocked}");
    assert!(!blocked.contains("<b>"), "{blocked}");

    let nested = read_html(&c, &uris[2]).await;

    // 06: 画面の送信（app-only の道具）。値は stdin だけで command へ届き、結果に値は出ない
    {
        let tools = serde_json::to_value(c.list_all_tools().await.unwrap()).unwrap();
        let submit = tools
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "register_submit")
            .expect("register_submit が無い");
        assert_eq!(submit["_meta"]["ui"]["visibility"], json!(["app"]));
        assert!(ready.contains("data-submit=\"1\""), "{ready}");
        assert!(!blocked.contains("data-submit"), "{blocked}");
        // 合成の値だけを使う。fixture の command は stdin の JSON を見て終了 code で答える
        let r = call_named(
            &c,
            "register_submit",
            json!({ "uri": &uris[0], "values": { "account": "synthetic-account", "token": "synthetic-token-0001" } }),
        )
        .await;
        assert!(!is_error(&r), "{}", text(&r));
        assert_eq!(
            r.structured_content.clone().unwrap(),
            json!({ "ok": true, "exit_code": 0, "timed_out": false })
        );
        assert!(!text(&r).contains("synthetic"), "{}", text(&r));
        let r = call_named(
            &c,
            "register_submit",
            json!({ "uri": &uris[0], "values": { "account": "synthetic-account", "token": "synthetic-token-0002" } }),
        )
        .await;
        assert!(is_error(&r));
        assert_eq!(
            r.structured_content.clone().unwrap(),
            json!({ "ok": false, "exit_code": 3, "timed_out": false })
        );
        assert!(!text(&r).contains("synthetic"), "{}", text(&r));
        // 引数の誤り・送信を宣言しない画面・画面に無い欄・必須の欄の欠けは error（値は返さない）
        for bad in [
            json!({}),
            json!({ "uri": &uris[0] }),
            json!({ "uri": "ui://superbash/register", "values": {} }),
            json!({ "uri": &uris[1], "values": { "note": "synthetic-note" } }),
            json!({ "uri": &uris[0], "values": { "token": "synthetic-token-0001" } }),
            json!({ "uri": &uris[0], "values": { "account": "synthetic-account", "other": "synthetic-x" } }),
            json!({ "uri": &uris[0], "values": { "account": 1 } }),
            json!({ "uri": &uris[0], "values": { "account": "synthetic-account" }, "extra": 1 }),
        ] {
            let r = call_named(&c, "register_submit", bad.clone()).await;
            assert!(is_error(&r), "{bad}");
            assert!(r.structured_content.is_none(), "{bad}");
            assert!(!text(&r).contains("synthetic"), "{}", text(&r));
        }
    }
    assert!(nested.contains("<h1 id=\"title\">dummy nested の登録</h1>"));
    assert!(!nested.contains("field-0"), "{nested}");

    // 作った画面に script は無い
    for html in [&ready, &blocked, &nested] {
        assert!(!html.contains("<script"), "{html}");
    }
    // 読む順に依らない（直前の tool call を見ない）: 逆の順でも同じ
    assert_eq!(read_html(&c, &uris[1]).await, blocked);
    assert_eq!(read_html(&c, &uris[0]).await, ready);

    // 知らない URI は error
    for bad in [
        "ui://superbash/other",
        "ui://superbash/register?command=nope",
        "ui://superbash/register?command=plain",
        "ui://superbash/register?command=dummy",
        "ui://superbash/register?command=dummy%20%20nested",
        "ui://superbash/register?command=",
        "ui://superbash/register?x=1",
        "file:///etc/passwd",
    ] {
        assert!(read(&c, bad).await.is_err(), "{bad}");
    }

    // 既存の道具は今までどおり動く（ダミーは何も出さず、終了 code 0）
    let r = call(&c, json!({ "name": "plain" })).await;
    assert!(!is_error(&r), "{}", text(&r));
}

/// 05: 共通 App の JS は、道具の結果の URI をそのまま公式の readServerResource に渡し、
/// 得た HTML を DOMParser で読み、文字と欄の属性だけを DOM API でこの文書へ作り直す。
/// HTML の文字列の挿し込み・iframe・外への送信・保存は書かない。
#[test]
fn app_js_passes_uri_through_and_builds_fields_by_dom() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("mcp-app");
    let js = fs::read_to_string(root.join("register.js")).unwrap();
    let html = fs::read_to_string(root.join("register.html")).unwrap();

    for want in [
        "new SuperbashSdkApp(",
        "app.addEventListener(\"toolresult\"",
        "app.connect()",
        "if (structured && typeof structured.uri === \"string\") return structured.uri;",
        "const uri = screenUriOf(result);",
        "await app.readServerResource({ uri })",
        "new DOMParser().parseFromString(htmlText, \"text/html\")",
        "node.textContent = text;",
        "screenEl.replaceChildren(...nodes);",
        "const missing = fields.find((field) => field.required && field.value === \"\");",
        "name: \"register_submit\",",
        // 失敗（isError・例外）でも秘密の欄は消す。他の欄は残す
        "for (const field of fields) if (ok || field.type === \"password\") field.value = \"\";",
    ] {
        assert!(js.contains(want), "register.js に {want} が無い");
    }
    // HTML の文字列を挿し込まない・iframe を使わない・外へ送らない・保存しない
    for banned in [
        "<iframe",
        "srcdoc",
        "allow-same-origin",
        "outerHTML",
        "innerHTML",
        "insertAdjacentHTML",
        "document.write",
        "fetch(",
        "XMLHttpRequest",
        "localStorage",
        "sessionStorage",
        "sendMessage",
        "allow-scripts",
        "allow-forms",
        "eval(",
    ] {
        assert!(!js.contains(banned), "register.js に {banned} がある");
        assert!(!html.contains(banned), "register.html に {banned} がある");
    }
    assert!(html.contains("<div id=\"screen\" hidden></div>"));
    assert!(html.contains(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">"
    ));
    assert!(!html.contains("<form"), "register.html に form がある");
    assert!(!html.contains("<input"), "register.html に input がある");
}
