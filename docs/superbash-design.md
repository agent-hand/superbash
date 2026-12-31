# superbash 設計（素案）

2026-11-21。設計の素案のみ（code・repo はまだ無い）。推測で書いた所は「推測」と書く。利用者が決めていない事を書く時は「提案（利用者未承認）」と明記する。決まっていない事は 11 章の未決に論点だけ書く（今は無い）。

> **現行との差（2026-12-26。#34）**: この文書は最初の素案の記録で、次の記述は現行の実装と違う。現行の正本は `docs/exec-contract.md`。
> - 廃止した物: `<toolset>` の位置引数、`--allow-cmd`、`--only-install`（install の mode と `npm link`）、`--toolset-file`、`--toolset-version`。指定すると起動の時に誤りで終わる（契約 7 章）。
> - toolset の指定: 起動の引数ではなく、接続 URL の `/mcp?repo=owner@repo[@version]` で request ごとに選ぶ（契約 1・2 章）。利用側 repo の `.superbash.json` の参照から、供給側の `.manifest/toolconfig.json` と本体を解く（契約 3 章）。
> - 取得と生成: `npm pack <toolset>` での取得と、生成した package を tarball にする工程は無い。key の実行 dir を置く（契約 4 章）。実行できる command は定義の全部。
> - 実行: npx を経ず、`<node> <wrapper> <name> <args の JSON>` を直に起動する（契約 5 章）。
> - 振り分けの file は第 1 引数の tool の名前だけで選ぶ（link の名前では選ばない）。
> - 3 章（定義の形式）・4 章（実行の規則）・6 章（道具の見せ方）・sandbox の節は、上と関わらない所は今も有効。3.5 の実測は当時の記録。

参考にした物:
- 考え方「任意のシェル文字列を受けず、許した操作だけを道具にする」
- Claude Code の plugin の `marketplace.json`（公開の docs は今回の環境から取れなかった。手元にある公式の marketplace の repo の実物で形を確かめた）

---

## 1. 目的と範囲

### 目的

- shell の操作を、任意の文字列ではなく、toolset に定義した command だけの MCP の道具として出す。どの host でも使える汎用の物にする。
- Rust のネイティブの実装。npx で起動する（npm に OS・CPU ごとの build を載せる）。
- 実行できる command は、toolset の定義の file（`.manifest/toolconfig.json`。marketplace.json に似た位置づけ）で決める。定義の全 command が対象（素案の `--allow-cmd` での絞りは #34 で廃止した）。
- （素案の記録。#34 で廃止）同じ toolset の command を、名前で打てる普通の command としても入れる（`--only-install`）。今は MCP の道具としてだけ出す。

### やらない事

- Claude Code の組み込みの Bash を塞ぐかどうか（範囲外。触れない）。
- 任意の command 文字列・shell の構文を受ける事。
- toolset の command として host の command（`git` など）を直接実行する事。実行するのは、準備済みの実行 dir の wrapper（Node.js で直に起動する）だけ（素案では「実行は npx だけ」）。superbash 自身は、取得に host の git、依存の導入に host の npm を使う。
- 鍵の受け渡しと、新しい認可の追加。非公開の repo は、server を動かす利用者の Git の既存の資格で届く物だけを取る（届かなければ準備の失敗。契約 1 章）。registry からは取らない（素案では「非公開の registry と repo には対応しない」）。
- Windows と、Linux の musl。対象は mac と Linux（glibc）。

---

## 2. 全体の形

### 前提

> 現行との差（#34）: toolset は起動の時に渡さない。接続 URL の `repo` が利用側 repo を指し、その `.superbash.json` の参照（`name`・`source`・`path`）から供給側の repo を git で取る。registry の package・URL・local の path は指定できない。実行は npx を経ず、手元で生成した実行 dir の wrapper を Node.js で直に起動する（契約 1・3・5 章）。下の 1・2 項目は素案の記録。3 項目は今も有効。

- superbash に toolset（git の repo か registry の package）を渡すのは、**取って解決するためだけ**。
- npx での実行は常に、**手元で生成した package** に対して行う。registry の toolset を npx で直接呼ばない。
- toolset は command のセットの管理物で、実行の話は持たない。toolset の名前に `@scope` を付けてよい。

### 起動と mode

**現行（#34）**:

```
superbash [--sandbox] [--host <host>] [--port <port>]
```

- mode は MCP server の 1 つだけ。toolset は起動の時に渡さず、接続 URL の `/mcp?repo=owner@repo[@version]` で request ごとに選ぶ（`repo` の無い接続は拒む）。

> 現行との差（#34）: 位置引数 `<toolset>`・`--allow-cmd`・install の mode は廃止した。今は `superbash [--sandbox] [--host <host>] [--port <port>]` だけで、toolset は接続 URL で選ぶ（契約 1・7 章）。下は素案の記録。待ち受け（`--host`・`--port`・Host と Origin の検査）の記述は今も有効。

#### 素案の記録（旧の起動と mode。現行ではない）

```
superbash [option...] <toolset>
```

- `<toolset>` は位置引数で 1 つだけ。
- mode:

| mode | 書き方 | 動作 |
|---|---|---|
| MCP（既定） | `superbash <toolset> [--allow-cmd …] [--sandbox] [--host <host>] [--port <port>]` | Streamable HTTP の MCP server として待ち受け（既定 `127.0.0.1:7391`、endpoint は `/mcp`）、道具 `superbash-command` を出す |
| install | `superbash --only-install <toolset> [--allow-cmd …]` | 生成した package を superbash の置き場に置き、`npm link` で入れる（command を名前で打てるように）。MCP は起動しない |

