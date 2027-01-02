// 共通 App（ui://superbash/register）の処理。
// superbash がこの前に公式 App SDK（@modelcontextprotocol/ext-apps の app-with-deps.js）を置き、
// その App class を SuperbashSdkApp の名前で渡す（src/mcp/apps.rs）。
//
// ここでする事:
//   1. 公式 SDK で tool result を受け取る
//   2. 結果の URI をそのまま readServerResource へ渡す
//   3. 得た HTML を DOMParser で読み（中の script は動かず、外の resource も読まれない）、
//      title・説明・欄だけを取り出して、この文書へ DOM API で作り直す（HTML の文字列は挿し込まない）
//   4. 送信できる画面なら、欄の値を app-only の道具 register_submit へ渡す
//      （初期画面は {uri, values}、追加の入力は {registrationId, stepId, values}。URI は変えない）
//   5. 結果の structuredContent の status で表示を切り替える（text には拠らない）:
//      waiting = 認可待ち（register_status を繰り返す）、input_required = 結果の uri の画面、
//      completed・failed・cancelled・expired = 終りの表示
//   6. waiting の action（{type: "open", url}）は、Host へ表示を求める（各 action につき 1 度。ADR 0005）。
//      専用の認可 WebView の能力を示す Host では、断られても、別の窓・link・埋込み・URL の表示で代りにしない。
//      能力の key が無い Host では、openLinks があれば標準の ui/open-link を使う。
// 画面の定義（どの欄を出すか）は superbash の側の HTML が決め、ここには command ごとの分岐を書かない。
// 欄の値は道具の引数にだけ入れ、表示・保持・記録はしない。
const app = new SuperbashSdkApp({ name: "superbash-register", version: "__SUPERBASH_VERSION__" });

// Host のテーマ（色）を、この文書へ当てる（Issue #226）。公式 SDK の標準の helper だけを使う（独自の契約は足さない）。
// superbash が SuperbashSdkTheme の名前で渡す（src/mcp/apps.rs）:
//   theme（light・dark）→ applyDocumentTheme（html の data-theme と color-scheme）
//   styles.variables（標準の CSS 変数）→ applyHostStyleVariables（html の style へ setProperty）
// 書体は対象外（styles.css.fonts は当てず、CSS も書体の変数を使わない。既存の書体のまま）。
// Host が出さない項目は触らず、CSS の既定色（prefers-color-scheme に従う）のままにする。
const applyHostTheme = (context) => {
  if (context === null || typeof context !== "object") return;
  try {
    if (context.theme === "light" || context.theme === "dark") SuperbashSdkTheme.applyDocumentTheme(context.theme);
    const variables = context.styles?.variables;
    if (variables !== null && typeof variables === "object") SuperbashSdkTheme.applyHostStyleVariables(variables);
  } catch {
    // テーマを当てられなくても、登録の処理は続ける
  }
};
const statusEl = document.getElementById("status");
const screenEl = document.getElementById("screen");
const submitEl = document.getElementById("submit");
const cancelEl = document.getElementById("cancel");
const resultEl = document.getElementById("result");

// register_status を繰り返す間隔と、続けて失敗した時に止める回数
const POLL_MS = 1000;
const POLL_FAILURES = 5;
// 終りの status と表示（互いに違う文にする）
const ENDED = {
  completed: "登録が完了した",
  failed: "登録に失敗した",
  cancelled: "登録を取り消した",
  expired: "登録の期限が切れた",
};
const WAITING = "認可の完了を待っている";
// 送信の button の既定の文字（画面定義の submitLabel が無い時）
const SUBMIT_LABEL = "登録";

// 今の画面の送り先。初期画面は { uri }、追加の入力は { registrationId, stepId }。画面が無い時は null
let target = null;
// 進行中の登録の ID（開始の register_submit の結果で得る。終れば空）
let registrationId = "";
// Host へ表示を求めた、今の action の URL（同じ action で 2 度求めないため）
let shownUrl = null;
// 専用の認可 WebView へ送った、今の open の要求 ID（専用の open を送っていない時は null）
let authId = null;
// action の表示が替わる度・終る度に進める番号。要求 ID を作るのと、前の action の遅れた結果を捨てるのに使う
let displaySeq = 0;
// 表示が替わる度に進める番号。古い応答・古い繰返しを捨てるのに使う
let generation = 0;
// Host がこの View を片付けた後は true。以後は open も道具の呼出もしない
let tornDown = false;
let failures = 0;
let waitingShown = false;
// register_submit の応答を待っている間は true（二重の送信を防ぐ）
let submitting = false;

