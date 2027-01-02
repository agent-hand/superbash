//! `.manifest/toolconfig.json` の読み込み（設計 3 章）。形は toolconfig.schema.json と対応する。

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const TOOLCONFIG_PATH: &str = ".manifest/toolconfig.json";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolConfig {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<serde_json::Value>,
    pub tools: BTreeMap<String, ToolDef>,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolDef {
    /// `tools/<name>/` からの相対 path の入口
    pub entry: String,
    /// `tools/<name>/` からの相対 path の module（読み込んでも走らない。`main` と `run` を export する）。
    /// ある tool は振り分けの file から呼ばれる（設計 3 章・作法 5.4）。無ければ entry を直に起動する。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// `--sandbox` の時の方針（書き込みとネットワークだけ。無ければ既定）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<SandboxDef>,
}

/// `tools.<名前>.sandbox`（設計 2 章「sandbox の中での実行」）。宛先・アドレスは持たない。
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxDef {
    /// 書き込みを許す path。`~`・`$TMPDIR`・`.` で始められる（展開は superbash）。それ以外は絶対 path
    #[serde(default)]
    pub write: Vec<String>,
    /// 外への通信を許すか（既定 false）
    #[serde(default)]
    pub network: bool,
}

/// 要素（設計 3.2）。`commands[]` の 1 つ（上の要素）か、その下の `subcommands[]` の 1 つ。
/// 同じ形で、`tool`・`category`・`version`・`spec.subcommand` は上の要素だけが持つ。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Command {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// `tools` の key（上の要素は必須。検査は validate）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// 葉は必須、群（子を持つ要素）は省ける（検査は validate）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<Spec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subcommands: Vec<Command>,
    /// 登録画面の宣言（Issue #54）。ある要素だけが `register_tool` で画面を取れる。
    /// `tools_list` は宣言の有無で絞らず、宣言の無い要素の利用可否・不可理由を null で返す（Issue #83）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register: Option<RegisterDef>,
    /// この要素の登録が返す中継 form を、自動で送ってよい宛先の origin（ADR 0008）。無い時は手で押す。
    /// `register` の中に置かない: 0.7.5 までの server は `register` の未知の key で toolset 全体を読めなくなる。
    #[serde(
        default,
        rename = "autoSubmitOrigin",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_submit_origin: Option<String>,
    /// 実行する側の宣言（credential-interface.md 5.3、P-12）。葉だけが持つ。
    #[serde(
        default,
        rename = "targetBinding",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_binding: Option<TargetBinding>,
}

/// 登録画面の宣言。利用可否と理由は宣言値で、superbash は判定しない。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterDef {
    /// 利用できるか（宣言値）
    pub available: bool,
    /// 利用できない理由（宣言値）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// 共通管理で参照する資格情報の識別子。`available` が true の時は必須で、toolset 内で重複しない（5.3）。
    #[serde(
        default,
        rename = "credentialRef",
        skip_serializing_if = "Option::is_none"
    )]
    pub credential_ref: Option<String>,
    pub screen: ScreenDef,
    /// 画面の送信の宣言。ある時だけ、画面の入力値を `register_submit` で command へ渡せる
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit: Option<SubmitDef>,
}

/// 画面の送信の宣言。入力値は 1 行の JSON にして、葉 `command` の stdin だけへ渡す（argv・env には入れない）。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitDef {
    /// 起動する葉の名前（空白で区切った並び）
    pub command: String,
    /// 葉へ渡す固定の引数（宣言値。入力値は入れない）
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub args: serde_json::Map<String, serde_json::Value>,
}

/// 実行する葉が参照する資格情報と、対象を指す実行引数（P-12）。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetBinding {
    #[serde(rename = "credentialRef")]
    pub credential_ref: String,
    /// 書かないのは、対象を持たない credential だけ（要否の印は仕様に無い。検査は空文字だけ）。
    #[serde(default, rename = "targetArg", skip_serializing_if = "Option::is_none")]
    pub target_arg: Option<String>,
}

/// 画面定義。superbash がここから HTML を作る。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenDef {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldDef>,
}

/// 画面の入力欄。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    pub name: String,
    pub label: String,
    #[serde(rename = "type", default)]
    pub ty: FieldType,
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 選択の候補（#182）。`type` が `select` の欄だけが持つ。形は追加入力の画面の `options` と同じ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<FieldOptionDef>,
}