- MCP の mode の待ち受け（利用者の決定: stdio の口は持たず、Streamable HTTP にする）:
  - `--host`（既定 `127.0.0.1`）・`--port`（既定 `7391`。`0` なら空き port）で待ち受ける。endpoint の path は `/mcp`。
  - 起動したら、待ち受けの address を 1 行（stdout）に出す: `superbash: listening on http://<host>:<port>/mcp`。
  - MCP の仕様（Streamable HTTP）が localhost の server に求める DNS rebinding の対策として、Host は loopback だけ、Origin は loopback の物だけを通す（Origin が無い非 browser の client は通る）。仕様に無い認証は足さない。
  - 既定の port 7391 は、Linux・mac の一時 port の範囲（32768 以上）の外で、よく使われる開発用の port（3000・5173・8000・8080・8888・9229 など）とぶつからない番号として選んだ。
- `--allow-cmd`（MCP の mode と install の mode の両方。install の mode では「入れる command」になる）:

| 指定 | 実行できる command |
|---|---|
| 指定無し | toolset の全 command |
| `--allow-cmd 'cmdA,cmdB'` | `cmdA` と `cmdB` だけ。名前は並びの名前（3.4）で、群の名前ならその下の全部、葉の名前ならその葉だけ（例 `--allow-cmd 'github release,gitea repo create'`）。知らない名前は警告だけ。install の mode で絞れるのは tool の bin の単位まで |
| `--allow-cmd ''` | 無し（MCP の mode では実行できる command 無しで起動する。将来の、道具を呼ぶ時の許可の処理に対応させるため。install の mode では入れる command 無し） |

### 流れ（MCP の mode）

**現行（#34）の経路は 1 本**:

```
MCP client
   │ Streamable HTTP（JSON-RPC、POST /mcp?repo=owner@repo[@version]）
   ▼
superbash [--sandbox] [--host <host>] [--port <port>]
   1. 利用側 repo の取得: repo の既定の branch を host の git で取り、root の .superbash.json を読んで version を選ぶ
   2. 参照の解決: 選んだ version の toolset の参照（name・source・path）から供給側の repo を git で取り、.manifest/toolconfig.json を読む
   3. 実行 dir の準備: key の実行 dir に package を組み、依存を npm で入れる（tarball は作らない）
   4. 道具の公開: 道具 superbash-command(name, args) を出す
   5. 実行: <node> <wrapper> <name> <args の JSON> を直に起動（npx を経ない）→ wrapper が args を spec.in の規則で引数に組み立てて起動 → 結果を返す
```

> 現行との差（#34）: 1〜3 と 5 は置き換えた（接続 URL の `repo` から解く・tarball を作らない・npx を経ない。契約 1〜5 章）。下は素案の記録。

#### 素案の記録（旧の流れ。現行ではない）

```
MCP client（Claude Code の session）
   │ Streamable HTTP（JSON-RPC、POST /mcp）
   ▼
superbash <toolset> [--allow-cmd …]
   1. toolset の取得: <toolset> を npm に渡して取らせる（repo か package かの見分けも npm に任せる）
   2. 定義の読み込み: 取った toolset の .manifest/toolconfig.json を読む
   3. package の生成: 実行できる command の分だけ bin を並べた package.json と、MCP の mode 用の wrapper を組み立て、npm pack で tarball にする
   4. 道具の公開: 道具 superbash-command(name, args) を 1 つ出す
   5. 実行: 呼ばれたら npx で生成した package の wrapper を起動 → wrapper が args（JSON）を spec.in の規則で command の普通の引数に組み立てて起動 → 結果を返す
```

### toolset の取得

> 現行との差（#34）: `npm pack <toolset>` での取得は廃止した。現行は host の git で、利用側 repo と `source` の repo の既定の branch を取り（`git fetch --depth=1` と `git archive`。`packages/superbash/src/fetch.rs`）、実際に取った commit の SHA を生成した package に記録する（契約 3 章・3.3）。版の指定（`owner@repo@version`）は `.superbash.json` の version の選択キーで、Git の ref ではない。下は素案の記録。

- superbash は host の `npm` を shell を通さずに起動し、`npm pack <toolset> --json` で toolset の tarball を取る。repo か registry の package かの見分けは npm に任せる（superbash は見分けの規則を持たない）。
- 取った物は npm の cache に入る。superbash は自前の toolset の cache を持たない。
- 版: registry の package は、位置引数の `<name>@<版>` で書き手が指定できる（MCP の設定の json に書く）。repo は既定の branch を使う。
- 返り値の JSON に、解決した `name`・`version`・`filename` が入る（この Mac の npm 11.19.1 で `--json` の項目を確かめた。3.5）。

### package の生成

> 現行との差（#34）: `npm pack` で tarball にする工程と only-install は廃止した。組む中身（`package.json`・`tools/<name>/`・`.manifest/toolconfig.json`・wrapper・振り分けの file）は今も同じで、key の実行 dir に置く（契約 4 章）。

- superbash の置き場（生成した package を置く dir。今は `<npm の cache>/_superbash/` の下の、key ごとの実行 dir）に、次を組み立てる:
  - `package.json`: `name`・`version`・`bin`（実行できる command が使う `tools/<name>` ごとに `"<name>": "tools/<name>/<入口>"`、と MCP の mode 用の wrapper の bin）・`dependencies`（toolset の `package.json` から写す）。
  - `tools/<name>/`: 取った toolset から写す。
  - `.manifest/toolconfig.json`: 写す（wrapper が spec を読むため）。
  - wrapper: MCP の mode 用。command 名と args（JSON）を受け、`toolconfig.json` の `spec.in` の規則で command の普通の引数に組み立て、command を起動する。
  - 振り分けの file（`dispatch/run.mjs`。版 0.3.0 の busybox 化）: `tools.<name>.module` のある tool が 1 つでもある時だけ置く。そのような tool の `bin` はこの file を向く。第 1 引数（wrapper が tool の名前を最初に渡す）で tool を選び（素案の「呼ばれた link の名前で選ぶ」は only-install と共に廃止した）、module の `run(rawArgs)` が返す数を終了 code にする。module の無い tool は今のとおり入口を直に起動する。決めた方式は docs/toolset-convention.md の 5.4。
