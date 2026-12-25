# 同梱した公式 App SDK

- 物: `ext-apps-app-with-deps.js`（npm `@modelcontextprotocol/ext-apps` 2.2.0 の `dist/src/app-with-deps.js` をそのまま写した物。編集しない）
- sha256: `be6f5bafeff83ef89d8722df37714f462e87704cd9ed9ea01e9cb289ae40b3f2`
- license: `LICENSE-ext-apps`（同じ package の `LICENSE`。package.json の表記は MIT）
- 使い方: `src/mcp/apps.rs` が `include_str!` で取り込み、共通 App（`ui://superbash/register`）の inline の module に入れる。末尾の `export{...}` は外し、`App` class を `SuperbashSdkApp` の名前で `mcp-app/register.js` に渡す。
- 更新: 新しい版の `dist/src/app-with-deps.js` で置き換え、上の版と sha256 を直し、`cargo test apps` を通す（`App` の export が無いと test が落ちる）。
