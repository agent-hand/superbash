// 設定メニュー（ui://superbash/settings）の処理（Issue #219）。
// superbash がこの前に公式 App SDK を置き、その App class を SuperbashBaseApp の名前で渡す。
// この後ろの block に、共通 App の処理（mcp-app/register.js）を変えずに置く（src/mcp/apps.rs）。
//
// ここでする事:
//   1. open_settings の tool result（structuredContent.tools）を受けて、コマンド一覧を出す
//      取得の誤り（data-state="error"）と、一覧 0 件（data-state="empty"）は別の表示にする
//   2. credentialStatus で表示を分ける:
//      registered = 登録済み・再登録の button、unregistered = 未登録・登録の button、
//      not_required = 資格情報の表示も button も無し、unknown = 確認できない（未登録として扱わず、button も無し）
//   3. button を押した時は、既存の道具 register_tool({command: 名前}) を呼び、その結果を
//      共通 App の処理（register.js が toolresult へ付けた処理）へそのまま渡す。
//      個別の画面の URI の読出し・送信・認可待ちは、全て register.js の既存の処理が行う
//   4. 「一覧へ戻る」は、open_settings を呼び直して一覧を出し直す
// ここでは登録・認証・command の実行はしない。値は扱わない。
const settingsEl = document.getElementById("settings");
const settingsStatusEl = document.getElementById("settings-status");
const settingsItemsEl = document.getElementById("settings-items");
const registerViewEl = document.getElementById("register-view");
const backEl = document.getElementById("back");

const CREDENTIAL_LABEL = {
  registered: "登録済み",
  unregistered: "未登録",
  unknown: "資格情報の登録状態を確認できない",
};
const CREDENTIAL_BUTTON = {
  registered: "再登録",
  unregistered: "登録",
};

// SDK の App（register.js が作る 1 つを共有する）
let settingsApp = null;
// App の constructor が終った後は true（SDK の中の登録と、register.js の登録を分ける）
let settingsAppReady = false;
// register.js が toolresult へ付けた処理（register_tool の結果を渡す先）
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

const showSettingsState = (state, message) => {
  registerViewEl.hidden = true;
  settingsEl.hidden = false;
  settingsEl.dataset.state = state;
  settingsStatusEl.textContent = message;
  settingsStatusEl.hidden = message === "";
};

// button を押した時: 既存の register_tool を呼び、結果を共通 App の処理へ渡す。
const openRegister = async (name) => {
  if (!settingsApp || !registerToolResult) return;
  const seq = ++settingsSeq;
  for (const button of settingsItemsEl.querySelectorAll("button")) button.disabled = true;
  let result;
  try {
    result = await settingsApp.callServerTool({ name: "register_tool", arguments: { command: name } });
  } catch (error) {
    result = { isError: true, content: [{ type: "text", text: String(error?.message ?? error) }] };
  }
  if (seq !== settingsSeq) return;
  settingsEl.hidden = true;
  registerViewEl.hidden = false;
  registerToolResult(result);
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
  for (const tool of tools) {
    if (!tool || typeof tool.name !== "string") continue;
    const item = settingsNode("li");
    const status = typeof tool.credentialStatus === "string" ? tool.credentialStatus : "unknown";
    item.dataset.command = tool.name;
    item.dataset.credentialStatus = status;
    item.append(settingsNode("span", "name", tool.name));
    if (typeof tool.description === "string" && tool.description) {
      item.append(settingsNode("p", "description", tool.description));
    }
    if (tool.available === false) {
      const reason = typeof tool.unavailable_reason === "string" && tool.unavailable_reason ? `: ${tool.unavailable_reason}` : "";
      item.append(settingsNode("p", "unavailable", `利用できない${reason}`));
    }
    // not_required は資格情報の表示も button も出さない。知らない値は unknown と同じ（未登録として扱わない）
    if (status !== "not_required") {
      const label = Object.hasOwn(CREDENTIAL_LABEL, status) ? CREDENTIAL_LABEL[status] : CREDENTIAL_LABEL.unknown;
      const line = settingsNode("p", "credential", label);
      if (Object.hasOwn(CREDENTIAL_BUTTON, status)) {
        const button = settingsNode("button", "", CREDENTIAL_BUTTON[status]);
        button.type = "button";
        const name = tool.name;
        button.addEventListener("click", () => void openRegister(name));
        line.append(button);
      }
      item.append(line);
    }
    settingsItemsEl.append(item);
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
// register.js が toolresult へ付ける処理は、Host へは繋がずに持っておく（register_tool の結果を渡す先にする）。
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