- （素案の記録。今はしない）`npm pack` で tarball にし、npx にはこの tarball の path を渡す（tarball を渡すと npm は `_npx` の下に展開した写しを作る。名前@版の指定では、registry に無い package は引けない。3.5）。
- command は普通の CLI のまま。MCP のための作法（JSON の引数）は wrapper だけが持つ。

### 実行

> 現行との差（#34）: npx は経ない。`<node> <wrapper> <name> <args の JSON>` を直に起動する（契約 5 章）。wrapper の中の動きは今も同じ。

- 呼ばれた道具の `name` と `args` を wrapper に渡す: `<node> <wrapper（run.js）の path> <name> <args の JSON>`。superbash はこれを shell・npx・npm を通さずに起動する（素案では `npx --yes --package=<生成した tarball の path> -- <wrapper の bin> <name> <args の JSON>`）。
- wrapper は並びの名前で葉を引き、`spec.in` の規則で argv の配列を組み（4 章）、command の bin を shell を通さずに起動する。module のある tool は、振り分けの file を `<tool の名前> <argv>` で起動する（子の process を起こす点は同じ。同じ process では実行しない）。
- 上限・background の扱いは 4 章。

### only-install の mode

> 現行との差（#34）: **廃止した（#34。契約 7 章）。** 下は素案の記録。

- 生成した package（wrapper は入れない。利用者の決定: wrapper は MCP の mode だけ）を superbash の置き場に置き、その dir で `npm link` する。npm の global の prefix の `bin/` に command の名前の link ができ、`lib/node_modules/` に生成した dir への link ができる（3.5 の実測）。
- 打ち方は 2 つ（利用者の決定）:
  - `cmdA 引数`（npm の global の bin が PATH にある時）
  - `npx cmdA 引数`
- `npx <名前> cmdA` の形は持たない（振り分け役の bin は作らない）。
- 入れる command の範囲は `--allow-cmd` の規則のとおり（指定無し = 全部、一覧 = その command だけ、`''` = 入れる command 無し）。
- 置き場の生成した dir を消すと link が切れる（3.5 の実測）。

### 将来の狙い（busybox 化・sandbox）

利用者が「今の案」として示した、superbash に一括で手当てさせる理由:

1. **busybox 化**: superbash が command を用意する工程で、command 群を busybox のような 1 つの多機能の実行 file にまとめる。（0.3.0 で、まとめる先を「1 つの実行 file」ではなく「1 つの振り分けの file」に決めて実装した。docs/toolset-convention.md の 5.4。single executable application は作らない。）
2. **sandbox の中での実行**: superbash が、sandbox の中で実行する command 群を組み立てる。（0.4.0 で実装した。次の「sandbox の中での実行」。）

どちらも、toolset の取得から command の用意までを superbash が 1 か所で持つ事でできる。

### sandbox の中での実行（0.4.0。利用者の決定）

- **S1 起動の option**: `--sandbox`。既定は無しで、今の振る舞いは変わらない。（決定の時は「MCP の mode だけ。`--only-install` は対象外」としていた。`--only-install` は #34 で廃止し、指定すると名前を挙げて拒む。）
- **S2 仕組み**: macOS は `/usr/bin/sandbox-exec` に、生成した profile（SBPL）を `-p` で渡す。Linux は PATH の `bwrap`（bubblewrap）に引数を渡す。どちらも引数の配列で組み、shell を通さない。`--sandbox` を指定して仕組みが無い時、または仕組みがあっても使えない時（user namespace が許されない等）は、起動の時に（待ち受ける前に）理由を出して終了する。
- **S3 絞る範囲**: 書き込みとネットワークだけ。読み取りは絞らない。
  - Linux: `--ro-bind / /`、`--dev /dev`、`--proc /proc`、write の path を `--bind`（在る path だけ）、network false なら `--unshare-net`、`--die-with-parent`。
  - macOS: `(allow default)`、`(deny file-write*)` の後に write の path の `subpath` と `/dev/null` などだけを許す。network false なら `(deny network*)`（unix socket だけ許す）。path は symlink を解決した実体で書く（`/tmp` → `/private/tmp`）。
  - 0.4.1 での補い: Linux は PATH の絶対 path の要素だけから bwrap を探す（空・相対の要素は捨てる）。bwrap に `--new-session` を足す（端末から切り離す）。`HOME`・`TMPDIR` が空・相対 path の時は、path の展開に使わず、`--sandbox` の起動の時に理由を出して終了する。write の path（展開した物）が存在しなければ、起動の時に stderr へ警告を 1 行ずつ出す（止めない）。
  - 範囲の限り（S3 の範囲は書き込みとネットワークだけ）: unix socket（`docker.sock` など）は `network: false` でも絞らない。write に `~` を入れた tool は、home の外にしか書き込みの制限が効かない。project が home の外にある時は、write に足す必要がある。
- **S4 方針（manifest）**: `tools.<名前>.sandbox = { "write": [path...], "network": true|false }`。宛先・アドレスは書かない（知らない key は読み込みで誤り）。
  - path は `~`（home）・`$TMPDIR`・`.`（superbash の作業 dir）で始められる。展開は superbash が行う。それ以外は絶対 path で、相対 path と `..` は誤り。
  - 項が無い tool の既定は network false、write は superbash の置き場（生成した package の dir・background の出力の dir）と一時の dir（`$TMPDIR`・`/tmp`・`/var/tmp`）だけ。
  - 項がある tool の write は、書いた物だけ（置き場と一時の dir は自動では足さない）。network の既定は false。
  - 方針は tool の単位。command の名前から tool を引いて、その tool の方針を使う。