/// 選択の候補 1 つ。`value` が送信される値、`label` が表示の文字。
/// （葉の引数の `OptionDef` とは別の型。）
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FieldOptionDef {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    #[default]
    Text,
    Password,
    /// 単一選択（#182）。複数選択は初期画面には無い。
    Select,
}

impl Command {
    /// 群（子を持つ要素）か。
    pub fn is_group(&self) -> bool {
        !self.subcommands.is_empty()
    }

    /// 上の要素の `tool`（検査済みの config では必ずある）。
    pub fn tool_name(&self) -> &str {
        self.tool.as_deref().unwrap_or_default()
    }
}

/// 並びの名前（空白で区切った並び）を語に分ける。前後の空白は捨て、続いた空白は 1 つの区切り。
pub fn split_seq(name: &str) -> Vec<&str> {
    name.split_whitespace().collect()
}

/// 並びの名前を引いた結果。
#[derive(Debug)]
pub enum Resolved<'a> {
    /// 葉。`top` は解決で実際に通った最上位の要素。
    /// `head` は argv の頭（上の要素の `spec.subcommand` と、上の要素より下の名前）
    Leaf {
        top: &'a Command,
        node: &'a Command,
        head: Vec<&'a str>,
    },
    /// 群（呼べない）
    Group(&'a Command),
    NotFound,
}

/// 上の要素の並び（`commands`）から、並びの名前の語で要素を引く。
pub fn resolve<'a>(commands: &'a [Command], words: &[&str]) -> Resolved<'a> {
    let Some((first, rest)) = words.split_first() else {
        return Resolved::NotFound;
    };
    let Some(top) = commands.iter().find(|c| c.name == *first) else {
        return Resolved::NotFound;
    };
    let mut node = top;
    let mut head: Vec<&str> = top
        .spec
        .as_ref()
        .and_then(|s| s.subcommand.as_deref())
        .into_iter()
        .collect();
    for w in rest {
        let Some(child) = node.subcommands.iter().find(|c| c.name == *w) else {
            return Resolved::NotFound;
        };
        head.push(child.name.as_str());
        node = child;
    }
    if node.is_group() {
        Resolved::Group(node)
    } else {
        Resolved::Leaf { top, node, head }
    }
}

/// 群と葉の全部の並びの名前。
pub fn all_sequences(commands: &[Command]) -> Vec<String> {
    fn walk(c: &Command, prefix: &str, out: &mut Vec<String>) {
        let name = if prefix.is_empty() {
            c.name.clone()
        } else {
            format!("{prefix} {}", c.name)
        };
        out.push(name.clone());
        for s in &c.subcommands {
            walk(s, &name, out);
        }
    }
    let mut out = Vec::new();
    for c in commands {
        walk(c, "", &mut out);
    }
    out
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Spec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subcommand: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<String>,
    #[serde(rename = "in", default, skip_serializing_if = "SpecIn::is_empty")]
    pub input: SpecIn,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<serde_json::Value>,
}

/// spec.in の形（設計 3.3 の例を基に確定）。
/// wrapper は、subcommand、options（定義の順）、positionals（定義の順）の順に argv を組む。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct SpecIn {
    #[serde(default, skip_serializing_if = "OrderedMap::is_empty")]
    pub options: OrderedMap<OptionDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub positionals: Vec<PositionalDef>,
}

/// JSON の object を、書いた順のまま持つ map（BTreeMap は辞書順になる）。
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedMap<T>(pub Vec<(String, T)>);

impl<T> Default for OrderedMap<T> {
    fn default() -> Self {
        OrderedMap(Vec::new())
    }
}

impl<T> OrderedMap<T> {
    /// 定義の順に (key, 値) を返す。
    pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for OrderedMap<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for V<T> {
            type Value = OrderedMap<T>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut m: A,
            ) -> Result<Self::Value, A::Error> {
                let mut v = Vec::new();
                while let Some(kv) = m.next_entry::<String, T>()? {
                    v.push(kv);
                }
                Ok(OrderedMap(v))
            }
        }
        d.deserialize_map(V(std::marker::PhantomData))
    }
}

/// 書いた順のまま object として書き出す（内部 manifest の生成用）。
impl<T: Serialize> Serialize for OrderedMap<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.iter().map(|(k, v)| (k, v)))
    }
}