const showStatus = (message, cancellable = false) => {
  target = null;
  waitingShown = false;
  screenEl.replaceChildren();
  screenEl.hidden = true;
  submitEl.hidden = true;
  resultEl.hidden = true;
  resultEl.textContent = "";
  cancelEl.hidden = !(cancellable && registrationId);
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

// 候補を常に並べて出す選択の欄（画面定義の display が "list" の時だけ。Issue #230）。
// 1 つだけなら radio、複数なら checkbox。送信の処理から他の欄と同じに扱えるよう、required・value・focus を持たせる
// （value は選んだ先頭の値。空を入れると選択を外す）。
const buildChoices = (source, labelId) => {
  const multiple = source.hasAttribute("multiple");
  const list = el("div");
  list.className = "choices";
  list.setAttribute("role", multiple ? "group" : "radiogroup");
  list.setAttribute("aria-labelledby", labelId);
  const marks = [];
  list.name = source.getAttribute("name") ?? "";
  list.multiple = multiple;
  list.required = source.hasAttribute("required");
  list.focus = () => marks[0]?.focus();
  Object.defineProperty(list, "value", {
    get: () => marks.find((mark) => mark.checked)?.value ?? "",
    set: () => marks.forEach((mark) => (mark.checked = false)),
  });
  for (const sourceOption of source.querySelectorAll("option")) {
    const item = el("label");
    const mark = el("input");
    mark.type = multiple ? "checkbox" : "radio";
    mark.name = list.name;
    mark.value = sourceOption.getAttribute("value") ?? "";
    item.append(mark, el("span", sourceOption.textContent ?? ""));
    marks.push(mark);
    list.append(item);
  }
  return list;
};

// 画面の HTML から title・説明・欄を取り出し、この文書の要素として作る。
// 取り出すのは文字と、欄の name・type・required（選択の欄は multiple・表示の形と、選択肢の value・文字）、送信の button の文字だけ。
// 送信できる画面なら true を返す。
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
    const input = source.querySelector("input[name], select[name]");
    if (!input) continue;
    const id = `field-${index++}`;
    const row = el("div");
    row.className = "field";
    const listed = input.tagName === "SELECT" && input.getAttribute("data-display") === "list";
    const label = el(listed ? "div" : "label", source.querySelector("label")?.textContent ?? "");
    let field;
    if (listed) {
      label.id = `${id}-label`;
      label.className = "choices-label";
      field = buildChoices(input, label.id);
    } else if (input.tagName === "SELECT") {
      field = el("select");
      field.multiple = input.hasAttribute("multiple");
      for (const sourceOption of input.querySelectorAll("option")) {
        const option = el("option", sourceOption.textContent ?? "");
        option.value = sourceOption.getAttribute("value") ?? "";
        field.append(option);
      }
      // 何も選んでいない状態で始める（先頭の選択肢を黙って選ばない）
      field.selectedIndex = -1;
    } else {
      field = el("input");
      field.type = input.getAttribute("type") === "password" ? "password" : "text";
      field.autocomplete = "off";
    }
    field.id = id;
    if (!listed) label.htmlFor = id;
    field.name = input.getAttribute("name") ?? "";
    field.required = input.hasAttribute("required");
    // select にも付ける（#182 の側の挙動）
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
  submitEl.textContent = form.getAttribute("data-submit-label") || SUBMIT_LABEL;
  return form.hasAttribute("data-submit");
};

