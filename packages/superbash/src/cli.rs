//! CLI: `superbash [--host <HOST>] [--port <PORT>] [--sandbox]`（docs/exec-contract.md 7 章）。
//! 起動の引数は server の運用の設定だけ。toolset は起動の引数で指定せず、接続の URL で選ぶ。
//!
//! `AllowCmd` と `ToolsetInput` は起動の引数ではない。toolset の取得・生成（`modes::prepare`・
//! `generate`）が使う共有の型として残す。

use std::ffi::OsStr;
use std::path::PathBuf;

use clap::Parser;

use crate::config::{Command, all_sequences, split_seq};

pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 7391;

/// toolset の選び方の案内（help と、廃止した引数の誤りの文に使う）。
pub const TOOLSET_HINT: &str = "toolset は起動の引数で指定しない。接続元が接続の設定で指定する";

#[derive(Parser, Debug)]
#[command(name = "superbash", version, about, after_help = TOOLSET_HINT)]
pub struct Cli {
    /// tool の process を sandbox の中で起こす（書き込みとネットワークだけを絞る。
    /// macOS は sandbox-exec、Linux は PATH の bwrap。仕組みが無ければ理由を出して終了する）
    #[arg(long)]
    pub sandbox: bool,

    /// 待ち受ける host（既定 127.0.0.1）。CIDR（例 192.0.2.0/24）なら、その範囲の自 host の address で待ち受け、
    /// 接続元がその範囲の要求だけを通す（prefix 0 は使えない）
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,

    /// 待ち受ける port（既定 7391。0 なら空き port）
    #[arg(long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
}

/// 廃止した option（別名・互換の受付は無い）。
pub const REMOVED_OPTIONS: [&str; 4] = [
    "--toolset-file",
    "--toolset-version",
    "--allow-cmd",
    "--only-install",
];

/// 廃止した引数（上の 4 つの option と、toolset の位置引数）が有れば、その誤りの文を返す。
/// clap の解釈の前に呼ぶ（廃止した引数は、知らない引数の誤りではなく、名前を挙げて拒む）。
/// `args` は program 名を除いた引数。
pub fn removed_argument<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    fn positional(a: &str) -> String {
        format!("toolset の位置引数（{a:?}）は廃止した。{TOOLSET_HINT}")
    }
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let a = a.as_ref().to_string_lossy().into_owned();
        if a == "--" {
            return it.next().map(|p| positional(&p.as_ref().to_string_lossy()));
        }
        let name = a.split('=').next().unwrap_or(&a);
        if REMOVED_OPTIONS.contains(&name) {
            return Some(format!("{name} は廃止した。{TOOLSET_HINT}"));
        }
        if a == "--host" || a == "--port" {
            // 値を 1 つ取る option。値は位置引数として数えない
            it.next();
            continue;
        }
        if !a.starts_with('-') || a == "-" {
            return Some(positional(&a));
        }
    }
    None
}

/// toolset の指定（取得・生成の入力。起動の引数ではない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolsetInput {
    /// 文字列の指定（新旧の記法の見分けは fetch 側の resolver が行う。文字列をそのまま持つ）
    Spec(String),
    /// local の定義 file と、その中から選ぶ version（無ければ None）
    File {
        path: PathBuf,
        version: Option<String>,
    },
}

/// 実行できる command の範囲（生成の入力。起動の引数ではない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllowCmd {
    /// toolset の全 command
    All,
    /// 指定した command だけ（空 = 無し）
    Only(Vec<String>),
}

impl AllowCmd {
    /// 名前は並びの名前（空白で区切る。前後の空白は捨て、続いた空白は 1 つの区切り）。
    pub fn parse(arg: Option<&str>) -> Self {
        match arg {
            None => AllowCmd::All,
            Some(s) => AllowCmd::Only(
                s.split(',')
                    .map(|n| split_seq(n).join(" "))
                    .filter(|n| !n.is_empty())
                    .collect(),
            ),
        }
    }

    /// 葉の並びの名前 `seq` が実行できるか。許す名前が `seq` の先頭の語の並びなら許す
    /// （群の名前ならその下の全部、葉の名前ならその葉だけ）。
    fn allows(&self, seq: &[&str]) -> bool {
        match self {
            AllowCmd::All => true,
            AllowCmd::Only(names) => names.iter().any(|n| seq.starts_with(&split_seq(n))),
        }
    }

    /// toolconfig.json の並び順のまま、実行できる要素だけの木を返す
    /// （実行できる葉を持たない群は落とす）。
    pub fn select(&self, commands: &[Command]) -> Vec<Command> {
        fn prune(a: &AllowCmd, c: &Command, path: &mut Vec<String>) -> Option<Command> {
            path.push(c.name.clone());
            let kept = if c.is_group() {
                let subs: Vec<Command> = c
                    .subcommands
                    .iter()
                    .filter_map(|s| prune(a, s, path))
                    .collect();
                (!subs.is_empty()).then(|| Command {
                    subcommands: subs,
                    ..c.clone()
                })
            } else {
                let seq: Vec<&str> = path.iter().map(String::as_str).collect();
                a.allows(&seq).then(|| c.clone())
            };
            path.pop();
            kept
        }
        commands
            .iter()
            .filter_map(|c| prune(self, c, &mut Vec::new()))
            .collect()
    }

