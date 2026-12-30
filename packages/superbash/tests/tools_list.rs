//! MCP の道具 `tools_list` の独立テスト（Issue #85）。
//!
//! 仕様: `docs/specs/tools-list.md`（承認済みの commit `46f4fbe67485e087fd8dc168f4809caee29391fe`）。
//! 試験名の `t01`〜`t14` は仕様 7 章の T-01〜T-14、`s13` は S-13（道具の説明文）に対応する。
//!
//! - 合成 manifest は `tests/fixtures/tools-list-tools`（register あり・なしの葉、群とその子）。
//! - 回帰（T-10・T-13）は既存の `tests/fixtures/register-tools`。
//! - 順序は公開の保証では無い（S-12）ので、合成 manifest の一覧は名前で引いて比べる。
//! - command の実行・認証の判定・資格情報は見ない。command が起動されない事は、
//!   fixture の tool が残す痕跡（`$HOME/tools-list-started/`）が無い事で確かめる。

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use common::*;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::{Map, Value, json};

const KEYS: [&str; 4] = ["name", "description", "available", "unavailable_reason"];
/// fixture の tool（mark-cli）が起動のたびに file を置く dir（`$HOME` の下）
const STARTED_DIR: &str = "tools-list-started";

fn fixture_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn mixed() -> PathBuf {
    fixture_dir("tools-list-tools")
}

fn register_tools() -> PathBuf {
    fixture_dir("register-tools")
}

fn entry(
    name: &str,
    description: Option<&str>,
    available: Option<bool>,
    reason: Option<&str>,
) -> Value {
    json!({
        "name": name,
        "description": description,
        "available": available,
        "unavailable_reason": reason,
    })
}

/// 合成 manifest（tools-list-tools）が定義する全要素と、宣言値から決まる 4 項目。
fn expected_mixed() -> Vec<Value> {
    vec![
        entry("leaf-ready", Some("利用できる宣言の葉。"), Some(true), None),
        entry(
            "leaf-blocked",
            Some("利用できない宣言の葉。"),
            Some(false),
            Some("合成の宣言: 利用できない"),
        ),
        entry("leaf-plain", Some("register を宣言しない葉。"), None, None),
        // description を省いた、register ありの群
        entry("grp-reg", None, Some(true), None),
        entry(
            "grp-reg child-blocked",
            Some("register ありの群の子（利用できない宣言）。"),
            Some(false),
            Some("合成の宣言: 子は利用できない"),
        ),
        entry(
            "grp-reg child-plain",
            Some("register ありの群の子（register なし）。"),
            None,
            None,
        ),
        entry("grp-plain", Some("register を宣言しない群。"), None, None),
        entry(
            "grp-plain child-ready",
            Some("register なしの群の子（利用できる宣言）。"),
            Some(true),
            None,
        ),
        entry(
            "grp-plain child-plain",
            Some("register なしの群の子（register なし）。"),
            None,
            None,
        ),
        entry(
            "grp-plain sub",
            Some("register なしの群の下の群。"),
            None,
            None,
        ),
        entry(
            "grp-plain sub deep",
            Some("3 段目の葉（register なし）。"),
            None,
            None,
        ),
    ]
}

/// 合成 manifest で register を宣言しない要素（葉・群・群の子）。
const UNREGISTERED: [&str; 6] = [
    "leaf-plain",
    "grp-reg child-plain",
    "grp-plain",
    "grp-plain child-plain",
    "grp-plain sub",
    "grp-plain sub deep",
];

async fn open(tag: &str, dir: PathBuf) -> (Sandbox, Client) {
    let sb = Sandbox::new(&format!("tools-list-{tag}"));
    let c = start(&sb, dir, None).await;
    (sb, c)
}

async fn tools_list(c: &Client, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new("tools_list").with_arguments(m))
        .await
        .expect("tools/call")
}

/// error で無い結果の `structuredContent.tools`。
fn entries(r: &CallToolResult) -> Vec<Value> {
    assert!(!is_error(r), "{}", text(r));
    let sc = r
        .structured_content
        .clone()
        .expect("structuredContent が無い");
    sc["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("tools が配列で無い: {sc}"))
        .clone()
}

fn names(es: &[Value]) -> Vec<String> {
    es.iter()
        .map(|e| {
            e["name"]
                .as_str()
                .unwrap_or_else(|| panic!("name が string で無い: {e}"))
                .to_string()
        })
        .collect()
}

/// その name の要素が、ちょうど 1 回だけ出ている。
fn one<'a>(es: &'a [Value], name: &str) -> &'a Value {
    let found: Vec<&Value> = es.iter().filter(|e| e["name"] == name).collect();
    assert_eq!(
        found.len(),
        1,
        "{name:?} は 1 回だけ出るはずが {} 回: {:?}",
        found.len(),
        names(es)
    );
    found[0]
}