- **S5 実行**: 組んだ「前に置く引数の列」（prefix）を、環境変数 `SUPERBASH_SANDBOX`（JSON の文字列の配列）で wrapper に渡す。wrapper は、tool の process（entry、または振り分けの file）を `prefix + program + argv` で起こす。wrapper 自体は sandbox の外（決定の時は npx も外に置いた。今は npx を経ない）。時間切れ・出力・background の扱いは変えない。prefix が読めない時は、sandbox 無しで起こさず止まる。`SUPERBASH_SANDBOX` は tool には渡さない。

---

## 3. toolset と定義の形式

toolset の作法（サブコマンド・道具ごとの dir・citty・busybox の土台。決定の理由と別の案）は docs/toolset-convention.md。この章はその作法のうち superbash が読む形を書く（版 0.2.0 から）。

### 3.1 toolset の構造

```
<toolset>/
  package.json             name・version など。bin は並べない（正本は toolconfig.json）
  .manifest/
    toolconfig.json        定義（正本）
  tools/
    <name>/                各 command の code（1 つの CLI = 1 つの dir）
      <入口>               toolconfig.json の tools.<name>.entry が指す file
```

- toolset は publish して運用する（npm の運用の話）。repo の名前で指す事もできる（その時は既定の branch）。
- `package.json` の例:

```json
{
  "name": "@example/tools",
  "version": "1.2.0",
  "files": [".manifest/", "tools/"]
}
```

- `files` に `.manifest/` を入れれば tarball に入る事は確かめた（3.5）。

### 3.2 marketplace.json との対応

手元の公式の marketplace の repo の形（実物で確認）: repo の中に `.claude-plugin/marketplace.json` があり、plugin の code は同じ repo の `plugins/<name>/` などに置く。最上位は `$schema`・`name`・`description`・`owner`・`plugins`、各 plugin は `name`・`description`・`author`・`category`・`homepage`・`source`（相対 path の `"./plugins/<name>"` か外の取り先）。

| marketplace | superbash の toolset |
|---|---|
| `.claude-plugin/marketplace.json` | `.manifest/toolconfig.json` |
| `plugins/<name>/` | `tools/<name>/` |
| `$schema` / `name` / `description` / `owner` | 同じ |
| `plugins[]` | `commands[]` |
| `plugins[].name` | `commands[].name`（上の要素の名前。並びの名前の先頭。道具の `name` に使う。素案では `--allow-cmd` にも使った） |
| `plugins[].description` / `category` | 同じ |
| `plugins[].source` | `commands[].tool`（`tools/<name>` の `<name>`）と `tools.<name>.entry`（入口） |
| （無し） | `commands[].version`・`commands[].spec`（`subcommand`・`usage`・`in`・`out`）・`commands[].subcommands`（サブコマンド。下の要素の配列） |

### 3.3 例（`.manifest/toolconfig.json`）

`spec.in` の書き方（wrapper が引数を組み立てる規則）の具体の形は実装で決める（下は例）。

```json
{
  "$schema": "https://<superbash の schema の置き場>/toolconfig.schema.json",
  "name": "example-tools",
  "description": "project の確認に使う command",
  "owner": { "name": "example" },
  "tools": {
    "lint-cli": { "entry": "main.js" }
  },
  "commands": [
    {
      "name": "lint",
      "description": "TypeScript の lint を走らせる。path を指定すると、その下だけ。",
      "category": "check",
      "tool": "lint-cli",
      "version": "2.4.0",
      "spec": {
        "subcommand": "check",
        "usage": "lint-cli check [--fix] [<target>]",
        "in": {
          "options": {
            "fix": { "flag": "--fix", "type": "boolean", "description": "直せる物を直す" }
          },
          "positionals": [
            { "name": "target", "type": "string", "description": "対象の dir。省略時は cwd", "optional": true }
          ]
        },
        "out": {
          "stdout": { "format": "text", "description": "見つけた問題を 1 行 1 件" },
          "stderr": "進捗と error",
          "exitCodes": { "0": "問題なし", "1": "問題あり", "2": "使い方の誤り" }
        }
      }
    }
  ]
}
```

`superbash-command(name="lint", args={"fix": true, "target": "src"})` で呼ばれた時、wrapper が組み立てて起動する argv:

```
lint-cli check --fix src
```

サブコマンドを持つ例（github → release → create の 3 段。全文は docs/toolset-convention.md の 3.4）:

```json
{
  "tools": { "publish": { "entry": "dist/cli.mjs" } },
  "commands": [
    {
      "name": "github",
      "description": "GitHub の repo と release を作る",
      "tool": "publish",
      "spec": { "subcommand": "github" },
      "subcommands": [
        {
          "name": "release",
          "description": "release の操作",
          "subcommands": [
            {
              "name": "create",
              "description": "release を作る",
              "spec": {
                "usage": "publish github release create [--title <title>] [--draft] <repo> <tag>",
                "in": {
                  "options": {
                    "title": { "flag": "--title", "type": "string" },
                    "draft": { "flag": "--draft", "type": "boolean" }
                  },
                  "positionals": [
                    { "name": "repo", "type": "string" },
                    { "name": "tag", "type": "string" }
                  ]
                }
              }
            }
          ]
        }
      ]
    }
  ]
}
```

`superbash-command(name="github release create", args={"title": "v1.0.0", "draft": true, "repo": "example/app", "tag": "v1.0.0"})` で呼ばれた時の argv:

```
publish github release create --title v1.0.0 --draft -- example/app v1.0.0
```

### 3.4 項目

