# superbash

toolset に定義した command だけを、MCP の道具 `superbash-command` として出す。設計は [docs/superbash-design.md](docs/superbash-design.md)。

## コンセプト

Superbash は Claude Code や Codex 等の AI エージェントが作業するときに、エージェント側の Bash 実行制約・個別の実行承認によって処理が中断・停滞する問題や、エージェントの実行ユーザーの環境に必要なクレデンシャルが用意されていない問題を解決するための仕組みである。エージェントの作業内容に応じて利用可能なコマンドを組み合わせ、定義されたコマンド群を MCP で利用できるようにする。

### エージェント側の実行制約と許可

任意の Bash コマンドを実行する手段を追加するのではなく、toolset に定義されたコマンドだけを単一の MCP tool `superbash-command` を通して呼び出す。エージェント側で必要な MCP tool の利用許可を設定でき、Superbash 側では定義済みコマンドと許可リストにより実行対象を限定できる。この分離により、利用者が許可した MCP コマンドを使う範囲で、エージェントが操作ごとに直接 Bash を呼ぶ必要がなくなり、エージェント側の Bash 実行制約・承認待ちによる作業停止に対処できている。主眼はエージェント側の制約であり、sudo や OS のファイル・プロセス権限の問題を解消することではない。OS の実行権限を無条件に拡張したり、クレデンシャルをエージェントへ渡したりすることはコンセプトではない。クレデンシャルの扱いの詳細は今後の設計で確定する（現行の暫定実装を最終仕様としない）。

### 目指す起動・接続モデル（未実装）

- npx で起動するのは Superbash の HTTP MCP server 本体。サーバー起動時には toolset の指定を受け付けない。
- toolset の指定は、Superbash を利用したいエージェントが HTTP で当該 MCP server に接続する際に行う。
- エージェントごとの利用場面に合わせて使うコマンド群を選択・組み合わせる。サーバー起動と接続ごとの toolset 選択を別の責務とする。
- toolset の指定を HTTP 接続のどのフィールドで表現するか、接続後の取得・管理・クレデンシャルの実装詳細は未確定であり、ここでは定めない。

### 責務と境界

```text
[サーバー起動] npx superbash
       │ 起動（toolset指定なし）
       ▼
  ┌─────────────────────────────────────────┐
  │ Superbash HTTP MCP server               │
  │                                         │
  │ HTTP接続境界                             │
  │    ┌─ agent A用の選択 ─┐                  │
  │    └─ agent B用の選択 ─┤                  │
  │                       ▼                  │
  │ コマンド実行境界：superbash-command         │
  │      定義・選択されたコマンドのみ → 実行     │
  │      実行結果 → 接続元へ返却                │
  └─────────────────────────────────────────┘
       ▲                         ▲
       │ HTTP接続                 │ HTTP接続
       │ toolset指定              │ toolset指定
   [agent A]                 [agent B]

  [クレデンシャルの管理・受渡し]
  責務・配置・接続方式は未確定（図では接続を定義しない）
```

| 境界 | 責務 | 責務に含めないこと |
| --- | --- | --- |
| サーバーの起動 | HTTP MCP server を起動・待受 | toolset の指定、エージェント固有のコマンド選択 |
| エージェントの接続 | 利用する toolset の指定 | server の起動・再起動、任意の Bash 実行 |
| コマンドの実行 | 定義・選択されたコマンドの実行と結果返却 | 未定義コマンドの実行、権限の無条件拡張 |
| クレデンシャル | 具体的な責務・配置は今後定義 | 現行の配置・取得方式を最終仕様として固定しない |

この図は責務の論理境界であり、プロセス構成・MCP のフィールド・個々のアクセス制御の実装方式を確定するものではない。

以下の使い方は現行 v0.5.0 の実装（サーバー起動時に toolset 指定）を説明するものであり、上記の目指す設計を実装済みとするものではない。

## 使い方（現行 v0.5.0）

```
superbash [--host <host>] [--port <port>] [--allow-cmd <cmds>] <toolset>
superbash --only-install [--allow-cmd <cmds>] <toolset>
superbash [option...] --toolset-file <path> [--toolset-version <version>]
```

MCP の mode（既定）は、Streamable HTTP の MCP server として待ち受ける（利用者の決定: stdio の口は持たない）。