impl SpecIn {
    pub fn is_empty(&self) -> bool {
        self.options.is_empty() && self.positionals.is_empty()
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionDef {
    pub flag: String,
    #[serde(rename = "type")]
    pub ty: ArgType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PositionalDef {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: ArgType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArgType {
    Boolean,
    String,
    Number,
}

impl ToolConfig {
    pub fn load(toolset_dir: &Path) -> Result<Self> {
        let path = toolset_dir.join(TOOLCONFIG_PATH);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("{} を読めない", path.display()))?;
        let cfg: ToolConfig = serde_json::from_str(&text)
            .with_context(|| format!("{} の形が不正", path.display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// 参照の整合と、要素の形の検査（設計 3.2）。
    /// 兄弟の名前の重複、`name` の空白、`spec.subcommand` は上の要素だけ、葉は `spec` が必須、
    /// `help`（bin の直後の予約の語）、tool の参照先。
    pub(crate) fn validate(&self) -> Result<()> {
        for (name, t) in &self.tools {
            if t.module.as_deref() == Some("") {
                bail!("tools.{name}.module が空");
            }
            if let Some(sb) = &t.sandbox {
                for p in &sb.write {
                    crate::sandbox::check_path_form(p)
                        .with_context(|| format!("tools.{name}.sandbox.write"))?;
                }
            }
        }
        check_siblings(&self.commands, "")?;
        check_credentials(&self.commands)?;
        for c in &self.commands {
            let Some(tool) = &c.tool else {
                bail!("command {} に tool が無い", c.name);
            };
            if !self.tools.contains_key(tool) {
                bail!("command {} の tool {} が tools に無い", c.name, tool);
            }
            // bin の直後の語。spec.subcommand があればそれ、無ければ 1 段目の子の名前。
            match c.spec.as_ref().and_then(|s| s.subcommand.as_deref()) {
                Some(HELP) => bail!(
                    "command {} の spec.subcommand に help は使えない（予約）",
                    c.name
                ),
                Some(_) => {}
                None => {
                    if c.subcommands.iter().any(|s| s.name == HELP) {
                        bail!(
                            "command {} の子の名前に help は使えない（bin の直後の予約）",
                            c.name
                        );
                    }
                }
            }
        }
        validate_registration(self)?;
        Ok(())
    }
}

/// bin の直後の予約の語（設計 3.4・6.9）。
const HELP: &str = "help";

/// 登録の宣言の検査（credential-interface.md 5.3、P-12）。
/// `register.credentialRef` は、書いてあれば空で無く、toolset の中で重複しない。
/// `targetBinding` は葉だけが持ち、`credentialRef`・`targetArg` は空で無い。
/// `available: true` の時の `credentialRef`・`submit` の必須は、ここでは検査しない
/// （基点の fixture に、どちらも無い `available: true` の宣言がある。登録の開始の時に断る）。
fn validate_registration(cfg: &ToolConfig) -> Result<()> {
    fn walk<'a>(nodes: &'a [Command], path: &str, refs: &mut Vec<(&'a str, String)>) -> Result<()> {
        for c in nodes {
            let here = if path.is_empty() {
                c.name.clone()
            } else {
                format!("{path} {}", c.name)
            };
            if let Some(cr) = c
                .register
                .as_ref()
                .and_then(|r| r.credential_ref.as_deref())
            {
                if cr.trim().is_empty() {
                    bail!("command {here} の register.credentialRef が空");
                }
                if let Some((_, other)) = refs.iter().find(|(x, _)| *x == cr) {
                    bail!(
                        "command {here} の register.credentialRef {cr} が command {other} と重複"
                    );
                }
                refs.push((cr, here.clone()));
            }
            if let Some(r) = &c.register {
                check_field_options(&here, &r.screen.fields)?;
            }
            if let Some(origin) = &c.auto_submit_origin {
                if c.register.is_none() {
                    bail!("command {here} は register が無いので autoSubmitOrigin を持てない");
                }
                if !is_https_origin(origin) {
                    bail!("command {here} の autoSubmitOrigin が https の origin 1 つで無い");
                }
            }
            if let Some(tb) = &c.target_binding {
                if c.is_group() {
                    bail!("command {here} は群なので targetBinding を持てない");
                }
                if tb.credential_ref.trim().is_empty() {
                    bail!("command {here} の targetBinding.credentialRef が空");
                }
                if tb
                    .target_arg
                    .as_deref()
                    .is_some_and(|a| a.trim().is_empty())
                {
                    bail!("command {here} の targetBinding.targetArg が空");
                }
            }
            walk(&c.subcommands, &here, refs)?;
        }
        Ok(())
    }
    let mut refs = Vec::new();
    walk(&cfg.commands, "", &mut refs)
}

/// `https://host` か `https://host:port` だけ（小文字。path・末尾の `/`・userinfo・wildcard は不可）。
fn is_https_origin(s: &str) -> bool {
    let Some(authority) = s.strip_prefix("https://") else {
        return false;
    };
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
        && port.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// 初期画面の欄の候補の検査（#182）。追加入力の画面（`mcp::registration` の `parse_screen`）と同じ意味:
/// `select` の欄は候補が 1 つ以上要り、`value` は重複しない。`select` で無い欄は候補を持てない。
fn check_field_options(here: &str, fields: &[FieldDef]) -> Result<()> {
    for f in fields {
        let choice = f.ty == FieldType::Select;
        if choice && f.options.is_empty() {
            bail!(
                "command {here} の register.screen.fields の {} は select なので options が要る",
                f.name
            );
        }
        if !choice && !f.options.is_empty() {
            bail!(
                "command {here} の register.screen.fields の {} は select で無いので options を持てない",
                f.name
            );
        }
        for (i, o) in f.options.iter().enumerate() {
            if f.options[..i].iter().any(|x| x.value == o.value) {
                bail!(
                    "command {here} の register.screen.fields の {} の options の value が重複",
                    f.name
                );
            }
        }
    }
    Ok(())
}

/// 資格情報の宣言（`register.credentialRef`・`targetBinding`）の形を確かめる。
fn check_credentials(commands: &[Command]) -> Result<()> {
    for c in commands {
        if let Some(r) = &c.register
            && r.credential_ref.as_deref() == Some("")
        {
            bail!("command {} の register.credentialRef が空", c.name);
        }
        if let Some(b) = &c.target_binding {
            if b.credential_ref.is_empty() {
                bail!("command {} の targetBinding.credentialRef が空", c.name);
            }
            if b.target_arg.as_deref() == Some("") {
                bail!("command {} の targetBinding.targetArg が空", c.name);
            }
            if !c.subcommands.is_empty() {
                bail!("command {} の targetBinding は葉だけに書ける", c.name);
            }
        }
        check_credentials(&c.subcommands)?;
    }
    Ok(())
}

fn check_siblings(siblings: &[Command], path: &str) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for c in siblings {
        let full = if path.is_empty() {
            c.name.clone()
        } else {
            format!("{path} {}", c.name)
        };
        if c.name.is_empty() || c.name.chars().any(char::is_whitespace) {
            bail!("name に空白を含められない（空も不可）: {full:?}");
        }
        if !seen.insert(c.name.as_str()) {
            bail!("command の名前が重複: {full}");
        }
        if !path.is_empty() && c.spec.as_ref().is_some_and(|s| s.subcommand.is_some()) {
            bail!("spec.subcommand は上の要素だけ: {full}");
        }
        if !c.is_group() && c.spec.is_none() {
            bail!("葉の要素に spec が必要: {full}");
        }
        check_siblings(&c.subcommands, &full)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<ToolConfig> {
        let cfg: ToolConfig = serde_json::from_str(json)?;
        cfg.validate()?;
        Ok(cfg)
    }

    const OK: &str = r#"{"name":"t","tools":{"x":{"entry":"main.js"}},
      "commands":[{"name":"c","tool":"x","spec":{"subcommand":"s"}}]}"#;

    #[test]
    fn minimal_config_loads() {
        let c = parse(OK).unwrap();
        assert!(
            c.commands[0]
                .spec
                .as_ref()
                .unwrap()
                .input
                .positionals
                .is_empty()
        );
    }

    #[test]
    fn options_keep_definition_order() {
        let json = OK.replace(
            r#""spec":{"subcommand":"s"}"#,
            r#""spec":{"in":{"options":{
              "zeta":{"flag":"--zeta","type":"boolean"},
              "alpha":{"flag":"--alpha","type":"string"},
              "mid":{"flag":"--mid","type":"number"}}}}"#,
        );
        let c = parse(&json).unwrap();
        let keys: Vec<&str> = c.commands[0]
            .spec
            .as_ref()
            .unwrap()
            .input
            .options
            .iter()
            .map(|(k, _)| k)
            .collect();
        assert_eq!(keys, ["zeta", "alpha", "mid"]);
    }

    #[test]
    fn auto_submit_origin_is_one_https_origin_on_register() {
        const REGISTER: &str = r#""register":{"available":true,"screen":{"title":"t"}},"#;
        let with = |register: &str, value: &str| {
            parse(&OK.replace(
                r#""tool":"x","#,
                &format!(r#""tool":"x",{register}"autoSubmitOrigin":{value},"#),
            ))
        };
        assert_eq!(parse(OK).unwrap().commands[0].auto_submit_origin, None);
        for ok in ["https://provider.example", "https://127.0.0.1:8443"] {
            let c = with(REGISTER, &format!("\"{ok}\"")).unwrap();
            assert_eq!(c.commands[0].auto_submit_origin.as_deref(), Some(ok));
        }
        for bad in [
            "",
            "*",
            "https://",
            "https://*.provider.example",
            "http://provider.example",
            "https://provider.example/",
            "https://provider.example/apps",
            "https://user@provider.example",
            "https://Provider.example",
            "https://provider.example:",
            "https://provider.example:x",
            "https://a.example https://b.example",
        ] {
            assert!(with(REGISTER, &format!("\"{bad}\"")).is_err(), "{bad}");
        }
        for bad in ["true", "1", r#"["https://provider.example"]"#] {
            assert!(with(REGISTER, bad).is_err(), "{bad}");
        }
        assert!(with("", r#""https://provider.example""#).is_err());
    }

    #[test]
    fn tool_module_is_optional() {
        assert_eq!(parse(OK).unwrap().tools["x"].module, None);
        let c = parse(&OK.replace(
            r#""entry":"main.js""#,
            r#""entry":"dist/cli.mjs","module":"dist/main.mjs""#,
        ))
        .unwrap();
        assert_eq!(c.tools["x"].module.as_deref(), Some("dist/main.mjs"));
    }

    #[test]
    fn empty_module_is_error() {
        assert!(
            parse(&OK.replace(r#""entry":"main.js""#, r#""entry":"m.js","module":"""#)).is_err()
        );
    }

    #[test]
    fn sandbox_def_loads_and_rejects_unknown_keys_and_bad_paths() {
        let with = |sb: &str| {
            parse(&OK.replace(
                r#""entry":"main.js""#,
                &format!(r#""entry":"main.js","sandbox":{sb}"#),
            ))
        };
        assert_eq!(parse(OK).unwrap().tools["x"].sandbox, None);
        let c = with(r#"{"write":["~","$TMPDIR/x","./out","/var/x"],"network":true}"#).unwrap();
        let sb = c.tools["x"].sandbox.clone().unwrap();
        assert_eq!(sb.write.len(), 4);
        assert!(sb.network);
        // 項の中が空なら write 無し・network false
        assert_eq!(
            with("{}").unwrap().tools["x"].sandbox,
            Some(SandboxDef::default())
        );
        // 宛先・アドレスなどの知らない key は持てない
        assert!(with(r#"{"hosts":["example.com"]}"#).is_err());
        // 形の合わない path（相対・~user・$HOME・空）
        for bad in ["out", "~root", "$HOME/x", "", ".hidden", "$TMPDIRX"] {
            let sb = serde_json::json!({ "write": [bad] }).to_string();
            assert!(with(&sb).is_err(), "{bad}");
        }
        assert!(with(r#"{"network":"yes"}"#).is_err());
    }

    #[test]
    fn unknown_tool_is_error() {
        assert!(parse(&OK.replace(r#""tool":"x""#, r#""tool":"y""#)).is_err());
    }

    #[test]
    fn duplicate_command_name_is_error() {
        let dup = OK.replace(r#"]}"#, r#",{"name":"c","tool":"x","spec":{}}]}"#);
        assert!(parse(&dup).is_err());
    }

    const NESTED: &str = r#"{"name":"t","tools":{"x":{"entry":"main.js"}},
      "commands":[{"name":"g","tool":"x","spec":{"subcommand":"g"},"subcommands":[
        {"name":"r","subcommands":[{"name":"c","spec":{}}]}]}]}"#;

    #[test]
    fn nested_group_without_spec_loads_and_resolves() {
        let c = parse(NESTED).unwrap();
        match resolve(&c.commands, &["g", "r", "c"]) {
            Resolved::Leaf { head, .. } => assert_eq!(head, ["g", "r", "c"]),
            r => panic!("{r:?}"),
        }
        assert!(matches!(
            resolve(&c.commands, &["g", "r"]),
            Resolved::Group(_)
        ));
        assert!(matches!(
            resolve(&c.commands, &["g", "x"]),
            Resolved::NotFound
        ));
        assert_eq!(all_sequences(&c.commands), ["g", "g r", "g r c"]);
    }

    #[test]
    fn invalid_elements_are_errors() {
        // 兄弟の重複（子の段）
        let dup = NESTED.replace(
            r#"{"name":"c","spec":{}}"#,
            r#"{"name":"c","spec":{}},{"name":"c","spec":{}}"#,
        );
        assert!(parse(&dup).is_err());
        // name に空白
        assert!(parse(&NESTED.replace(r#""name":"r""#, r#""name":"r s""#)).is_err());
        // spec.subcommand は上の要素だけ
        let sub = NESTED.replace(
            r#""name":"c","spec":{}"#,
            r#""name":"c","spec":{"subcommand":"q"}"#,
        );
        assert!(parse(&sub).is_err());
        // 葉に spec が無い
        assert!(parse(&NESTED.replace(r#","spec":{}}]}]}]}"#, r#"}]}]}]}"#)).is_err());
        // help の予約
        assert!(parse(&OK.replace(r#""subcommand":"s""#, r#""subcommand":"help""#)).is_err());
        let help_child = r#"{"name":"t","tools":{"x":{"entry":"main.js"}},
          "commands":[{"name":"g","tool":"x","subcommands":[{"name":"help","spec":{}}]}]}"#;
        assert!(parse(help_child).is_err());
    }
}

/// 初期画面の選択の欄（#182）の宣言の検査。
#[cfg(test)]
mod initial_select_182_tests {
    use super::*;
    use serde_json::{Value, json};

    fn load(field: Value) -> std::result::Result<(), String> {
        let v = json!({
            "name": "x",
            "tools": { "t": { "entry": "main.js" } },
            "commands": [{
                "name": "c",
                "tool": "t",
                "spec": { "usage": "t c" },
                "register": {
                    "available": false,
                    "screen": { "title": "T", "fields": [field] }
                }
            }]
        });
        let cfg: ToolConfig = serde_json::from_value(v).map_err(|e| e.to_string())?;
        cfg.validate().map_err(|e| e.to_string())
    }

    #[test]
    fn select_needs_unique_options_and_others_cannot_have_them() {
        let opts = json!([{ "value": "npmjs", "label": "npmjs" }, { "value": "private-registry", "label": "Private Registry" }]);
        // 通る形
        for ok in [
            json!({ "name": "k", "label": "L", "type": "select", "options": opts }),
            json!({ "name": "k", "label": "L", "type": "select", "required": true, "description": "d", "options": opts }),
            json!({ "name": "k", "label": "L" }),
            json!({ "name": "k", "label": "L", "type": "text" }),
            json!({ "name": "k", "label": "L", "type": "password" }),
        ] {
            assert_eq!(load(ok.clone()), Ok(()), "{ok}");
        }
        // 拒む形
        for bad in [
            json!({ "name": "k", "label": "L", "type": "select" }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [] }),
            json!({ "name": "k", "label": "L", "options": opts }),
            json!({ "name": "k", "label": "L", "type": "password", "options": opts }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [{ "value": "a", "label": "A" }, { "value": "a", "label": "B" }] }),
            json!({ "name": "k", "label": "L", "type": "multiselect", "options": opts }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [{ "value": "a" }] }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [{ "value": "a", "label": "A", "x": 1 }] }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [{ "value": 1, "label": "A" }] }),
            json!({ "name": "k", "label": "L", "type": "select", "options": ["a"] }),
            json!({ "name": "k", "label": "L", "type": "select", "options": "a" }),
        ] {
            assert!(load(bad.clone()).is_err(), "{bad}");
        }
    }

    /// 既存の欄（text・password）の直列化に `options` は出ない。select は同じ形で戻る。
    #[test]
    fn field_serialization_is_unchanged_for_existing_types() {
        for v in [
            json!({ "name": "k", "label": "L", "type": "text" }),
            json!({ "name": "k", "label": "L", "type": "password", "required": true }),
            json!({ "name": "k", "label": "L", "type": "select", "options": [{ "value": "a", "label": "A" }] }),
        ] {
            let f: FieldDef = serde_json::from_value(v.clone()).unwrap();
            assert_eq!(serde_json::to_value(&f).unwrap(), v);
        }
    }
}
