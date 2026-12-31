# ADR 0004: HTTP接続先を基準とするOAuth callback URL

- 状態: 確定（2026-12-31 13:23 JST、本人の訂正仕様承認）
- 対象: #144、PR #146、実装 #177、独立試験 #178

## 決定の範囲

本人の13:09の指摘と、13:16:29提示の訂正仕様に対する13:23:07の『訂正仕様・PR146更新を承認』を記録する。旧loopback限定案への承認は13:08:57に撤回済み。

1. 通常のHTTP接続先のHostを基準に、Superbashの既存callback path `/credential/callback` を構成する。待受IPやloopbackを通常の基準とはしない。
2. 例: `http://192.168.1.203:3000/mcp` → `http://192.168.1.203:3000/credential/callback`。
3. 登録処理開始時にURLを固定し、その登録の継続処理でも同じURLを使う。
4. リバースプロキシ等で外部URLが異なる場合のみ、任意の起動オプション `--callback-base-url` で上書きできる。通常接続では必須設定を増やさない。
5. 既存のHost許可範囲を変更しない。
6. GitHubがLANのHTTP callbackを受理するか、実際の認可・ブラウザ到達性は別の検証条件であり、実証済みとは扱わない。

### 追記（2027-01-01、#240）: 明示の外部ベースURLは path の前置きまで保つ

7. `--callback-base-url` の値は、登録の 2 つの page に共通の外部の入口である。path の前置きを含めて保ち、次の両方に使う。

   | page | URL |
   |---|---|
   | 中継 form | `<ベースURL>/credential/form/<id>` |
   | callback（provider へ渡す戻り先） | `<ベースURL>/credential/callback` |

   例: `--callback-base-url https://host.example/api/mcp-auth/x` なら、`https://host.example/api/mcp-auth/x/credential/form/<id>` と `https://host.example/api/mcp-auth/x/credential/callback`。
8. 前置きを外して Superbash の固定の route（`/credential/form/<id>`・`/credential/callback`）へ渡すのは、外側の入口（リバースプロキシ等）の責務とする。Superbash の route は変えず、前置き付きの path では受けない。
9. 外側の入口は、この 2 つの path の `GET` だけを通す。`/mcp` を通さない。query（`code`・`state`）を記録しない。応答の `Content-Security-Policy`・`Cache-Control`・`Referrer-Policy` を落とさない。
10. 指定が無い時の導出（1〜3）は変わらない。state の照合・1 回限り・期限・接続元の分離は、入口に依らず Superbash だけが行う。

0.7.4 までは、callback は前置きを保つ一方、中継 form の URL は host までしか使わず、前置きの在る入口では最初の page に届かなかった。

外側の入口の具体の製品・公開先・認証は、この ADR に含めない。実際の端末での到達と認可は #214 で確かめる。

## 非決定事項

既存Host検証の追加条件（portの照合等）、明示URLの細かな正規化、非loopback HTTPにおける認可コード/stateの保護・provider固有の安全条件は、既存の信頼境界を維持する技術設計・検証として整理する。未確認の転送ヘッダーを無条件に採用したり、既存許可範囲を拡大したりしない。GitHub固有のApp供給/Manifest flow、Bantou固有WebView動作、登録期限の決定はこのADRに含めない。

製品コード・独立試験はこのADRでは変更しない。#177/#178で本決定に沿って既存タスクを訂正し、過去のloopback限定合格は履歴として保持する。