- toolset は `owner@repo[@version]`（任意で `github:` を前置）でも渡せる。GitHub の repo の既定の branch にある定義 file `.superbash.json` から version を選ぶ（version は定義の選択キーで Git の ref ではない。省略時は SemVer の最大の安定版）。`--toolset-file <path>` はローカルの定義 file を使い、`--toolset-version` で version を選ぶ（`<toolset>` とは同時に使えない）。新記法で取った repo の直下に `.superbash.json` が無い時は、version を省いても誤りで止まる（旧の定義へは落とさない）。旧記法（npm の package、`github:owner/repo`、local の path、URL）はそのまま使え、`.superbash.json` の無い toolset は旧の定義 `.manifest/toolconfig.json` で動く。scope 無しの `name@latest` の形は新記法と読むので、dist-tag は `npm:name@latest` と書く。記法の見分けと定義 file の形は [docs/toolset-manifest.md](docs/toolset-manifest.md)。
- toolset を作る側: `.superbash.json` は、toolset の `package.json` の `files` に足す。足さないと npm の tarball に入らず、旧記法（npm の package・local の path など）で渡した時に `.superbash.json` が無い物として扱われ、旧の定義 `.manifest/toolconfig.json` があればそれで動く（「.superbash.json を使う」の行は出ない）。
- toolset には local の path も渡せる。相対の path は `./` か `../` か `file:` で始めて書き、起動した dir から解く。
- 既定の待ち受けは `127.0.0.1:7391`、endpoint は `/mcp`。`--host`・`--port` で変える。`--port 0` は空き port。
- 起動すると、待ち受けの address を 1 行（stdout）に出す: `superbash: listening on http://127.0.0.1:7391/mcp`
- `--allow-cmd` と `--only-install`（設計 2 章）。`--allow-cmd` の名前は並びの名前（空白で区切る）で書ける: 群の名前（`'github release'`）ならその下の全部、葉の名前（`'github release create'`）ならその葉だけ。空白を含むので shell では quote する。知らない名前は警告だけ。`--only-install` で絞れるのは tool の bin の単位まで。

client の設定（Claude Code の例）:

```json
{ "mcpServers": { "superbash": { "type": "http", "url": "http://127.0.0.1:7391/mcp", "timeout": 660000 } } }
```

#### 長い command と呼び出しの上限

- Claude Code は http の MCP の 1 回の呼び出しを、既定で 60 秒で打ち切る（進み具合の通知では延びない）。設定の `timeout`（ms）で延ばせる。上の例の `"timeout": 660000`（11 分）は、superbash の既定の command の時間の上限（10 分）より少し長い。
- 数十秒以上かかりうる command（build・publish など）は、`run_in_background: true` で呼ぶ。
- 打ち切られても、command は最後まで走る（呼び出しが切れても、command の process は止まらない）。「時間切れ」と出ても、結果は出ている事がある。公開・作成のように呼び直すと二重になる command は、呼び直す前に結果（公開されたか・作られたか）を確かめる。

### background の出力・状態を MCP で読む

修正版の `superbash-command` は、実行に加えて `action: "read_background"` を受け取る。`resources/read` や任意ファイル読み取りは使わない。

1. 起動: `{"name":"macbuild upload","args":{"listen":"127.0.0.1:0","ttl":"60"},"run_in_background":true}`
2. 返った `id` で読む: `{"action":"read_background","job_id":"<返った id>","offset":0,"max_bytes":16384}`
3. 続きは返った `next_offset` を `offset` に渡す。`state` が `running` の間は、`has_more: false` でも後から出力が増えうるので間隔を空けて再取得する。

返り値は `id`・`state`（`running` / `exited` / `failed`）・`exit_code`・`output`（stdout/stderr 混合）・`offset`・`next_offset`・`available_bytes`・`has_more`。offset は byte 単位。`max_bytes` は既定 16384、1〜65536。UTF-8 の途中で区切った場合や不正な byte は置換文字になる。

