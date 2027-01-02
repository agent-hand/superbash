# ADR 0008: 登録の操作から直接出た中継 form は、宛先を静的に許し browser の画面遷移と確かめられた時だけ自動で送る

- 状態: 採用（本人の決定 2027-01-02 23:07 JST「Continueも省いてGitHubへ直接進む」。Issue #214 の本文と Sam の指示の記録による。作成者は会話の原文を読んでいない）
- 対象 Issue: #214（T5b・T6b）
- 改訂する物: `docs/specs/github-app-manifest-registration.md` の 3.2・3.3・4 章のうち、中継 page を手で押す事を必須とした部分だけ。1 回用 id・期限・宛先・非露出の規則は変えない
- 基点: develop `0a8a7b8a1dbf577e5c46128327b0a50810b6d54a`

## 背景

GitHub App の作成は、GitHub の公式の画面へ `manifest` を POST して始める。画面から渡せるのは URL だけなので、共通側が 1 回用の中継 page（`GET /credential/form/<id>`）を出し、利用者が「Continue」を押して POST していた（#193）。

一覧の「登録」を押した利用者は、ここでもう 1 度、意味の同じ button を押す。本人はこの 1 押しを省くと決めた。GitHub の画面でのログイン・App の作成・install・認可は、省かない。

## 決定

1. 葉は、自動で送ってよい form に、`interaction` の最上位の `autoSubmit: true` を付ける。`post` が無い応答と、値が `true` で無い物は、宣言が無い物として扱う。
2. toolset の `.manifest/toolconfig.json` で、登録を宣言した要素（`register` の在る要素）が、自動で送ってよい宛先の origin を `autoSubmitOrigin` に 1 つ書く。形は `https://host` か `https://host:port` だけで、他の形は toolset の読込みの誤りにする。書かない時の既定は「自動にしない」。
3. 共通側は、次が全部そろう時だけ、form を「自動で送ってよい」と記録する。1 つでも欠ければ、手で押す page を返す。
   - 葉の応答に 1 の宣言が在る。
   - form の宛先の origin が、2 の値と文字列で完全に一致する。
   - その応答が `register_submit` から直接起こした step の物である。callback・poll の再開から出た form は含めない。
4. 自動の page を返すのは、要求が次を全部満たす時だけ: `GET`、`Sec-Fetch-Mode: navigate`、`Sec-Fetch-Dest: document`、`Sec-Purpose` と `Purpose` が無い。
5. 自動の page は、手動の page に固定の script を 1 つ足した物。script は値を持たず、CSP の `script-src` にその sha256 だけを書く。最上位の画面で、prerender の途中で無い時だけ送る。CSP に `frame-ancestors 'none'` も足す。
6. 共通側に provider の名前を置かない。GitHub の宛先は、github の toolset の宣言（`https://github.com`）にだけ書く。宣言の無い form の HTML・header・動作は変えない。

自動で送ってよい form への要求の扱い:

| 要求 | 応答 | id |
|---|---|---|
| 決定 4 の条件を全部満たす | 自動の page | 消費する |
| `HEAD`、`Sec-Purpose`・`Purpose` が在る、`Sec-Fetch-Dest` が別の値、または `Sec-Fetch-Dest` が在って `Sec-Fetch-Mode` が別の値（browser の prefetch・iframe・fetch など） | 400 | 消費しない |
| 上のどれでも無いが、`Sec-Fetch-Mode` か `Sec-Fetch-Dest` が無い（確かめられない。`Sec-Fetch-Dest` が無い時は `Sec-Fetch-Mode` の値を問わない） | 手動の page（これまでと同じ） | 消費する |
| 知らない・期限切れ・取消済み・消費済みの id | 400 | 変わらない |

確かめられない要求を自動にしない。header を落とす中継の後ろでは、手動の page が出る。

`Sec-Fetch-Dest` の無い要求を断らないのは、旧い契約を保つため。Node の `fetch` は `Sec-Fetch-Mode: cors` だけを自分で付ける（v24.16.0 で確認）。これを断ると、Node で動く既存の Bantou の Center から、手動の page も開けない。この要求は、#193 の時と同じく 1 回の `GET` で id を消費する。browser の fetch は `Sec-Fetch-Dest` も送るので、断り、id は残る。

## 確かめられる事と、確かめられない事

- `register_submit` は `visibility: ["app"]` の道具だが、これは Host が model へ出さないという宣言で、利用者が押した事の証明では無い。押した事と、道具の呼出しの確認は、Host の境界で決まる。
- superbash が確かめるのは、form が `register_submit` の直接の結果である事、id を知る要求である事、browser の画面遷移を示す header が在る事まで。id は `register_submit`・`register_status` の結果の `action.url` にだけ入り、登録を始めた接続元だけが受け取る。
- header は browser 以外でも付けられる。ただし script を動かさない client では POST は起きない。
- 自動にしても、送られるのは手で押した時と同じ宛先・同じ値である。起きるのは GitHub の確認の画面が開く事までで、App の作成には GitHub の画面での操作が要る。
- 照らすのは origin だけで、path は照らさない。GitHub で App の作成の画面（`/settings/apps/new` と organization の同じ画面）に限るのは、葉の `manifestAction` の側。
- `autoSubmitOrigin` は、葉と同じ toolset の作者が書く。防げるのは、葉の応答が実行の時に別の宛先へ向く事。toolset 自体を信頼するかは、利用者が toolset を選ぶ時に決まる。

## 選ばなかった案

- 葉の `autoSubmit: true` だけで自動にする: 本人が承認したのは GitHub の公式の画面への遷移で、葉が実行の時に返す任意の `https` の宛先では無い。
- 許す origin を `register` の中に書く: 0.7.5 までの server は `register` の未知の key を誤りにし、toolset 全体を読めなくなる。要素の直下の未知の key は無視し、手動のまま動く。
- 共通側に許す origin の一覧を置く: 共通側が provider を知る事になる。
- 宣言を `post` の中に置く: 0.7.5 までの server は `post` に `fields` 以外が在ると登録を失敗にする。最上位なら無視し、手動のまま動く。
- header が無い時も script の側の検査だけで自動にする: 中継が header を落とした時に、画面遷移と確かめられないまま script が動き得る。
- 全ての中継 form を自動にする: 他の登録の動作が、宣言なしに変わる。
- CSP に `'unsafe-inline'` を足す、または nonce を使う: script は固定なので、hash で足りる。
- Bantou で POST する: GitHub に固有の処理が Host に入る。

## 影響

- Bantou の Web の中継（2027-01-02 の `c3d42998`）は、browser の header を渡さず（Node で動く Center では `Sec-Fetch-Mode: cors` だけが付く）、CSP に `script-src 'none'` を重ねる。この経路では手動の page が出る。自動にするには、中継の側の変更が要る。
- `http` の入口（loopback 以外）では、browser が Fetch Metadata を送らないので、手動の page が出る。
- 自動の page の URL を実 browser で開くと、すぐに POST が出る。試験では宛先を合成の物にする。