- `tools.<name>.entry`: `tools/<name>/` からの相対 path の入口（package.json に bin を並べないので、ここが入口の正本）。
- `tools.<name>.module`（省ける。0.3.0 から）: `tools/<name>/` からの相対 path の module。読み込んでも走らず、`main`（citty の command）と `run(rawArgs: string[]): Promise<number>` を export する。あれば `bin` と wrapper は振り分けの file（`dispatch/run.mjs`）を通る。
- 要素: `commands[]` の 1 つ（上の要素）か、その下の `subcommands[]` の 1 つ。同じ形の要素の配列を入れ子に何段でも持てる。子を持つ要素を群、持たない要素を葉と呼ぶ。
- `commands[].name`: 上の要素の名前。サブコマンドの `name` はその要素の名前（argv の語にもなる）。
- `commands[].tool`: `tools` の key（上の要素だけ。下の要素は上の要素の tool）。
- `commands[].version`: その command の版。書き手が指定する（上の要素だけ）。
- `subcommands`: 子の要素の配列（上の要素・下の要素のどちらにも持てる）。
- `spec`（葉は必須、群は省ける）:

| 項目 | 意味 |
|---|---|
| `subcommand` | bin の直後に付ける語（上の要素だけ。下の要素の `spec` には書けない） |
| `usage` | 1 行の使い方 |
| `in` | 入力の定義。wrapper はこの規則で args（JSON）を command の普通の引数に組み立てる（形は 3.3 の提案）。args は呼ぶ葉の `in` だけで読む（群の `in` は子を呼ぶ時には使わない） |
| `out` | 出力の定義（stdout の形式と説明・stderr の説明・終了 code の意味） |

- `register`（省ける。Issue #54）: 登録画面の宣言。`available`（必須。利用できるかの宣言値）・`unavailable_reason`（省ける。宣言値）・`screen`（必須。`title` が必須、`description`、`fields[]` = `name`・`label` が必須、`type` は `text`（既定）か `password`、`required`、`description`）。知らない key は誤り。使い方は 6 章の「登録画面」。schema は供給側の `toolconfig.schema.json`（`superbash.schema.json` は利用側 repo の `.superbash.json` の参照専用で、`register` は持たない。#34）。
- **並びの名前**: 上の要素から、その要素までの `name` を上から順に空白で区切って並べた物（例 `github release create`）。道具の `name` に使う（素案では `--allow-cmd` の名前にも使った。#34 で廃止）。前後の空白は捨て、続いた空白は 1 つの区切りとして読む。上の要素だけなら今の名前と同じ（`subcommands` の無い今の形の toolset は、そのまま動く）。
- **検査**: 兄弟の `name` は重ならない。`name` に空白を含めない。`spec.subcommand` は上の要素だけ。葉は `spec` が必須。呼べるのは葉だけ（群を呼ぶと、子の名前の一覧を誤りで返す）。
- **help**: bin の直後の語 `help` は予約（`<bin> help [<並びの名前>]` が spec の内容を出す。上の要素の `spec.subcommand` と、`spec.subcommand` の無い上の要素の 1 段目の子の名前には使えない）。すべての bin はこの `help` を持つ。superbash は起動の時に `help` を実行して定義と照合しない（定義を正とする）。
- **宛先**: manifest（`description`・`usage` の例を含む）・`tools/<名前>/` の code・toolset の host の設定に、ネットワークの宛先・アドレスを書かない（作法。superbash は見分けて検査しない）。
- **道具ごとの dir**: `tools/<名前>/` の推奨構成（`src/main.ts`・`src/cli.ts`・`src/command/`・build の結果 `dist/cli.mjs` を entry が指す）と、TS で書く時の citty の書き方は docs/toolset-convention.md の 4 章。superbash は `tools/<名前>/` の中だけを生成した package に写す。

### 3.5 npm・npx の実測（この Mac。node 26.8.2・npm 11.19.1。使い捨ての dir・prefix・cache で確かめた）

> 現行との差（#34）: この節は素案の時の実測の記録で、現行の実装はどれにも依らない。取得は `npm pack` ではなく git、実行は npx ではなく Node.js の直接の起動、`npm link`（only-install）は廃止した。現行で superbash が npm を使うのは、cache の場所の解決（`npm config get cache`）と、実行 dir への依存の導入（`npm install`）。

registry（verdaccio など）はこの Mac に無く、registry から取る形は確かめていない（**未確認**）。GitHub もこの環境から名前解決できなかった。registry に行くかは、registry を届かない `http://127.0.0.1:9/` に向けて確かめた。

**(1) toolset の tarball と生成した package**

| 確かめた事 | 結果 |
|---|---|
| `npm pack --json` の出力 | `name`・`version`・`integrity`・`shasum`・`filename`・`files` が出た |
| `files` に `.manifest/` を入れた時 | tarball に入った |
| tarball の中の実行の権限 | 保たれた |
| 生成した package を `npm pack` し、tarball を `npx --yes --package=<tgz> -- <bin> 引数` | 動いた。2 回目は約 0.4 秒 |
| 生成した dir の path を渡した時 | 写さず元の dir への symlink になった |

**(2) 名前@版での呼び出し（registry に無い生成した package）**

| 確かめた事 | 結果 |
|---|---|
| tarball の path で一度入れた後、`npx --package=<name>@<version> -- <bin>` | 失敗。registry に行く: `GET http://127.0.0.1:9/<name> attempt 1 failed with ECONNREFUSED` |
| 同じく `--offline` | 失敗: `ENOTCACHED … cache mode is 'only-if-cached' but no cached response is available.` |
| 同じく `--prefer-offline` | 失敗（registry に行き `ECONNREFUSED`） |
| `npm cache add <tarball>` の後 | cache の key は `pacote:tarball:file:<path>` で、名前@版では引けず、上と同じ失敗 |

**(3) `npm link`（only-install の形）**

