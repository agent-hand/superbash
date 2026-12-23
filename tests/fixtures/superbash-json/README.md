# superbash-json fixture（`.superbash.json`）

索引は `cases.json`。正例は 22 件（`valid`）、異常例は 80 件（`invalid`）。
期待値は `expected/<正例名>@<選ばれる version の記載値>.json`（`{toolconfig, shas}`）。

## 正例（valid/）

| ファイル | 狙い | 選択 → 選ばれる版 |
|---|---|---|
| example-tools.json / example-tools-notool.json | 既存 example-tools の変換（2 tool）。前者は command に `tool` あり、後者は省略 | 省略 → 1.2.0 |
| nested-tools.json / nested-tools-notool.json | 3 段入れ子、spec.subcommand 無しの群 | 省略 → 1.0.0 |
| sandbox-tools.json / sandbox-tools-notool.json | sandbox 3 種（無し・network false・network true）。**commands の連結順が変わる** | 省略 → 0.1.0 |
| box-tools.json / box-tools-notool.json | module あり・無し | 省略 → 0.1.0 |
| multi-version.json | 0.1.0 / 0.1.1（40 桁 sha）/ 0.2.0 / 0.3.0-rc.1（40 桁 sha）/ v0.1.2 / nightly | 省略 → 0.2.0、`v0.2.0` → 0.2.0、`0.1.0` → 0.1.0、`v0.1.1` → 0.1.1（v 無し記載に当たる）、`0.1.1` → 0.1.1、`0.1.2` → v0.1.2（v 付き記載に当たる）、`v0.1.2` → v0.1.2、`0.3.0-rc.1` → 0.3.0-rc.1、`nightly` → nightly |
| prerelease-only.json | prerelease のみ 4 件（build metadata 付き含む） | 省略 → 0.2.0-rc.2+build.7、`0.2.0-rc.1` → 0.2.0-rc.1 |
| minimal.json | 最小 | 省略 → 0.1.0 |
| sha-upper.json | 大文字 40 桁の sha（期待値の shas は小文字） | 省略 → 0.1.0 |
| tool-name-odd.json | tool の name が `-lead`・`.hidden`（path の 1 要素なら可） | 省略 → 0.1.0 |

期待値は同じ記載値なら共有（例: `multi-version@0.1.1.json` は 2 件の case から参照）。
`*-notool.json` の期待値は `tool` を補った結果で、`*-tools.json` の期待値と内容が同じ（ファイル名は別。`example-tools-notool@1.2.0.json` など）。

## 異常例（invalid/ と正例 + select）

| code | 件数 | 内容 |
|---|---|---|
| parse | 13 | JSON でない（`parse-not-json`、構文検査の対象外）、最上位が object、要素が非 object、version/toolset/name/entry/commands 欠損、toolset が名前付き object、network・sha・module の型違い |
| unknown-field | 4 | version 要素に name、tool に extra / version、sandbox に read |
| empty-manifest | 1 | `[]` |
| empty-toolset | 1 | toolset が `[]` |
| empty-commands | 1 | commands が `[]` |
| invalid-version | 2 | 空文字、空白入り |
| duplicate-version | 6 | `0.1.1`+`v0.1.1`（順序違いも）、完全重複、非 SemVer 重複、重複していない版を select しても不正、build metadata だけが違う 2 版を省略で選ぶ |
| version-not-found | 6 | 9.9.9、v0.9.0、0.3.0（rc.1 のみ有る）、Nightly（大文字）、vnightly（nightly に当たらない）、minimal に nightly |
| no-default-version | 2 | SemVer の版が無く省略 |
| invalid-tool-name | 7 | 空白、`superbash-run`、空、`/`、`\`、`.`、`..` |
| duplicate-tool | 1 | 同 version 内で name 重複 |
| invalid-path | 8 | entry: 空・絶対・先頭 `..`・途中 `..`・末尾 `..`、module: 空・絶対・`..` |
| invalid-sandbox | 4 | 相対 path、空文字、`$HOME/`、2 件目だけ不正 |
| invalid-sha | 12 | 39/41/63/64/65 桁、大文字 64、短縮、branch 名、tag 名、空、非 16 進（g）、選ばれない版（0.1.0）の不正 |
| tool-mismatch | 2 | 存在しない tool 名、別 tool の名前 |
| duplicate-command | 3 | tool をまたぐ重複、同 tool 内重複、兄弟重複 |
| invalid-command | 5 | name 空白・空、上/下の葉に spec 無し、下の要素に spec.subcommand |
| reserved-help | 2 | 上の要素の spec.subcommand が help、subcommand 無しの上の要素の直下の子が help |

## 既存 toolconfig からの対応表

| 既存 | `.superbash.json` |
|---|---|
| 最上位 name | 出力しない（外から渡す toolset 名。cases.json の `name`） |
| description / owner | version 要素へそのまま |
| package.json の version | version 要素の `version` |
| `tools.<key>` | `toolset[]` の要素（`name: <key>`、entry / module / sandbox はそのまま） |
| `commands[]` | `tool` が指す tool の `commands[]` へ。元の相対順を保つ |
| command.tool | 書く版と省略する版の両方。正規化で必ず補う |
| sha | 既存に無い。変換 fixture では使わない |

順序: example / nested / box は連結順が元と同じ。**sandbox-tools は変わる**（元は `default-env`（sbx-default）が末尾だが、変換後は sbx-default の `default-write`, `default-connect`, `default-env` の後に sbx-net-off、sbx-net-on が続く）。期待値は toolset の並び → tool の commands の並びで連結した順。tools（object）の key 順は toolset の並びと同じ。

## 未確定・気付いた点

- 選ばれない版の不正（`unselected-version-invalid-sha`）は「ファイル全体を検査する」前提で invalid にした。
- `invalid-command-lower-subcommand` は、群にも spec.subcommand がある上の要素の下に spec.subcommand 付きの子を置いた。群側の spec の形は別原因にならないようにした。
- sha の値は形のみの検査で、実在確認はしない前提。
- `0.2.0-rc.2+build.7` のように build metadata 付き版が選ばれる時、期待値ファイル名に `+` を含む。ファイルシステム上は問題ないが URL 化する場合は注意。
- `version-not-found` で `0.3.0` が `0.3.0-rc.1` に当たらない扱いは、SemVer 比較（prerelease は別の版）による。
- `vnightly` は `nightly` に当たらない（v を外すのは残りが SemVer の時だけ。契約 3.1、Sam 2026-12-23 決定）。
- 親が定める code の判定順（複数の規則に当たる時）は、各 invalid が 1 原因なので試験していない。
- `parse-not-json.json` は意図的に JSON でない。
