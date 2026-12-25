// 共通 App（ui://superbash/register）の処理。
// superbash がこの前に公式 App SDK（@modelcontextprotocol/ext-apps の app-with-deps.js）を置き、
// その App class を SuperbashSdkApp の名前で渡す（src/mcp/apps.rs）。
//
// ここでするのは 3 つだけ:
//   1. 公式 SDK で tool result を受け取る
//   2. 結果の URI をそのまま readServerResource へ渡す
//   3. 得た HTML を sandbox の iframe に入れる（script も送信も動かない）
// 画面の組み立て（form の生成）は superbash の側で行い、ここには書かない。
const app = new SuperbashSdkApp({ name: "superbash-register", version: "__SUPERBASH_VERSION__" });
const statusEl = document.getElementById("status");
const screenEl = document.getElementById("screen");

const showStatus = (message) => {
  screenEl.hidden = true;
  statusEl.textContent = String(message);
  statusEl.hidden = false;
};

const textOf = (result) =>
  (result?.content ?? [])
    .filter((c) => c?.type === "text" && typeof c.text === "string")
    .map((c) => c.text)
    .join("\n")
    .trim();

// register_tool の結果から、画面を取る URI を取り出す（値は変えない）。
const screenUriOf = (result) => {
  const structured = result?.structuredContent;
  if (structured && typeof structured.uri === "string") return structured.uri;
  return textOf(result);
};

const showScreen = async (result) => {
  if (result?.isError) {
    showStatus(textOf(result) || "register_tool が失敗した");
    return;
  }
  const uri = screenUriOf(result);
  if (!uri) {
    showStatus("register_tool の結果に URI が無い");
    return;
  }
  try {
    const resource = await app.readServerResource({ uri });
    const html = (resource?.contents ?? []).find((c) => typeof c?.text === "string");
    if (!html) {
      showStatus("画面の HTML が無い");
      return;
    }
    // sandbox=""（許可なし）の iframe に入れる。中の script・form の送信・上の画面への操作は動かない。
    screenEl.setAttribute("sandbox", "");
    screenEl.srcdoc = html.text;
    statusEl.hidden = true;
    screenEl.hidden = false;
  } catch (error) {
    showStatus(error?.message ?? error);
  }
};

app.addEventListener("toolresult", (result) => {
  void showScreen(result);
});
app.connect().catch((error) => showStatus(error?.message ?? error));