| 確かめた事 | 結果 |
|---|---|
| 生成した dir で `npm link` | 通った。`<prefix>/bin/<bin> -> ../lib/node_modules/<name>/<入口>` と `<prefix>/lib/node_modules/<name> -> <生成した dir>` の symlink |
| `<prefix>/bin` を PATH に足して `<bin>` | 動いた |
| `npx <bin>` | registry に行かずに動いた（PATH に無くても、`--offline` でも） |
| `npx --package=<name> -- <bin>` | 失敗。registry に行く（`ECONNREFUSED`） |
| 生成した dir を消した後 | link は残り行き先が無い。`<bin>` は `No such file or directory`、`npx <bin>` は registry に行って失敗 |

**(4) 振り分け役の bin（`npx <名前> cmdA`。この形は採らなかった。記録として残す）**

生成した package に、各 command の bin に加えて、第 1 引数で command を選ぶ振り分け役の bin を足し、`npm link` した。

| 確かめた事 | 結果 |
|---|---|
| scope 無し（package 名と振り分け役の bin が `example-tools`） | `cmdA`・`npx cmdA`・`npx example-tools cmdA` の 3 つとも registry に行かずに動いた（`--offline` でも） |
| scope 付き（package 名 `@scope/tools`、振り分け役の bin `tools`） | `cmdA2`・`npx cmdA2`・`npx tools cmdA2` は動いた |
| 同じく `npx @scope/tools cmdA2`（`@版` 付き、`--package=@scope/tools -- tools`、link でなく `npm install -g` の後も） | 失敗。registry に行く: `GET http://127.0.0.1:9/@scope%2ftools … ECONNREFUSED`、`--offline` では `ENOTCACHED` |

**(5) git の指定を npx に直接渡した時（前の案で確かめた事）**

| 確かめた事 | 結果 |
|---|---|
| `npx --yes --package=git+file://<repo>#<tag> -- <bin>` | 動いた |
| 引数（`a b`・`--x`・`;ls`・`$(id)`・`` `id` ``・`a'b`・`*`・`x"y`） | 1 引数ずつそのまま届いた |
| git から取る時の `prepare` の script | 走った |
| 無い bin の名前 | `sh: <名前>: command not found`、終了 code 127 |

- 無い bin の時の message から、npx は bin を `sh -c` で起動し、引数を npm が quote していると見られる（推測。上の引数の test では展開は起きなかった）。superbash 自身は shell を通さないが、npx の中で shell を 1 段通る。

---

## 4. 実行の規則

1. **shell を通さない。** superbash は Node.js で wrapper を、wrapper は command の入口を、引数の配列で直接起動する（素案では superbash が npx を起動し、npx の中で shell を 1 段通った。3.5 の (5)。今は npx を経ない）。
2. **引数。** wrapper が並びの名前で葉を引き（群・知らない名前・葉の下の名前は使い方の誤り。終了 code 2）、args（JSON）から argv の配列を組む。args は呼ぶ葉の `spec.in` だけで読む。

```
argv = [上の要素の spec.subcommand（あれば）]
     + [上の要素より下の、呼ぶ葉までの name（上から順）]
     + options（定義の順）
     + [`--`]（positional を 1 つでも渡す時だけ）
     + positionals（定義の順）
```

   `--` を入れるのは、`-` で始まる値が option と読まれず、1 引数のまま届くため（command は `--` を受ける事）。子の無い上の要素では、`spec.subcommand` + options + `--` + positionals になる。
3. **作業 dir。** 基点は決めない。path による拒絶もしない。
4. **時間の上限。** 既定は全 command 共通で 10 分。呼ぶ時にその実行の上限を指定できる。
5. **background。** 振る舞いは Claude Code の普通の Bash と同じ: 呼ぶ時に background の実行を指定でき、後から出力を読める。読み方の形は 6 章。

---

## 5. toolset の置き場と信頼

- toolset は host の git で取る（`docs/exec-contract.md` 3 章。素案では npm に渡して取らせ、取った物は npm の cache に入った）。
- superbash が持つのは、生成した package の置き場だけ。
- （素案の記録。only-install は #34 で廃止）only-install で入れた command は、置き場の生成した dir への link なので、置き場の dir を消すと使えなくなる（3.5 の (3)）。
- 置き場の場所は npm の cache の場所の下（例 `~/.npm/_superbash/`。利用者の決定）。

---

## 6. MCP の道具としての見せ方

### 道具

command を実行する道具は 1 つ: `superbash-command`（登録画面の道具 `tools_list`・`register_tool` は下の「登録画面」）。

| 引数 | 意味 |
|---|---|
| `action` | 省略時 `execute`。`read_background` は発行済み job の出力・状態の取得 |
| `job_id` | `read_background` で必須。起動時に返った `id` |
| `offset` | 読み始めの byte offset。既定 0。続きは `next_offset` を渡す |
| `max_bytes` | 取得 byte 数の上限。既定 16384、1〜65536 |
| `name` | execute の時に必須の command 名。サブコマンドは空白で区切った並び（例 `github release create`）。呼べるのは葉だけ |
| `args` | command への引数（JSON）。wrapper が `spec.in` の規則で普通の引数に組み立てる |
| `timeout` | この実行の時間の上限。省略時は 10 分 |
| `run_in_background` | background で実行する |

- 道具の説明に、実行できる command を木の形で並べる（model が `name` と `args` を書けるように）。葉は `name`・`description`・`usage`・`in` を全部、`out` は短く（`stdout.format` と終了 code の意味だけ。`stdout.description` の長文は外す）。群は `name`・`description` と子。下の要素の葉には、呼ぶ時の `name`（並びの名前）を添える。量が増える時は `--allow-cmd` で群の単位に絞る。
- 道具の input schema の `name` の説明に「サブコマンドは空白で区切った並び」を書く。

### 返り値