- 読めるのは、その server の稼働中に発行した job だけ。別 server・再起動前の job は対象外。既存の `output_path`・`status_path` は互換のため残すが、読み取り引数には使わない。
- `read_background` が受け取るのは `action`・`job_id`・`offset`・`max_bytes` だけ。出力は発行時に開いた file、状態はメモリ上の値から読み、後から path を差し替えても別ファイルは読まない。
- POST URL・uploadKey などの秘密が `output` に含まれることがある。必要な client だけで取得し、応答本文を会話・通常ログへ転記しない。MCP server に認証は無いので、同じ server に接続できて job_id を知る client 間を隔離する機能ではない。
- upload は ZIP 受信後も TTL まで動く。POST 成功は HTTP 201、TTL 終了後は `exit_code: 0` と終了 JSON の `received: true` で確認する。TTL で保存 ZIP も削除される。
- 古い server の `tools/list` に `action` / `job_id` が無ければ、この読み取りは未対応。toolset だけでなく core の修正版への更新と server の再起動が必要。

### command の作業 dir

`superbash-command` に作業 dir の引数は無い。http の server では、command の作業 dir は **server を起動した dir** になる。「省略時は今の dir」の command は、その dir で動く。dir が要る時は、command の引数で path を渡す（設計 4 章 3）。

### 既定の port（7391）の理由

固定の 1 つにして、client の設定に書いておけるようにした。他の道具とぶつかりにくい番号として、次を満たす物を選んだ。

- Linux・mac の一時 port の範囲（32768 以上）の外。client が外へ繋ぐ時の port と取り合わない。
- よく使われる開発用の port（3000・5173・8000・8080・8888・9229 など）ではない。

ぶつかる時は `--port` で変える。

### 安全の扱い

- 既定は `127.0.0.1` だけで待ち受ける。
- MCP の仕様が localhost の server に求める DNS rebinding の対策として、Host は loopback だけ、Origin は loopback の物だけを通す（Origin を付けない非 browser の client は通る）。違えば 403。`--host` に loopback 以外を渡した時は、その host も許可に足す。
- `--host` に CIDR（`<address>/<prefix>`。例 `--host 192.0.2.0/24`）を渡すと、その範囲に入る自 host の address 1 つで待ち受け、繋いで来た TCP の相手の address がその範囲に入る要求だけを通す（範囲の外は 403）。転送 header（`X-Forwarded-For` など）は見ない。範囲を読めない・prefix が 0（`0.0.0.0/0`・`::/0`。全部の接続元を通す範囲になる）・範囲に入る address を持つ interface が無い・複数ある・link-local（`fe80::/10`）の address だけの時は、待ち受けずに誤りで終了する。Host と Origin の確かめは、選んだ address に対して今のとおり行う。
- 認証は無い（仕様に無い）。待ち受けられる範囲 = 使える範囲なので、`--host` を広げる時は注意する。

## 常駐（macOS の launchd）

user agent として常駐させる雛形が [contrib/launchd/io.example.superbash.plist](contrib/launchd/io.example.superbash.plist)。root は使わない。

1. 雛形を写し、placeholder を書き換える: `npx`・`node` の path、port、toolset、log の置き場（`/path/to/...`、`@scope/toolset@1.0.0`、`7391`）。Label も自分の物にしてよい。
2. `~/Library/LaunchAgents/<Label>.plist` に置く。
3. 読み込む: `launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/<Label>.plist`
4. 外す: `launchctl bootout gui/$(id -u) ~/Library/LaunchAgents/<Label>.plist`

作業 dir（plist の `WorkingDirectory`）: launchd が server を起動する dir になり、そのまま command の作業 dir になる。雛形では `/path/to/workdir` を placeholder にしてある。command を動かしたい dir（例: 作業の repo を置いた dir）に書き換える。省略すると launchd の既定（`/`）になり、「省略時は今の dir」の command は `/` で動くので、既定の作業 dir を決めたいなら必ず指定する。

（古い書き方では `launchctl load <plist>` と `launchctl unload <plist>`。）起動したかは log の address の 1 行で分かる。

## サブコマンド（0.2.0 から）

command は `subcommands`（同じ形の要素の配列。入れ子は何段でも）を持てる。作法は [docs/toolset-convention.md](docs/toolset-convention.md)、読む形は設計 3 章。

- 呼ぶ時の `name` は、空白で区切った並び（例 `github release create`）。呼べるのは葉だけで、群を呼ぶと子の名前の一覧が誤りで返る。`args` は呼ぶ葉の `spec.in` だけで読む。
- wrapper の argv は、bin の後に `spec.subcommand`（上の要素にあれば）と、上の要素より下の名前の並び、options、`--`、positionals の順。`-` で始まる positional も 1 引数のまま届く（command は `--` を受ける事）。
- 道具の説明は木の形。葉は `name`・`description`・`usage`・`in` を全部、`out` は `stdout.format` と終了 code の意味だけ。
- `subcommands` の無い今の形の toolset は、そのまま動く（ただし positional の前に `--` が入る）。
- 新しい形の toolset は superbash 0.2.0 以上で使う（0.1.2 は `spec` の無い群を「形が不正」で止め、`spec` のある群の `subcommands` は黙って捨てる）。