// uri の画面を読んで出す。nextTarget は、その画面の送り先。
// auto は、一覧の登録の click に由来する時だけ true（Issue #214）。次が全部そろう時だけ、送信を 1 回自動で行う:
// 初期画面（送り先が uri）・送信を宣言している（data-submit）・実入力の欄が 0 個。追加の入力の画面では行わない。
const loadScreen = async (uri, nextTarget, gen, auto = false) => {
  const cancellable = typeof nextTarget.registrationId === "string";
  // 読む間は、前の画面から送れないようにする（前の画面への送信の結果が、次の画面を上書きしないため）
  target = null;
  submitEl.hidden = true;
  try {
    const resource = await app.readServerResource({ uri });
    if (gen !== generation) return;
    const html = (resource?.contents ?? []).find((c) => typeof c?.text === "string");
    if (!html) {
      showStatus("画面の HTML が無い", cancellable);
      return;
    }
    const canSubmit = buildScreen(html.text);
    if (canSubmit === null) {
      showStatus("画面の HTML に欄が無い", cancellable);
      return;
    }
    target = nextTarget;
    waitingShown = false;
    // 送信を宣言した画面（form に data-submit がある）の時だけ、登録の button を出す。
    submitEl.hidden = !canSubmit;
    cancelEl.hidden = !cancellable;
    resultEl.hidden = true;
    resultEl.textContent = "";
    statusEl.hidden = true;
    screenEl.hidden = false;
    if (auto && canSubmit && typeof nextTarget.uri === "string" && screenEl.querySelectorAll("#fields .field").length === 0) {
      void submitCurrent();
    }
  } catch (error) {
    if (gen === generation) showStatus(error?.message ?? error, cancellable);
  }
};

// register_tool の結果（初期画面の URI）を受けた時。前の登録の表示・繰返しは捨てる。
// origin は、この処理を呼んだ側の印。一覧の登録の click（settings.js）だけが { userClick: true } を渡す。
// Host の toolresult は 1 つの引数しか渡さないので、Host の結果からは自動の送信にならない。
const showScreen = async (result, origin) => {
  if (tornDown) return;
  const gen = ++generation;
  registrationId = "";
  endDisplay();
  if (result?.isError) {
    showStatus(textOf(result) || "register_tool が失敗した");
    return;
  }
  const uri = screenUriOf(result);
  if (!uri) {
    showStatus("register_tool の結果に URI が無い");
    return;
  }
  await loadScreen(uri, { uri }, gen, origin?.userClick === true);
};

// 認可の公式の画面の表示を Host へ求める（各 action につき 1 度）。契約は ADR 0005（#206）。
// 開くのも閉じるのも Host で、ここは求めるだけ。Host の能力で 3 つに分ける:
//   能力 auth-webview が {available: true}: 専用の open {id, url} を送り、表示を終える時に close {id} を送る
//   能力の key があり true で無い（false・形の違う値）: 何も送らず、未対応を表示する
//   能力の key が無い: openLinks があれば標準の ui/open-link（SDK の openLink）を送る。close は送らない
// 能力の key がある Host では、専用の open が断られた時・失敗した時を含めて、標準の link へ代替しない。
// 失敗・未対応は表示する。求め直しはしない。標準の link で開いた外の窓を閉じる事は保証しない。
const AUTH_WEBVIEW_CAPABILITY = "auth-webview";
const AUTH_WEBVIEW_OPEN = "auth-webview/open";
const AUTH_WEBVIEW_CLOSE = "auth-webview/close";
const DISPLAY_UNSUPPORTED = "この Host は認可の画面を表示できない";
const DISPLAY_FAILED = "認可画面を開けない";
// 専用の要求の結果は使わない（どの形でも受ける）
const ANY_RESULT = { "~standard": { version: 1, vendor: "superbash", validate: (value) => ({ value }) } };
// 今の action の表示を終える。専用の WebView へ open を送っていれば、その id の close を送る（結果は使わない）。
// 番号を進めるので、前の action の遅れた結果は表示へ出ない。標準の link の時は何も送らない。
const endDisplay = () => {
  ++displaySeq;
  shownUrl = null;
  const id = authId;
  authId = null;
  if (id === null) return;
  try {
    app.request({ method: AUTH_WEBVIEW_CLOSE, params: { id } }, ANY_RESULT).catch(() => {});
  } catch {
    // 閉じる要求を送れなくても、何もしない
  }
};
// 標準の ui/open-link を送った時だけ、その応答が settle（成功・isError・reject・SDK の timeout）する Promise を返す。
// 呼び出し側（applyStatus）は、これが settle するまで register_status の poll を始めない
// （Host の画面遷移の応答が遅い間に別の tools/call を出すと、遷移が失効するため）。それ以外は null（待たずに poll する）。
const requestDisplay = (action) => {
  const url = action?.type === "open" ? action.url : null;
  if (tornDown || typeof url !== "string" || url === shownUrl) return null;
  // 次の action: 前の action の表示を終えてから求める
  endDisplay();
  shownUrl = url;
  const seq = displaySeq;
  resultEl.hidden = true;
  resultEl.textContent = "";
  // 失敗・未対応の表示。前の action の遅れた結果は出さない
  const fail = (message) => {
    if (seq !== displaySeq) return;
    resultEl.textContent = message;
    resultEl.hidden = false;
  };
  const capabilities = app.getHostCapabilities();
  const experimental = capabilities?.experimental;
  if (experimental !== null && typeof experimental === "object" && Object.hasOwn(experimental, AUTH_WEBVIEW_CAPABILITY)) {
    if (experimental[AUTH_WEBVIEW_CAPABILITY]?.available !== true) {
      fail(DISPLAY_UNSUPPORTED);
      return null;
    }
    const id = `auth-${seq}`;
    authId = id;
    // 断られた・失敗した open の id は閉じない。標準の link へも代替しない
    const failed = () => {
      if (authId === id) authId = null;
      fail(DISPLAY_FAILED);
    };
    try {
      app.request({ method: AUTH_WEBVIEW_OPEN, params: { id, url } }, ANY_RESULT).catch(failed);
    } catch {
      failed();
    }
    return null;
  }
  if (!capabilities?.openLinks) {
    fail(DISPLAY_UNSUPPORTED);
    return null;
  }
  const failed = () => fail(DISPLAY_FAILED);
  try {
    // 成功・isError・reject のどれでも、表示を済ませてから resolve する（reject しない）
    return app.openLink({ url }).then(
      (result) => {
        if (result?.isError) failed();
      },
      failed,
    );
  } catch {
    failed();
    return null;
  }
};

