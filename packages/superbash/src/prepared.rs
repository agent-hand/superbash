//! 接続単位の toolset 実行の共通の型（`docs/exec-contract.md`。親 #34 が固定する）。
//!
//! 準備（#36）が [`PreparedToolset`] を返し、実行（#35）と接続（#38）がそれを受け取る。
//! ここに無い項目を各実装で足さない。

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Result, bail};

use crate::config::{Command, ToolConfig};
use crate::fetch::parse_spec;
use crate::toolset_spec::ToolsetSpec;

/// 接続 URL の query の名前（契約 1 章）。query はこの 1 つだけ。
pub const REPO_QUERY: &str = "repo";

/// 接続 URL の `repo` が指す利用側 repo（root に `.superbash.json` を持つ）。取得先は GitHub だけ。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ToolsetRef {
    pub owner: String,
    pub repo: String,
    /// 定義の選択キー（Git の ref ではない）。無ければ省略の規則で選ぶ
    pub version: Option<String>,
}

impl ToolsetRef {
    /// `repo` の値を読む。受けるのは新記法（`owner@repo[@version]`、任意で `github:` を前置）だけ。
    /// 旧記法（npm の package・URL・local の path・`github:owner/repo`）は誤り（旧へ落とさない）。
    pub fn parse(value: &str) -> Result<Self> {
        if value.is_empty() {
            bail!("{REPO_QUERY} が空");
        }
        match parse_spec(value)? {
            ToolsetSpec::GitHub {
                owner,
                repo,
                version,
            } => Ok(ToolsetRef {
                owner,
                repo,
                version,
            }),
            ToolsetSpec::Legacy(_) => bail!(
                "{REPO_QUERY} は owner@repo[@version] の形だけを受ける（旧記法は使えない）: {value}"
            ),
        }
    }
}

/// 準備済みの toolset（契約 4.1）。返した後に `package_root` の下を書き換えない。
pub struct PreparedToolset {
    /// 同一性の key（契約 3.3）。同じ key は同じ `package_root`
    pub key: String,
    /// 不変の実行 dir の絶対 path（生成した package と、導入済みの依存）
    pub package_root: PathBuf,
    /// Node.js の実行 file の絶対 path
    pub node: PathBuf,
    /// `package_root` の下の wrapper（`run.js`）の絶対 path
    pub wrapper: PathBuf,
    /// 選んだ定義（実行できる command の全部と、tool ごとの sandbox の定義）
    pub config: ToolConfig,
}

impl PreparedToolset {
    /// 実行できる command（定義の並び順。`--allow-cmd` は廃止なので全部）。
    pub fn commands(&self) -> &[Command] {
        &self.config.commands
    }
}

/// 準備の入口（#36 が実装する。#38 は試験用の実装で fixture を作る）。
///
/// 取得・依存の導入を含む block する処理。async の中からは block 用の thread で呼ぶ。
/// 同じ key の準備は同時に 1 つ（契約 4.3）。失敗は覚えない（契約 4.4）。
pub trait Prepare: Send + Sync + 'static {
    fn prepare(&self, target: &ToolsetRef) -> Result<Arc<PreparedToolset>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(owner: &str, repo: &str, version: Option<&str>) -> ToolsetRef {
        ToolsetRef {
            owner: owner.into(),
            repo: repo.into(),
            version: version.map(Into::into),
        }
    }

    #[test]
    fn accepts_new_notation_only() {
        assert_eq!(
            ToolsetRef::parse("acme@tools").unwrap(),
            r("acme", "tools", None)
        );
        assert_eq!(
            ToolsetRef::parse("acme@tools@0.1.1").unwrap(),
            r("acme", "tools", Some("0.1.1"))
        );
        assert_eq!(
            ToolsetRef::parse("github:acme@tools").unwrap(),
            r("acme", "tools", None)
        );
    }

    #[test]
    fn rejects_legacy_and_empty() {
        for v in [
            "",
            "github:acme/tools",
            "acme/tools",
            "@scope/pkg",
            "tools",
            "./local",
            "/abs/path",
            "https://example.com/x.tgz",
            "npm:tools@latest",
        ] {
            assert!(ToolsetRef::parse(v).is_err(), "受けてはいけない: {v:?}");
        }
    }
}
