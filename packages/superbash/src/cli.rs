//! CLI: `superbash [--host <HOST>] [--port <PORT>] [--sandbox] [--callback-base-url <URL>]`（docs/exec-contract.md 7 章）。
//! 起動の引数は server の運用の設定だけ。toolset は起動の引数で指定せず、接続の URL で選ぶ。

use std::ffi::OsStr;

use clap::Parser;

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

    /// 外部認可の callback URL の基点（任意。例 https://sb.example.com/tools）。指定した時は、全部の登録で
    /// <URL>/credential/callback を使う。指定が無い時は、登録開始の要求の接続先 Host から作る（通常の接続では指定不要）
    #[arg(long, value_name = "URL")]
    pub callback_base_url: Option<String>,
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
        if a == "--host" || a == "--port" || a == "--callback-base-url" {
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
    fn callback_base_url_is_optional_and_takes_one_value() {
        assert_eq!(parse(&[]).callback_base_url, None);
        let args = ["--callback-base-url", "https://sb.example.com/tools"];
        assert_eq!(
            parse(&args).callback_base_url.as_deref(),
            Some("https://sb.example.com/tools")
        );
        // 値は位置引数として数えない
        assert_eq!(removed_argument(args), None);
        assert_eq!(
            removed_argument(["--callback-base-url=https://sb.example.com"]),
            None
        );
        assert!(fails(&["--callback-base-url"]));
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
}