const poll = (gen) => {
  setTimeout(async () => {
    if (gen !== generation) return;
    let known = false;
    try {
      const result = await app.callServerTool({ name: "register_status", arguments: { registrationId } });
      if (gen !== generation) return;
      known = await applyStatus(result);
    } catch {
      // 下で数える
    }
    if (known || gen !== generation) return;
    if (++failures >= POLL_FAILURES) {
      ++generation;
      // 状態を確かめるのを止める時: 専用の WebView を開いたままにしない
      endDisplay();
      showStatus("登録の状態を確かめられない", true);
      return;
    }
    poll(gen);
  }, POLL_MS);
};

// register_submit・register_status・register_cancel の結果（同じ形）で表示を切り替える。
// 見るのは structuredContent の status だけ。知っている形で無ければ false を返し、何も変えない。
const applyStatus = async (result) => {
  const s = result?.structuredContent;
  if (!s || typeof s.status !== "string") return false;
  const id = typeof s.registrationId === "string" && s.registrationId ? s.registrationId : registrationId;
  if (s.status === "waiting") {
    if (!id) return false;
    registrationId = id;
    const gen = ++generation;
    failures = 0;
    if (!waitingShown) {
      showStatus(WAITING, true);
      waitingShown = true;
    }
    const settled = requestDisplay(s.action);
    // 標準の open-link の応答が settle するまで poll しない。その間に取消・片付け・別の画面（世代の変更）があれば、poll も表示の更新もしない
    if (settled === null) poll(gen);
    else void settled.then(() => {
      if (gen === generation && !tornDown) poll(gen);
    });
    return true;
  }
  if (s.status === "input_required") {
    if (!id || typeof s.uri !== "string" || typeof s.stepId !== "string") return false;
    registrationId = id;
    const gen = ++generation;
    endDisplay();
    await loadScreen(s.uri, { registrationId: id, stepId: s.stepId }, gen);
    return true;
  }
  if (Object.hasOwn(ENDED, s.status)) {
    ++generation;
    endDisplay();
    registrationId = "";
    showStatus(ENDED[s.status]);
    return true;
  }
  return false;
};