    /// toolset に無い名前（typo の気付き用。拒絶はしない）。群・葉のどの並びの名前とも一致しない物。
    pub fn unknown_names<'a>(&'a self, commands: &[Command]) -> Vec<&'a str> {
        match self {
            AllowCmd::All => Vec::new(),
            AllowCmd::Only(names) => {
                let known = all_sequences(commands);
                names
                    .iter()
                    .filter(|n| !known.contains(n))
                    .map(String::as_str)
                    .collect()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("superbash").chain(args.iter().copied())).unwrap()
    }

    fn fails(args: &[&str]) -> bool {
        Cli::try_parse_from(std::iter::once("superbash").chain(args.iter().copied())).is_err()
    }

    #[test]
    fn no_arguments_is_the_default_server() {
        let c = parse(&[]);
        assert_eq!((c.host.as_str(), c.port), ("127.0.0.1", 7391));
        assert!(!c.sandbox);
        assert_eq!(removed_argument::<[&str; 0], &str>([]), None);
    }

    #[test]
    fn host_port_and_sandbox_options() {
        let c = parse(&["--host", "::1", "--port", "0", "--sandbox"]);
        assert_eq!((c.host.as_str(), c.port), ("::1", 0));
        assert!(c.sandbox);
        assert_eq!(
            removed_argument(["--host", "::1", "--port", "0", "--sandbox"]),
            None
        );
        assert_eq!(removed_argument(["--host=10.0.0.0/8", "--port=0"]), None);
        assert_eq!(removed_argument(["--help"]), None);
        assert_eq!(removed_argument(["--version"]), None);
    }

    #[test]
    fn removed_arguments_are_not_accepted_by_clap() {
        assert!(fails(&["t"]));
        assert!(fails(&["--only-install"]));
        assert!(fails(&["--allow-cmd", "a"]));
        assert!(fails(&["--toolset-file", "x.json"]));
        assert!(fails(&["--toolset-version", "1.0.0"]));
    }

    #[test]
    fn removed_options_are_named_in_the_error() {
        for (args, name) in [
            (&["--only-install"][..], "--only-install"),
            (&["--allow-cmd", "a,b"][..], "--allow-cmd"),
            (&["--allow-cmd=a"][..], "--allow-cmd"),
            (&["--toolset-file", "x.json"][..], "--toolset-file"),
            (&["--toolset-file=x.json"][..], "--toolset-file"),
            (&["--toolset-version", "1.0.0"][..], "--toolset-version"),
            (
                &["--port", "0", "--sandbox", "--only-install"][..],
                "--only-install",
            ),
        ] {
            let e = removed_argument(args.iter().copied()).unwrap_or_else(|| panic!("{args:?}"));
            assert!(e.starts_with(name), "{args:?}: {e}");
            assert!(
                e.contains("廃止") && e.contains("接続の設定") && !e.contains("repo="),
                "{e}"
            );
        }
    }

    #[test]
    fn positional_toolset_is_named_in_the_error() {
        for args in [
            &["owner@repo"][..],
            &["--port", "0", "./x"][..],
            &["--sandbox", "github:owner/repo"][..],
            &["--", "t"][..],
            &["-"][..],
        ] {
            let e = removed_argument(args.iter().copied()).unwrap_or_else(|| panic!("{args:?}"));
            assert!(
                e.contains("位置引数") && e.contains("廃止"),
                "{args:?}: {e}"
            );
        }
        // option の値は位置引数として数えない
        assert_eq!(removed_argument(["--host", "localhost"]), None);
    }

    const TREE: &str = r#"[
      {"name":"gh","tool":"x","spec":{"subcommand":"gh"},"subcommands":[
        {"name":"repo","subcommands":[{"name":"create","spec":{}}]},
        {"name":"release","subcommands":[{"name":"create","spec":{}},{"name":"list","spec":{}}]}]},
      {"name":"old","tool":"x","spec":{}}]"#;

    #[test]
    fn allow_group_leaf_and_unknown_names() {
        let t: Vec<Command> = serde_json::from_str(TREE).unwrap();
        let sel = |a: &str| all_sequences(&AllowCmd::parse(Some(a)).select(&t));
        // 群: その下の全部
        assert_eq!(
            sel("gh release"),
            ["gh", "gh release", "gh release create", "gh release list"]
        );
        // 葉: その葉だけ（空白は正規化）
        assert_eq!(
            sel("  gh   release  list "),
            ["gh", "gh release", "gh release list"]
        );
        // 上の要素: 下の全部
        assert_eq!(sel("gh").len(), 6);
        // 複数
        assert_eq!(
            sel("gh repo create,old"),
            ["gh", "gh repo", "gh repo create", "old"]
        );
        // 知らない名前は何も選ばず、警告の対象になる
        assert!(sel("nope,gh nope").is_empty());
        let a = AllowCmd::parse(Some("nope,gh release,gh release x,old"));
        assert_eq!(a.unknown_names(&t), ["nope", "gh release x"]);
        // 全部・無し
        assert_eq!(all_sequences(&AllowCmd::All.select(&t)).len(), 7);
        assert!(AllowCmd::parse(Some("")).select(&t).is_empty());
    }
}