/// fixture の tool（mark-cli）が起動された回数（痕跡の file の数）。
fn started(sb: &Sandbox) -> usize {
    std::fs::read_dir(sb.root.join("home").join(STARTED_DIR))
        .map(|d| d.count())
        .unwrap_or(0)
}

/// T-01（S-01・S-07）: 引数 `{}` で error で無く、`structuredContent` は `tools` の配列を持つ object。
#[tokio::test]
async fn t01_empty_arguments_return_tools_array() {
    let (_sb, c) = open("t01", mixed()).await;
    let r = tools_list(&c, json!({})).await;
    assert!(!is_error(&r), "{}", text(&r));
    let sc = r.structured_content.clone().expect("structuredContent");
    let top = sc.as_object().expect("structuredContent は object");
    assert_eq!(top.keys().collect::<Vec<_>>(), ["tools"], "{sc}");
    assert!(sc["tools"].is_array(), "{sc}");
    c.cancel().await.unwrap();
}

/// T-02（S-03）: register なしの葉が一覧にある。
#[tokio::test]
async fn t02_leaf_without_register_is_listed() {
    let (_sb, c) = open("t02", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    assert!(
        names(&es).iter().any(|n| n == "leaf-plain"),
        "register なしの葉 leaf-plain が無い: {:?}",
        names(&es)
    );
    c.cancel().await.unwrap();
}

/// T-03（S-03・S-08）: register ありの 2 つの葉が一覧にあり、4 項目が宣言値と一致。
#[tokio::test]
async fn t03_registered_leaves_keep_declared_values() {
    let (_sb, c) = open("t03", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    assert_eq!(
        one(&es, "leaf-ready"),
        &json!({ "name": "leaf-ready", "description": "利用できる宣言の葉。",
                 "available": true, "unavailable_reason": null })
    );
    assert_eq!(
        one(&es, "leaf-blocked"),
        &json!({ "name": "leaf-blocked", "description": "利用できない宣言の葉。",
                 "available": false, "unavailable_reason": "合成の宣言: 利用できない" })
    );
    c.cancel().await.unwrap();
}

/// T-04（S-09）: 同じ name が 2 回出ない。合成 manifest の対象の要素が欠けない。
#[tokio::test]
async fn t04_no_duplicate_and_nothing_missing() {
    let (_sb, c) = open("t04", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    let got = names(&es);
    let got_set: BTreeSet<&str> = got.iter().map(String::as_str).collect();
    assert_eq!(got_set.len(), got.len(), "name が重複している: {got:?}");
    let want = expected_mixed();
    let want_names = names(&want);
    let want_set: BTreeSet<&str> = want_names.iter().map(String::as_str).collect();
    let missing: Vec<&&str> = want_set.difference(&got_set).collect();
    assert!(
        missing.is_empty(),
        "欠けている要素: {missing:?}（返却: {got:?}）"
    );
    // manifest が定義する要素を各 1 回（S-11）。定義に無い name も出ない
    assert_eq!(got_set, want_set);
    c.cancel().await.unwrap();
}

/// T-05（S-04・S-10）: 全ての要素の key は 4 つだけ。
#[tokio::test]
async fn t05_every_entry_has_exactly_four_keys() {
    let (_sb, c) = open("t05", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    // register あり・なしの両方が対象に入っている事（空振りの防止）
    for n in ["leaf-ready", "leaf-plain"] {
        one(&es, n);
    }
    let want: BTreeSet<&str> = KEYS.into_iter().collect();
    for e in &es {
        let o = e
            .as_object()
            .unwrap_or_else(|| panic!("要素が object で無い: {e}"));
        let got: BTreeSet<&str> = o.keys().map(String::as_str).collect();
        assert_eq!(got, want, "{e}");
    }
    c.cancel().await.unwrap();
}

/// T-06（S-05）: 返却の text に `ui://` を含まない。
#[tokio::test]
async fn t06_result_has_no_ui_uri() {
    let (_sb, c) = open("t06", mixed()).await;
    let r = tools_list(&c, json!({})).await;
    assert!(!is_error(&r), "{}", text(&r));
    assert!(!text(&r).contains("ui://"), "{}", text(&r));
    let sc = r.structured_content.clone().expect("structuredContent");
    assert!(!sc.to_string().contains("ui://"), "{sc}");
    c.cancel().await.unwrap();
}

/// T-07（S-07）: `content` の text を JSON として読んだ値が `structuredContent` と一致。
#[tokio::test]
async fn t07_text_is_the_same_json_as_structured_content() {
    let (_sb, c) = open("t07", mixed()).await;
    let r = tools_list(&c, json!({})).await;
    assert!(!is_error(&r), "{}", text(&r));
    let sc = r.structured_content.clone().expect("structuredContent");
    let parsed: Value = serde_json::from_str(&text(&r))
        .unwrap_or_else(|e| panic!("text が JSON で無い: {e}: {}", text(&r)));
    assert_eq!(parsed, sc);
    c.cancel().await.unwrap();
}

/// T-08（S-03・S-06）: 利用できない宣言の要素も一覧に出る。command は起動されない。
#[tokio::test]
async fn t08_blocked_entries_are_listed_and_no_command_starts() {
    let (sb, c) = open("t08", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    assert_eq!(one(&es, "leaf-blocked")["available"], false);
    assert_eq!(one(&es, "grp-reg child-blocked")["available"], false);
    assert_eq!(started(&sb), 0, "tools_list で command が起動された");

    // 痕跡で起動を検出できる事の確かめ: 実際に command を呼ぶと痕跡が残る。
    // （tools_list の仕様の確認では無い。上の「0 件」が空振りで無い事を示す）
    let r = call(&c, json!({ "name": "leaf-plain" })).await;
    assert!(!is_error(&r), "{}", text(&r));
    assert_eq!(started(&sb), 1, "command を呼んでも痕跡が残らない");
    c.cancel().await.unwrap();
}

/// T-09（S-02）: 引数 `{"x":1}` は error。一覧を返さない。
#[tokio::test]
async fn t09_any_argument_is_an_error() {
    let (_sb, c) = open("t09", mixed()).await;
    let r = tools_list(&c, json!({ "x": 1 })).await;
    assert!(is_error(&r), "{}", text(&r));
    assert!(
        r.structured_content
            .as_ref()
            .and_then(|v| v.get("tools"))
            .is_none(),
        "error なのに一覧を返した: {:?}",
        r.structured_content
    );
    c.cancel().await.unwrap();
}

/// T-10（S-08）回帰: 既存の fixture register-tools の 3 要素が、現行と同じ値で含まれる。
#[tokio::test]
async fn t10_register_tools_entries_keep_current_values() {
    let (_sb, c) = open("t10", register_tools()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    assert_eq!(
        one(&es, "dummy-ready"),
        &json!({ "name": "dummy-ready", "description": "何もしないダミー（利用できる宣言）。",
                 "available": true, "unavailable_reason": null })
    );
    assert_eq!(
        one(&es, "dummy-blocked"),
        &json!({ "name": "dummy-blocked", "description": "何もしないダミー（利用できない宣言）。",
                 "available": false, "unavailable_reason": "ダミーの宣言: 利用できない" })
    );
    assert_eq!(
        one(&es, "dummy nested"),
        &json!({ "name": "dummy nested", "description": "何もしないダミー（入れ子）。",
                 "available": true, "unavailable_reason": null })
    );
    c.cancel().await.unwrap();
}

/// T-11（S-10）: register なしの要素は 4 つの key を全て持ち、`available` と
/// `unavailable_reason` が両方 null（key の欠落でも、true・false でも無い）。
/// register ありの要素の boolean・null は宣言値のまま。
#[tokio::test]
async fn t11_unregistered_entries_have_null_availability() {
    let (_sb, c) = open("t11", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    for n in UNREGISTERED {
        let e = one(&es, n);
        let o = e.as_object().expect("要素は object");
        for k in KEYS {
            assert!(o.contains_key(k), "{n}: key {k} が無い: {e}");
        }
        assert_eq!(o.get("available"), Some(&Value::Null), "{e}");
        assert_eq!(o.get("unavailable_reason"), Some(&Value::Null), "{e}");
    }
    // 全要素（register ありの葉・群・群の子を含む）の 4 項目が宣言値どおり
    for want in expected_mixed() {
        let n = want["name"].as_str().unwrap();
        assert_eq!(one(&es, n), &want);
    }
    c.cancel().await.unwrap();
}

/// T-12（S-11）: 群とその子が、register の有無に関わらず、それぞれ 1 回ずつ出る。
/// 子の name は親から子までの名前を空白 1 つでつないだ並び。command は起動されない。
#[tokio::test]
async fn t12_groups_and_children_are_listed_once_with_joined_names() {
    let (sb, c) = open("t12", mixed()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    for n in [
        // register ありの群と、その子（register あり・なし）
        "grp-reg",
        "grp-reg child-blocked",
        "grp-reg child-plain",
        // register なしの群と、その子（register あり・なし）、群の下の群、3 段目の葉
        "grp-plain",
        "grp-plain child-ready",
        "grp-plain child-plain",
        "grp-plain sub",
        "grp-plain sub deep",
    ] {
        one(&es, n);
    }
    // 子だけの名前（親を付けない形）では出ない
    for n in [
        "child-blocked",
        "child-plain",
        "child-ready",
        "sub",
        "deep",
        "sub deep",
    ] {
        assert!(
            !names(&es).iter().any(|x| x == n),
            "親からの並びで無い name {n:?} がある: {:?}",
            names(&es)
        );
    }
    assert_eq!(started(&sb), 0, "tools_list で command が起動された");
    c.cancel().await.unwrap();
}

/// T-13（S-12）回帰: 既存の fixture register-tools の register ありの要素どうしの相対順が、
/// 現行（dummy-ready → dummy-blocked → dummy nested）と同じ。順序の新しい公開の保証としては扱わない。
#[tokio::test]
async fn t13_register_tools_relative_order_is_unchanged() {
    let (_sb, c) = open("t13", register_tools()).await;
    let es = entries(&tools_list(&c, json!({})).await);
    let ns = names(&es);
    let pos = |n: &str| {
        ns.iter()
            .position(|x| x == n)
            .unwrap_or_else(|| panic!("{n} が無い: {ns:?}"))
    };
    assert!(pos("dummy-ready") < pos("dummy-blocked"), "{ns:?}");
    assert!(pos("dummy-blocked") < pos("dummy nested"), "{ns:?}");
    c.cancel().await.unwrap();
}

/// T-14（S-14）: command が 1 つも無い時は、error で無く `{"tools":[]}`。
/// server の経路は command が 1 つも無い toolset を準備できない（`prepare_sources` が拒む）ので、
/// server が `tools_list` の呼び出しで使う公開関数を、空の command の並びで直接呼ぶ。
#[test]
fn t14_no_commands_return_empty_array() {
    let none: Vec<superbash::config::Command> = Vec::new();
    let r = superbash::mcp::apps::call_tools_list(&none, &Map::new());
    assert!(!is_error(&r), "{}", text(&r));
    assert_eq!(
        r.structured_content.clone().expect("structuredContent"),
        json!({ "tools": [] })
    );
    assert_eq!(
        serde_json::from_str::<Value>(&text(&r)).unwrap(),
        json!({ "tools": [] })
    );
}

/// S-13・S-01: 標準 request `tools/list` が返す `tools_list` の説明文は
/// 「manifest のコマンド一覧を返す」。登録できるかどうかは説明しない。入力は引数なしの object。
#[tokio::test]
async fn s13_description_says_manifest_command_list() {
    let (_sb, c) = open("s13", mixed()).await;
    let tools = c.list_tools(None).await.expect("tools/list").tools;
    let t = tools
        .iter()
        .find(|t| t.name.as_ref() == "tools_list")
        .expect("tools/list に tools_list が無い");
    let d = t.description.clone().expect("description").to_string();
    // 仕様書（S-13）と Sam の判断（J4）で空白の有無が違うので、空白は無視して比べる
    let squeezed: String = d.chars().filter(|ch| !ch.is_whitespace()).collect();
    assert!(
        squeezed.contains("manifestのコマンド一覧を返す"),
        "説明文に「manifest のコマンド一覧を返す」が無い: {d}"
    );
    for banned in ["登録", "register_tool"] {
        assert!(
            !d.contains(banned),
            "説明文が登録について述べている（{banned}）: {d}"
        );
    }
    // S-01: 入力は引数なしの object
    assert_eq!(t.input_schema.get("type"), Some(&json!("object")));
    assert!(
        t.input_schema
            .get("properties")
            .and_then(Value::as_object)
            .is_none_or(|m| m.is_empty()),
        "{:?}",
        t.input_schema
    );
    c.cancel().await.unwrap();
}
