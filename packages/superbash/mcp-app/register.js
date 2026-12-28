// 共通 App（ui://superbash/register）の処理。
// superbash がこの前に公式 App SDK（@modelcontextprotocol/ext-apps の app-with-deps.js）を置き、
// その App class を SuperbashSdkApp の名前で渡す（src/mcp/apps.rs）。
//
// ここでするのは 4 つだけ:
//   1. 公式 SDK で tool result を受け取る
//   2. 結果の URI をそのまま readServerResource へ渡す
//   3. 得た HTML を sandbox の iframe に入れる（中の script も form の送信も動かない）
//   4. 送信できる画面なら、欄の値を app-only の道具 register_submit へ渡す（URI は変えない）
// 画面の組み立て（form の生成）は superbash の側で行い、ここには書かない。
// 欄の値は道具の引数にだけ入れ、表示・保持・記録はしない。
const app = new SuperbashSdkApp({ name: "superbash-register", version: "__SUPERBASH_VERSION__" });
const statusEl = document.getElementById("status");
const screenEl = document.getElementById("screen");
const submitEl = document.getElementById("submit");
const resultEl = document.getElementById("result");
let currentUri = "";

const showStatus = (message) => {
  currentUri = "";
  screenEl.hidden = true;
  submitEl.hidden = true;
  resultEl.hidden = true;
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
    // script と form の送信を許さない iframe に入れる。欄の値はこの App が読む（同じ origin だけを許す）。
    screenEl.setAttribute("sandbox", "allow-same-origin");
    screenEl.srcdoc = html.text;
    currentUri = uri;
    submitEl.hidden = true;
    resultEl.hidden = true;
    statusEl.hidden = true;
    screenEl.hidden = false;
  } catch (error) {
    showStatus(error?.message ?? error);
  }
};

// 送信を宣言した画面（form に data-submit がある）の時だけ、登録の button を出す。
screenEl.addEventListener("load", () => {
  const form = screenEl.contentDocument?.querySelector("#fields[data-submit]");
  submitEl.hidden = !(currentUri && form);
});

submitEl.addEventListener("click", async () => {
  if (!currentUri) return;
  const fields = Array.from(screenEl.contentDocument?.querySelectorAll("#fields input[name]") ?? []);
  const values = {};
  for (const field of fields) values[field.name] = field.value;
  submitEl.disabled = true;
  let message = "登録できなかった";
  try {
    const result = await app.callServerTool({
      name: "register_submit",
      arguments: { uri: currentUri, values },
    });
    message = textOf(result) || (result?.isError ? "登録できなかった" : "登録した");
    if (!result?.isError) for (const field of fields) field.value = "";
  } catch {
    // 失敗の詳細は出さない（値を含みうる）
  }
  resultEl.textContent = message;
  resultEl.hidden = false;
  submitEl.disabled = false;
});

app.addEventListener("toolresult", (result) => {
  void showScreen(result);
});
app.connect().catch((error) => showStatus(error?.message ?? error));