- Claude Code の普通の Bash と同じく、出力（stdout・stderr）と終了 code を返す。
- background の時は、実行の `id` と互換用の `output_path`・`status_path` を返す。出力は file に保存する。
- 後から同じ道具に `{"action":"read_background","job_id":"<id>","offset":0,"max_bytes":16384}` を渡すと、`id`・`state`・`exit_code`・`output`（stdout/stderr 混合）・`offset`・`next_offset`・`available_bytes`・`has_more` を返す。状態は running / exited / failed。running 中は has_more が false でも後から増えうる。
- 読み取りはその server の稼働中に発行した job のみ。path の入力・disk の走査は行わず、発行時に開いた出力 file とメモリ上の状態を使う。別 server・再起動前の job は対象外。read_background では action・job_id・offset・max_bytes 以外の引数を拒否する。
- offset は byte 単位。UTF-8 の途中で区切った場合や不正な byte は置換文字になる。出力に含まれる秘密は要求された MCP 応答以外へ記録しない。認証や client ごとの job 所有権の管理は追加しない。

### 失敗の形

- 実行できない `name`（toolset に無い）は、error として返す（素案では `--allow-cmd` に無い時・`--allow-cmd ''` で起動した時も同じだった。`--allow-cmd` は #34 で廃止）。
- 群の `name` は、子の名前の一覧を添えた error として返す（呼べるのは葉だけ）。
- 時間の上限を超えた時は、止めて、その時までの出力と「時間切れ」を返す。

### 登録画面（MCP Apps。Issue #54）

`superbash-command` はそのままで、道具を 2 つ足す。画面は superbash の側で作る。認証・入力の送信・保存はしない（#54 の対象外）。

| 道具 | 引数 | 結果 |
|---|---|---|
| `tools_list` | 無し（あれば error） | `{"tools":[{name, description, available, unavailable_reason}]}`。manifest が定義する要素（`commands[]` とその下の `subcommands[]`。群も子も各 1 回）を、`register` の宣言の有無で絞らずに返す。`name` は親から子までの名前を空白 1 つでつないだ並び。`available`・`unavailable_reason` は宣言値で、`register` を宣言しない要素は両方 null（未定義）。superbash は判定も実行もしない。URI は含めない。詳細は `docs/specs/tools-list.md` |
| `register_tool` | `command`（並びの名前。必須。他の引数は error） | `{"uri":"ui://superbash/register?command=<percent-encode した並びの名前>"}` だけ（text も同じ URI）。未指定・`register` の無い名前・無い名前は error |

- 道具の meta: `register_tool` だけが共通 App の固定 URI `ui://superbash/register` を指す。
- `resources/list`: 共通 App（固定 URI）だけを並べる。
- 設定一覧（`open_settings`、`ui://superbash/settings`）の登録の button は、`register_tool` を呼ばずに `ui://superbash/register?command=...` を `resources/read` で読む。`open_settings` の成功の `content` は、共通 App への標準の `resource_link` を 1 つ持つ（#231、[ADR 0007](adr/0007-settings-register-resource-navigation.md)）。
- 追加入力の画面は、省略できる表示の宣言 `display: "list"`・`submitLabel` を持てる。登録コマンドは、登録の途中で登録専用の値だけを保存できる（#230、[credential-interface.md](specs/credential-interface.md) 5.4）。`registration` だけの record は未登録として扱う。GitHub の対象の一覧は [ADR 0006](adr/0006-github-account-lookup-credential.md)。
- `resources/read`（MIME はどちらも `text/html;profile=mcp-app`）:
  - 固定 URI → 共通 App の HTML 1 枚。公式 App SDK（`packages/superbash/mcp-app/vendor/`。npm `@modelcontextprotocol/ext-apps` の `app-with-deps.js` を編集せず同梱）と `packages/superbash/mcp-app/register.js` を inline の module に入れた物。
  - `ui://superbash/register?command=...` → URI だけから command を解き、その要素の `register.screen` から superbash が HTML を作る（`packages/superbash/src/mcp/apps.rs` の `screen_html`。全 command で共通の処理で、command ごとの HTML・分岐は無い）。直前の tool call は見ない。
  - それ以外の URI・解けない command は error。
- 画面の HTML: 定義の文字列はすべて escape し、script を入れない。CSP（`default-src 'none'`・`form-action 'none'`）も付ける。
- 共通 App の JS: 公式 SDK で tool result を受け、結果の URI をそのまま `readServerResource` に渡し、得た HTML を `DOMParser` で読んで、title・説明・欄（`input`・`select`）だけを DOM API でこの文書へ作り直す（HTML の文字列の挿し込み・iframe は使わない）。送信を宣言した画面では、欄の値を app 専用の道具 `register_submit` へ渡す（初期画面は `{uri, values}`、追加の入力は `{registrationId, stepId, values}`）。結果の `structuredContent.status` だけで表示を切り替える（#48）: `waiting` は認可待ちの表示にし、`action`（`{type: "open", url}`）の表示を Host へ各 action につき 1 度求め、`register_status({registrationId})` を繰り返す。`input_required` は結果の `uri` の画面を同じ App に出す。`completed`・`failed`・`cancelled`・`expired` は終りの表示にする。取消は `register_cancel({registrationId})`。Host が表示を断っても、別の窓・link・埋込み・URL の表示で代りにしない。Host の認可用 WebView を開く正規の I/F は未確定で（`docs/specs/credential-interface.md` の P-30）、今は仮の名前で、能力 `hostCapabilities.experimental["superbash/auth-webview"]` を示す Host にだけ、専用の要求 `superbash/auth-webview/open`（`params: {url}`）を送る。能力を示さない Host には何も送らず、外の browser を開く一般の要求（`ui/open-link`）は送らない。command ごとの分岐・認証は JS に書かない。
- 未確認: Host（client）での resource read の中継と実際の表示（#54 の対象外。別の統合受入で確かめる）。

