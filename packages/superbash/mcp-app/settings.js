// 設定メニュー（ui://superbash/settings）の処理（Issue #219）。
// superbash がこの前に公式 App SDK を置き、その App class を SuperbashBaseApp の名前で渡す。
// この後ろの block に、共通 App の処理（mcp-app/register.js）を変えずに置く（src/mcp/apps.rs）。
//
// ここでする事:
//   1. open_settings の tool result（structuredContent.tools）を受けて、最上位 command だけを表の行として出す（Issue #224）
//      最上位 = name に空白が無い要素。根拠: manifest の検証（src/config.rs）が command の name の空白を禁じ、
//      一覧の下の要素の name は親から子までを空白 1 つでつないだ並び（src/mcp/apps.rs の collect）。
//      下の要素（実行用のサブコマンド）は画面に出さない。概要（description）と利用できない理由の文も出さない。
//      列は コマンド名・登録状態・操作 の 3 つ。
//      取得の誤り（data-state="error"）と、一覧 0 件（data-state="empty"）は別の表示にする
//   2. credentialStatus で表示を分ける:
//      registered = 登録済み・再登録の button、unregistered = 未登録・登録の button、
//      not_required = 資格不要・button 無し、unknown = 確認不能（未登録として扱わず、button も無し）
//   3. button を押した時は、登録画面の既存の URI（ui://superbash/register?command=<名前>）を作り、
//      共通 App の処理（register.js が toolresult へ付けた処理）へ渡す。道具 register_tool は呼ばない（Issue #231、ADR 0007）。
//      その URI の resources/read・送信・認可待ちは、全て register.js の既存の処理が行う
//   4. 「一覧へ戻る」は、open_settings を呼び直して一覧を出し直す
// ここでは登録・認証・command の実行はしない。値は扱わない。
const settingsEl = document.getElementById("settings");
const settingsStatusEl = document.getElementById("settings-status");
const settingsTableEl = document.getElementById("settings-table");
const settingsItemsEl = document.getElementById("settings-items");
const registerViewEl = document.getElementById("register-view");
const backEl = document.getElementById("back");

const CREDENTIAL_LABEL = {
  registered: "登録済み",
  unregistered: "未登録",
  not_required: "資格不要",
  unknown: "確認不能",
};
const CREDENTIAL_BUTTON = {
  registered: "再登録",
  unregistered: "登録",
};

// SDK の App（register.js が作る 1 つを共有する）
let settingsApp = null;
// App の constructor が終った後は true（SDK の中の登録と、register.js の登録を分ける）
let settingsAppReady = false;
// register.js が toolresult へ付けた処理（登録画面の URI を渡す先）
let registerToolResult = null;
// 表示が替わる度に進める番号。遅れた応答を捨てるのに使う
let settingsSeq = 0;

const settingsTextOf = (result) =>
  (result?.content ?? [])
    .filter((c) => c?.type === "text" && typeof c.text === "string")
    .map((c) => c.text)
    .join("\n")
    .trim();

const settingsNode = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (typeof text === "string") node.textContent = text;
  return node;
};

// 最上位 command か（name に空白が無い）。下の要素の name は、親から子までを空白でつないだ並び。
const isTopLevel = (name) => name !== "" && !/\s/.test(name);

const showSettingsState = (state, message) => {
  registerViewEl.hidden = true;
  settingsEl.hidden = false;
  settingsTableEl.hidden = state !== "list";
  settingsEl.dataset.state = state;
  settingsStatusEl.textContent = message;
  settingsStatusEl.hidden = message === "";
};