const submitCurrent = async () => {
  if (!target || tornDown || submitting) return;
  const sendTo = target;
  const gen = generation;
  const fields = Array.from(screenEl.querySelectorAll("#fields .field > input[name], #fields .field > select[name], #fields .choices"));
  // 必須の欄が空なら送らない（server も拒むが、空の値を Host へ渡さない）。何も選んでいない選択の欄の value も空
  const missing = fields.find((field) => field.required && field.value === "");
  if (missing) {
    resultEl.textContent = "必須の欄が空";
    resultEl.hidden = false;
    missing.focus();
    return;
  }
  submitting = true;
  const values = {};
  for (const field of fields) {
    if (field.className === "choices") {
      if (field.multiple) values[field.name] = Array.from(field.querySelectorAll("input:checked"), (mark) => mark.value);
      else if (field.value !== "") values[field.name] = field.value;
    } else if (field.tagName !== "SELECT") values[field.name] = field.value;
    else if (field.multiple) values[field.name] = Array.from(field.selectedOptions, (o) => o.value);
    else if (field.selectedIndex >= 0) values[field.name] = field.value;
  }
  submitEl.disabled = true;
  cancelEl.disabled = true;
  let result = null;
  try {
    result = await app.callServerTool({
      name: "register_submit",
      arguments: { ...sendTo, values },
    });
  } catch {
    // 失敗の詳細は出さない（値を含みうる）
  }
  // 値は道具の引数にだけ入れた。応答の後は持たない
  for (const key of Object.keys(values)) delete values[key];
  const ok = Boolean(result) && !result.isError;
  // 成功なら全ての欄を、失敗なら秘密の欄（password）だけを消す（他の欄は直して送り直せるよう残す）
  for (const field of fields) if (ok || field.type === "password") field.value = "";
  // 選択の欄は value を空にしても選択が残りうるので、成功の時は選択を外す
  if (ok) for (const field of fields) if (field.tagName === "SELECT") field.selectedIndex = -1;
  submitEl.disabled = false;
  cancelEl.disabled = false;
  submitting = false;
  // 待つ間に別の画面へ替わっていたら、この結果は捨てる
  if (gen !== generation) return;
  if (result && (await applyStatus(result))) return;
  // status の無い結果（入力の誤りなど）: 同じ画面のまま、結果の文だけを出す
  resultEl.textContent = (result && textOf(result)) || (ok ? "登録した" : "登録できなかった");
  resultEl.hidden = false;
};
submitEl.addEventListener("click", () => void submitCurrent());

cancelEl.addEventListener("click", async () => {
  const id = registrationId;
  if (!id || tornDown) return;
  // 取消を押した時: 世代を進めて前の poll・遅れた結果を無効にし、専用の WebView を先に閉じる（ADR 0005 F8）。
  // 同じ URL は「開いた」のまま残すので、取消が失敗しても同じ action を開き直さない。
  const gen = ++generation;
  const url = shownUrl;
  endDisplay();
  shownUrl = url;
  cancelEl.disabled = true;
  let result = null;
  try {
    result = await app.callServerTool({ name: "register_cancel", arguments: { registrationId: id } });
  } catch {
    // 下で出す
  }
  cancelEl.disabled = false;
  // 待つ間に別の登録へ替わっていたら（片付けを含む）、この結果は捨てる
  if (gen !== generation || id !== registrationId) return;
  if (result && (await applyStatus(result))) return;
  resultEl.textContent = "取り消せなかった";
  resultEl.hidden = false;
});

app.addEventListener("toolresult", (result, origin) => {
  void showScreen(result, origin);
});
// Host がこの View を片付ける時（ui/resource-teardown）: 専用の WebView を開いていれば close を送る
// 世代を進めて既存の poll・遅れた結果を無効にする。以後は open も道具の呼出もしない（ADR 0005 F7）
app.onteardown = async () => {
  tornDown = true;
  ++generation;
  endDisplay();
  return {};
};
// Host のテーマが変わった時（ui/notifications/host-context-changed）: 変わった項目だけが届くので、そのまま当て直す
app.addEventListener("hostcontextchanged", (changed) => applyHostTheme(changed));
// 繋がった時: ui/initialize の結果の hostContext のテーマを当てる
const connected = app.connect();
connected.then(() => applyHostTheme(app.getHostContext())).catch((error) => showStatus(error?.message ?? error));