## busybox 化（0.3.0 から）

tool は、実行の入口（`entry`）に加えて、読み込んでも走らない module を出せる。manifest の `tools.<名前>.module`（`tools/<名前>/` からの相対 path。例 `dist/main.mjs`）に書く。module は `main`（citty の command）と `run(rawArgs: string[]): Promise<number>`（使い方の誤りは 2、その他の誤りは 1 の終了 code）を export する。

- superbash は生成した package に振り分けの file（`dispatch/run.mjs`）を置き、module のある tool の bin をそこへ向ける。link の名前（`--only-install`）か、第 1 引数（MCP の mode の wrapper が tool の名前を最初に渡す）で tool を選び、`run` の返す数を終了 code にする。
- MCP の mode は今のとおり子の process を起こす（時間切れ・出力の扱いは変わらない）。
- `module` の無い tool は、今のまま入口を直に起動する（互換）。
- 決めた方式は [docs/toolset-convention.md](docs/toolset-convention.md) の 5.4。

## sandbox（0.4.0 から）

`superbash --sandbox <toolset>`（MCP の mode だけ）で、tool の process を sandbox の中で起こす。絞るのは書き込みとネットワークだけで、読み取りは絞らない。既定は無し（今のとおり）。

- 仕組み: macOS は `/usr/bin/sandbox-exec`（superbash が profile を生成）、Linux は PATH の `bwrap`（bubblewrap。例 `apt install bubblewrap`）。仕組みが無い・使えない時は、起動の時に理由を出して終了する。
- 方針は manifest の `tools.<名前>.sandbox`:

```json
"tools": {
  "build-cli": {
    "entry": "main.js",
    "sandbox": { "write": ["~/.cache/build", "$TMPDIR", "./out"], "network": false }
  }
}
```

  - `write`: 書き込みを許す path。`~`・`$TMPDIR`・`.`（superbash の作業 dir）で始められ、展開は superbash が行う。それ以外は絶対 path。
  - `network`: 外への通信を許すか（既定 false）。宛先・アドレスは書けない。
  - 項が無い tool: network false、write は superbash の置き場（生成した package・background の出力）と一時の dir だけ。項がある tool の write は書いた物だけ。
  - Linux は PATH の絶対 path の要素だけから `bwrap` を探す（空・相対の要素は捨てる）。`HOME`・`TMPDIR` が空・相対 path なら、起動の時に理由を出して終了する（絶対 path にする）。bwrap には `--new-session` を付け、tool を端末から切り離す。
  - 在る write の path だけが bind される。`write` に在るのに存在しない path があれば、起動の時に stderr へ警告を 1 行ずつ出す（止めない）。
- 注意（絞る範囲の限り）:
  - unix socket（`docker.sock` など）は、`network: false` でも絞らない。絞るのは書き込みとネットワーク（通信）で、socket の file に繋ぐ事は止めない。
  - `write` に `~` を入れた tool は、home の外にしか書き込みの制限が効かない（home の下は全部書ける）。
  - project（作業 dir）が home の外にある時は、`write` にその path（例 `.`）を足す必要がある。
- `--only-install` とは一緒に使えない。
- 方式の詳細は [docs/superbash-design.md](docs/superbash-design.md) の 2 章。

## 登録画面（MCP Apps の基盤。Issue #54）

`superbash-command` に加えて、道具 `tools_list`（`register` を宣言した command の名前・概要・利用可否・不可理由。宣言値のまま）と `register_tool`（command 名を渡すと画面の URI `ui://superbash/register?command=...` だけを返す）を出す。`resources/read` は、固定 URI `ui://superbash/register` に共通 App を、`register_tool` が返した URI にその command の画面定義から作った HTML を返す。認証・入力の送信・保存はしない。Host での表示は未確認。詳細は [docs/superbash-design.md](docs/superbash-design.md) の 6 章。

## test

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

test は空き port で起動し、起動の 1 行から address を読む。