// command の登録画面の URI。符号化は src/mcp/apps.rs の screen_uri と同じ形にする（server は他の形を受けない）。
// encodeURIComponent が残す !'()* も、大文字の 16 進で符号化する。
const registerUriOf = (name) =>
  `ui://superbash/register?command=${encodeURIComponent(name).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`)}`;

// button を押した時: 登録画面の URI を、共通 App の処理へ渡す（形は register_tool の結果と同じ）。
// 読めるかの検査は server の resources/read が行い、失敗は共通 App が表示する。
const openRegister = (name) => {
  if (!registerToolResult) return;
  let uri;
  try {
    uri = registerUriOf(name);
  } catch (error) {
    // 対の無い surrogate を含む名前は符号化できない
    showSettingsState("error", `登録画面を開けない: ${String(error?.message ?? error)}`);
    return;
  }
  ++settingsSeq;
  for (const button of settingsItemsEl.querySelectorAll("button")) button.disabled = true;
  settingsEl.hidden = true;
  registerViewEl.hidden = false;
  // 利用者が一覧の登録を click した事に由来する印（{ userClick: true }）を付ける。register.js は、入力の欄が無い画面でだけ、これを見て送信を 1 回行う（Issue #214）
  registerToolResult({ content: [{ type: "text", text: uri }], structuredContent: { uri } }, { userClick: true });
};

// open_settings の結果を一覧として出す。
const renderSettings = (result) => {
  ++settingsSeq;
  settingsItemsEl.replaceChildren();
  if (!result || result.isError) {
    const detail = settingsTextOf(result);
    showSettingsState("error", detail ? `コマンド一覧を取得できなかった: ${detail}` : "コマンド一覧を取得できなかった");
    return;
  }
  const tools = result.structuredContent?.tools;
  if (!Array.isArray(tools)) {
    showSettingsState("error", "コマンド一覧を取得できなかった: 結果に tools が無い");
    return;
  }
  if (tools.length === 0) {
    showSettingsState("empty", "コマンドが無い");
    return;
  }
  let rows = 0;
  for (const tool of tools) {
    // 最上位 command だけを行にする。下の要素（実行用のサブコマンド）は出さない
    if (!tool || typeof tool.name !== "string" || !isTopLevel(tool.name)) continue;
    const row = settingsNode("tr");
    const status = typeof tool.credentialStatus === "string" ? tool.credentialStatus : "unknown";
    row.dataset.command = tool.name;
    row.dataset.credentialStatus = status;
    row.append(settingsNode("td", "name", tool.name));
    // 知らない値は unknown と同じ（未登録として扱わない）
    const label = Object.hasOwn(CREDENTIAL_LABEL, status) ? CREDENTIAL_LABEL[status] : CREDENTIAL_LABEL.unknown;
    row.append(settingsNode("td", "credential", label));
    // 操作: 登録・再登録の button は registered・unregistered だけ。資格不要・確認不能には出さない
    const action = settingsNode("td", "action");
    if (Object.hasOwn(CREDENTIAL_BUTTON, status)) {
      const button = settingsNode("button", "", CREDENTIAL_BUTTON[status]);
      button.type = "button";
      const name = tool.name;
      button.addEventListener("click", () => void openRegister(name));
      action.append(button);
    }
    // 利用できない宣言の要素は、短い「利用不可」だけを出す（理由の文は出さない）
    if (tool.available === false) action.append(settingsNode("span", "unavailable", "利用不可"));
    row.append(action);
    settingsItemsEl.append(row);
    rows += 1;
  }
  if (rows === 0) {
    showSettingsState("empty", "コマンドが無い");
    return;
  }
  showSettingsState("list", "");
};

// 一覧へ戻る: 進行中の登録があれば既存の取消を押し、共通 App の表示を捨ててから、一覧を取り直す。
backEl.addEventListener("click", async () => {
  if (!settingsApp) return;
  const cancel = document.getElementById("cancel");
  if (cancel && !cancel.hidden && !cancel.disabled) cancel.click();
  // 共通 App の側の世代を進め、前の登録の繰返し・遅れた結果を無効にする（表示は隠れている）
  if (registerToolResult) registerToolResult({ isError: true, content: [] });
  const seq = ++settingsSeq;
  settingsItemsEl.replaceChildren();
  showSettingsState("waiting", "コマンド一覧を待っている");
  let result;
  try {
    result = await settingsApp.callServerTool({ name: "open_settings", arguments: {} });
  } catch (error) {
    result = { isError: true, content: [{ type: "text", text: String(error?.message ?? error) }] };
  }
  if (seq !== settingsSeq) return;
  renderSettings(result);
});

// register.js へ渡す App class。Host からの toolresult（open_settings の結果）はここで受け、
// register.js が toolresult へ付ける処理は、Host へは繋がずに持っておく（登録画面の URI を渡す先にする）。
class SuperbashSdkApp extends SuperbashBaseApp {
  constructor(...args) {
    super(...args);
    settingsApp = this;
    super.addEventListener("toolresult", (result) => renderSettings(result));
    settingsAppReady = true;
  }

  addEventListener(type, listener, ...rest) {
    if (settingsAppReady && type === "toolresult" && registerToolResult === null) {
      registerToolResult = listener;
      return undefined;
    }
    return super.addEventListener(type, listener, ...rest);
  }

  // 接続の失敗は、見えている一覧の側へ出す（register.js の表示は隠れている）
  connect(...args) {
    return super.connect(...args).catch((error) => {
      showSettingsState("error", `コマンド一覧を取得できなかった: ${String(error?.message ?? error)}`);
      throw error;
    });
  }
}
