// 共通 App（ui://superbash/register）の処理。
// superbash がこの前に公式 App SDK（@modelcontextprotocol/ext-apps の app-with-deps.js）を置き、
// その App class を SuperbashSdkApp の名前で渡す（src/mcp/apps.rs）。
//
// ここでするのは 4 つだけ:
//   1. 公式 SDK で tool result を受け取る
//   2. 結果の URI をそのまま readServerResource へ渡す
//   3. 得た HTML を DOMParser で読み（中の script は動かず、外の resource も読まれない）、
//      title・説明・欄だけを取り出して、この文書へ DOM API で作り直す（HTML の文字列は挿し込まない）
//   4. 送信できる画面なら、欄の値を app-only の道具 register_submit へ渡す（URI は変えない）
// 画面の定義（どの欄を出すか）は superbash の側の HTML が決め、ここには command ごとの分岐を書かない。
// 欄の値は道具の引数にだけ入れ、表示・保持・記録はしない。
const app = new SuperbashSdkApp({ name: "superbash-register", version: "__SUPERBASH_VERSION__" });
const statusEl = document.getElementById("status");
const screenEl = document.getElementById("screen");
const submitEl = document.getElementById("submit");
const resultEl = document.getElementById("result");
let currentUri = "";

const showStatus = (message) => {
  currentUri = "";
  screenEl.replaceChildren();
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

const el = (tag, text) => {
  const node = document.createElement(tag);
  if (typeof text === "string") node.textContent = text;
  return node;
};

// 画面の HTML から title・説明・欄を取り出し、この文書の要素として作る。
// 取り出すのは文字と、欄の name・type・required だけ。送信できる画面なら true を返す。
const buildScreen = (htmlText) => {
  const parsed = new DOMParser().parseFromString(htmlText, "text/html");
  const form = parsed.querySelector("#fields");
  if (!form) return null;
  const nodes = [];
  const title = parsed.querySelector("#title");
  if (title) nodes.push(el("h1", title.textContent ?? ""));
  const description = parsed.querySelector("#description");
  if (description) nodes.push(el("p", description.textContent ?? ""));
  const fields = el("div");
  fields.id = "fields";
  let index = 0;
  for (const source of form.querySelectorAll(".field")) {
    // 単一選択（select）か input。複数選択（multiple）は写さない
    const select = source.querySelector("select[name]:not([multiple])");
    const input = select ? null : source.querySelector("input[name]");
    const from = select ?? input;
    if (!from) continue;
    const id = `field-${index++}`;
    const row = el("div");
    row.className = "field";
    const label = el("label", source.querySelector("label")?.textContent ?? "");
    label.htmlFor = id;
    const field = el(select ? "select" : "input");
    field.id = id;
    field.name = from.getAttribute("name") ?? "";
    if (select) {
      // 候補は value と文字だけを写す
      for (const option of select.querySelectorAll("option")) {
        const item = el("option", option.textContent ?? "");
        item.value = option.getAttribute("value") ?? "";
        field.append(item);
      }
    } else {
      field.type = input.getAttribute("type") === "password" ? "password" : "text";
    }
    field.required = from.hasAttribute("required");
    field.autocomplete = "off";
    row.append(label, field);
    const hint = source.querySelector(".hint");
    if (hint) {
      const p = el("p", hint.textContent ?? "");
      p.className = "hint";
      row.append(p);
    }
    fields.append(row);
  }
  nodes.push(fields);
  screenEl.replaceChildren(...nodes);
  return form.hasAttribute("data-submit");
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
    const canSubmit = buildScreen(html.text);
    if (canSubmit === null) {
      showStatus("画面の HTML に欄が無い");
      return;
    }
    currentUri = uri;
    // 送信を宣言した画面（form に data-submit がある）の時だけ、登録の button を出す。
    submitEl.hidden = !canSubmit;
    resultEl.hidden = true;
    statusEl.hidden = true;
    screenEl.hidden = false;
  } catch (error) {
    showStatus(error?.message ?? error);
  }
};

submitEl.addEventListener("click", async () => {
  if (!currentUri) return;
  const fields = Array.from(screenEl.querySelectorAll("#fields input[name], #fields select[name]"));
  // 必須の欄が空なら送らない（server も拒むが、空の値を Host へ渡さない）
  const missing = fields.find((field) => field.required && field.value === "");
  if (missing) {
    resultEl.textContent = "必須の欄が空";
    resultEl.hidden = false;
    missing.focus();
    return;
  }
  const values = {};
  for (const field of fields) values[field.name] = field.value;
  submitEl.disabled = true;
  let message = "登録できなかった";
  let ok = false;
  try {
    const result = await app.callServerTool({
      name: "register_submit",
      arguments: { uri: currentUri, values },
    });
    message = textOf(result) || (result?.isError ? "登録できなかった" : "登録した");
    ok = !result?.isError;
  } catch {
    // 失敗の詳細は出さない（値を含みうる）
  }
  // 成功なら全ての欄を、失敗なら秘密の欄（password）だけを消す（他の欄は直して送り直せるよう残す）
  for (const field of fields) if (ok || field.type === "password") field.value = "";
  // 選択の欄は空にできないので、最初の候補へ戻す
  for (const field of fields) if (field.tagName === "SELECT" && field.selectedIndex < 0) field.selectedIndex = 0;
  resultEl.textContent = message;
  resultEl.hidden = false;
  submitEl.disabled = false;
});

app.addEventListener("toolresult", (result) => {
  void showScreen(result);
});
app.connect().catch((error) => showStatus(error?.message ?? error));