---

## 7. 配布

### superbash 本体

- Rust の 1 本の実行 file。MCP は Rust の MCP SDK（`rmcp` を想定。推測）。
- npm に OS・CPU ごとの build を載せる（esbuild・biome と同じ形）: 本体の package は小さい JS の起動 script と `optionalDependencies`、OS・CPU ごとの package は `os`・`cpu` を書いた `package.json` と実行 file。
- 対象: `darwin-arm64`・`darwin-x64`・`linux-x64`（glibc）・`linux-arm64`（glibc）。
- 起動の例: `npx -y superbash@<版>`（引数無し。toolset は接続 URL で選ぶ。`docs/exec-contract.md` 1 章）
- 動かす host には node・npm・git が要る（node は command の実行、npm は cache の場所の解決と依存の導入、git は取得。npx を使うのは本体の起動だけで、command の実行には使わない）。

### toolset

- 供給側は `.manifest/toolconfig.json`・`tools/`・`package.json` を GitHub の repo に置く。利用側 repo の root の `.superbash.json` が `source`（`owner@repo`）と `path` でそこを指す（`docs/toolset-manifest.md`）。素案の「package として publish して運用する」は、registry からの取得と共に無くなった。
- 各 command は普通の CLI で、必須の `help` を持つ。

---

## 8. bantou との繋ぎ

bantou では、普通の MCP の設定として書く。center の上の session は center の共通の設定に、server の worker は各 server の config に書く。鍵は要らない。

例（MCP の設定の 1 件。server は常駐させて、client は url で繋ぐ。利用者の決定: stdio ではなく Streamable HTTP）:

```json
{
  "mcpServers": {
    "superbash": {
      "type": "http",
      "url": "http://127.0.0.1:7391/mcp?repo=owner@repo"
    }
  }
}
```

server は `superbash`（引数無し）を常駐させて起動し、client は url に `?repo=owner@repo[@version]` を付けて toolset を選ぶ（`docs/exec-contract.md` 1 章。`repo` の無い接続は HTTP 400 で拒む）（mac は launchd の user agent。雛形は `contrib/launchd/`）。

mac の署名ビルドは、後の段で、toolset の command の 1 つとして載せる（ビルド窓口の CLI を `tools/<name>/` に置く）。

---

## 9. test と検証

> 現行との差（#34）: 下の一覧は現行の試験に合わせて直した。素案に有った registry からの取得、tarball を npx に渡す実行、`--allow-cmd` の絞り、only-install の試験は無い。

- toolset の取得と準備: 利用側 repo の `.superbash.json` の参照から、名前の一致する tool だけを準備する事、複数の参照をまとめる事、key が commit の SHA と選んだ version に従う事、壊れた実行 dir を作り直す事、同時の準備が 1 つの結果を共有する事、失敗の後にやり直せる事（`tests/prepare.rs`）。
- 接続: 2 つの接続が各々の toolset を選ぶ事、再接続で準備済みを使い回す事、`repo` の無い・不正な指定を拒む事、session が指定を切り替えられない事（`tests/connection.rs`）。
- package の生成: tool ごとの bin と wrapper が入る事、依存を toolset の `package.json` から写す事（`tests/toolset.rs`・`tests/generate_manifest.rs`）。
- 廃止した引数: `--allow-cmd`・`--only-install`・`--toolset-file`・`--toolset-version`・toolset の位置引数を、終了 code 2 で名前を挙げて拒む事（`tests/cli_args.rs`）。
- wrapper: `spec.in` の規則どおりに argv が組まれる事。shell の特殊文字を含む値が 1 引数のまま届く事。
- 時間の上限: 既定 10 分と、呼ぶ時の指定が効く事。background の実行と、後から出力を読める事。
- 実行の経路: npx・npm を経ず、子の process が node で始まる事（`tests/exec_runner.rs`・`tests/exec_runner_path.rs`）。
- MCP: MCP の client で `initialize`・`tools/list`・`tools/call` を通す事。Claude Code から `superbash-command` を呼べる事。
- 配布: 各 OS・CPU（mac・Linux glibc）で npx から起動できる事。
- sandbox: 引数・profile の組み立て（OS に依らない unit test）。bwrap がある Linux では、write の外への書き込みと、network false の時の外（127.0.0.1 の test の server）への接続が止まる事。macOS では sandbox-exec で同じ事。仕組みが無い host では skip。`--sandbox` 無しで今の test がそのまま通る事。
- 静的な検査: source に shell を通す起動（`sh -c` など）が無い事。

---

## 10. 段階

| 段 | 中身 |
|---|---|
| 第 1 段 | この素案の決定の全部（MCP の mode・`--only-install`・`--allow-cmd`・道具 `superbash-command`・wrapper・時間の上限と background・mac と Linux glibc の build） |
| 後の段 | mac の署名ビルドを toolset の command の 1 つとして載せる |
| 0.3.0 | busybox 化（2 章） |
| 0.4.0 | sandbox の中での実行（2 章） |
| #34 | 接続 URL での toolset の指定、git での取得、key ごとの実行 dir、Node.js での直接の実行。第 1 段の `--only-install`・`--allow-cmd`・toolset の位置引数は廃止（`docs/exec-contract.md`） |

---

## 11. 未決

今は無い。前の未決 2 件は利用者の決定で確定したが、どちらも only-install に関する物で、only-install と `--allow-cmd` は #34 で廃止した。下は当時の記録:

- only-install の後の打ち方は `cmdA` と `npx cmdA` の 2 つ。`npx <名前> cmdA` は持たない（振り分け役の bin も作らない）。
- only-install で入れる command の範囲は `--allow-cmd` の規則をそのまま使う。
