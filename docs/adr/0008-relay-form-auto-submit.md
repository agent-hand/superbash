# ADR 0008: 登録の操作から直接出た中継 form は、宣言が在り browser の画面遷移と確かめられた時だけ自動で送る

- 状態: 採用（本人の決定 2027-01-02 23:07 JST「Continueも省いてGitHubへ直接進む」。Issue #214 の本文と Sam の指示の記録による。作成者は会話の原文を読んでいない）
- 対象 Issue: #214（T5b・T6b）
- 改訂する物: `docs/specs/github-app-manifest-registration.md` の 3.2・3.3・4 章のうち、中継 page を手で押す事を必須とした部分だけ。1 回用 id・期限・宛先・非露出の規則は変えない
- 基点: develop `0a8a7b8a1dbf577e5c46128327b0a50810b6d54a`

## 背景

GitHub App の作成は、GitHub の公式の画面へ `manifest` を POST して始める。画面から渡せるのは URL だけなので、共通側が 1 回用の中継 page（`GET /credential/form/<id>`）を出し、利用者が「Continue」を押して POST していた（#193）。

一覧の「登録」を押した利用者は、ここでもう 1 度、意味の同じ button を押す。本人はこの 1 押しを省くと決めた。GitHub の画面でのログイン・App の作成・install・認可は、省かない。

## 決定

1. 葉は、自動で送ってよい form に、`interaction` の最上位の `autoSubmit: true` を付ける。`post` が無い応答と、値が `true` で無い物は、宣言が無い物として扱う。
2. 共通側は、宣言が在り、かつその応答が `register_submit` から直接起こした step の物である時だけ、form を「自動で送ってよい」と記録する。callback・poll の再開から出た form は、宣言が在っても手で押す。
3. 自動の page を返すのは、要求が次を全部満たす時だけ: `GET`、`Sec-Fetch-Mode: navigate`、`Sec-Fetch-Dest: document`、`Sec-Purpose` と `Purpose` が無い。
4. 自動の page は、手動の page に固定の script を 1 つ足した物。script は値を持たず、CSP の `script-src` にその sha256 だけを書く。最上位の画面で、prerender の途中で無い時だけ送る。CSP に `frame-ancestors 'none'` も足す。
5. 共通側に provider の名前を置かない。宣言の無い form の HTML・header・動作は変えない。

自動で送ってよい form への要求の扱い:

| 要求 | 応答 | id |
|---|---|---|
| 条件 3 を全部満たす | 自動の page | 消費する |
| `HEAD`、`Sec-Purpose`・`Purpose` が在る、`Sec-Fetch-Mode`・`Sec-Fetch-Dest` が別の値（iframe・fetch など） | 400 | 消費しない |
| 上のどれでも無いが、`Sec-Fetch-Mode` か `Sec-Fetch-Dest` が無い（確かめられない） | 手動の page（これまでと同じ） | 消費する |
| 知らない・期限切れ・取消済み・消費済みの id | 400 | 変わらない |

確かめられない要求を自動にしない。header を落とす中継の後ろでは、手動の page が出る。

## 確かめられる事と、確かめられない事

- `register_submit` は `visibility: ["app"]` の道具だが、これは Host が model へ出さないという宣言で、利用者が押した事の証明では無い。押した事と、道具の呼出しの確認は、Host の境界で決まる。
- superbash が確かめるのは、form が `register_submit` の直接の結果である事、id を知る要求である事、browser の画面遷移を示す header が在る事まで。id は `register_submit`・`register_status` の結果の `action.url` にだけ入り、登録を始めた接続元だけが受け取る。
- header は browser 以外でも付けられる。ただし script を動かさない client では POST は起きない。
- 自動にしても、送られるのは手で押した時と同じ宛先・同じ値である。起きるのは GitHub の確認の画面が開く事までで、App の作成には GitHub の画面での操作が要る。
- 宛先は `https` で、葉が返した 1 つに限る。宛先の origin を葉の宣言と照らす検査は無い（3.3 で未決のまま）。自動の送信は、宣言した葉が返す宛先を信頼する。

## 選ばなかった案

- 宣言を `post` の中に置く: 0.7.5 までの server は `post` に `fields` 以外が在ると登録を失敗にする。最上位なら無視し、手動のまま動く。
- header が無い時も script の側の検査だけで自動にする: 中継が header を落とした時に、画面遷移と確かめられないまま script が動き得る。
- 全ての中継 form を自動にする: 他の登録の動作が、宣言なしに変わる。
- CSP に `'unsafe-inline'` を足す、または nonce を使う: script は固定なので、hash で足りる。
- Bantou で POST する: GitHub に固有の処理が Host に入る。

## 影響

- Bantou の Web の中継（2027-01-02 の `c3d42998`）は、browser の header を渡さず、CSP に `script-src 'none'` を重ねる。この経路では手動の page が出る。自動にするには、中継の側の変更が要る。
- `http` の入口（loopback 以外）では、browser が Fetch Metadata を送らないので、手動の page が出る。
- 自動の page の URL を実 browser で開くと、すぐに POST が出る。試験では宛先を合成の物にする。
