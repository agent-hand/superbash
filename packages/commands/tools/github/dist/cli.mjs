#!/usr/bin/env node

// node_modules/citty/dist/_chunks/libs/scule.mjs
var NUMBER_CHAR_RE = /\d/;
var STR_SPLITTERS = [
  "-",
  "_",
  "/",
  "."
];
function isUppercase(char = "") {
  if (NUMBER_CHAR_RE.test(char)) return;
  return char !== char.toLowerCase();
}
function splitByCase(str, separators) {
  const splitters = separators ?? STR_SPLITTERS;
  const parts = [];
  if (!str || typeof str !== "string") return parts;
  let buff = "";
  let previousUpper;
  let previousSplitter;
  for (const char of str) {
    const isSplitter = splitters.includes(char);
    if (isSplitter === true) {
      parts.push(buff);
      buff = "";
      previousUpper = void 0;
      continue;
    }
    const isUpper = isUppercase(char);
    if (previousSplitter === false) {
      if (previousUpper === false && isUpper === true) {
        parts.push(buff);
        buff = char;
        previousUpper = isUpper;
        continue;
      }
      if (previousUpper === true && isUpper === false && buff.length > 1) {
        const lastChar = buff.at(-1);
        parts.push(buff.slice(0, Math.max(0, buff.length - 1)));
        buff = lastChar + char;
        previousUpper = isUpper;
        continue;
      }
    }
    buff += char;
    previousUpper = isUpper;
    previousSplitter = isSplitter;
  }
  parts.push(buff);
  return parts;
}
function upperFirst(str) {
  return str ? str[0].toUpperCase() + str.slice(1) : "";
}
function lowerFirst(str) {
  return str ? str[0].toLowerCase() + str.slice(1) : "";
}
function pascalCase(str, opts) {
  return str ? (Array.isArray(str) ? str : splitByCase(str)).map((p) => upperFirst(opts?.normalize ? p.toLowerCase() : p)).join("") : "";
}
function camelCase(str, opts) {
  return lowerFirst(pascalCase(str || "", opts));
}
function kebabCase(str, joiner) {
  return str ? (Array.isArray(str) ? str : splitByCase(str)).map((p) => p.toLowerCase()).join(joiner ?? "-") : "";
}

// node_modules/citty/dist/index.mjs
import { parseArgs as parseArgs$1 } from "node:util";
function toArray(val) {
  if (Array.isArray(val)) return val;
  return val === void 0 ? [] : [val];
}
function resolveValue(input) {
  return typeof input === "function" ? input() : input;
}
var CLIError = class extends Error {
  code;
  constructor(message, code) {
    super(message);
    this.name = "CLIError";
    this.code = code;
  }
};
function parseRawArgs(args3 = [], opts = {}) {
  const booleans = new Set(opts.boolean || []);
  const strings = new Set(opts.string || []);
  const aliasMap = opts.alias || {};
  const defaults = opts.default || {};
  const aliasToMain = /* @__PURE__ */ new Map();
  const mainToAliases = /* @__PURE__ */ new Map();
  for (const [key, value] of Object.entries(aliasMap)) {
    const targets = value;
    for (const target of targets) {
      aliasToMain.set(key, target);
      if (!mainToAliases.has(target)) mainToAliases.set(target, []);
      mainToAliases.get(target).push(key);
      aliasToMain.set(target, key);
      if (!mainToAliases.has(key)) mainToAliases.set(key, []);
      mainToAliases.get(key).push(target);
    }
  }
  const options = {};
  function getType(name) {
    if (booleans.has(name)) return "boolean";
    const aliases = mainToAliases.get(name) || [];
    for (const alias of aliases) if (booleans.has(alias)) return "boolean";
    return "string";
  }
  function isStringType(name) {
    if (strings.has(name)) return true;
    const aliases = mainToAliases.get(name) || [];
    for (const alias of aliases) if (strings.has(alias)) return true;
    return false;
  }
  const allOptions = /* @__PURE__ */ new Set([
    ...booleans,
    ...strings,
    ...Object.keys(aliasMap),
    ...Object.values(aliasMap).flat(),
    ...Object.keys(defaults)
  ]);
  for (const name of allOptions) if (!options[name]) options[name] = {
    type: getType(name),
    default: defaults[name]
  };
  for (const [alias, main2] of aliasToMain.entries()) if (alias.length === 1 && options[main2] && !options[main2].short) options[main2].short = alias;
  const processedArgs = [];
  const negatedFlags = {};
  for (let i = 0; i < args3.length; i++) {
    const arg = args3[i];
    if (arg === "--") {
      processedArgs.push(...args3.slice(i));
      break;
    }
    if (arg.startsWith("--no-")) {
      const flagName = arg.slice(5);
      negatedFlags[flagName] = true;
      continue;
    }
    processedArgs.push(arg);
  }
  let parsed;
  try {
    parsed = parseArgs$1({
      args: processedArgs,
      options: Object.keys(options).length > 0 ? options : void 0,
      allowPositionals: true,
      strict: false
    });
  } catch {
    parsed = {
      values: {},
      positionals: processedArgs
    };
  }
  const out = { _: [] };
  out._ = parsed.positionals;
  for (const [key, value] of Object.entries(parsed.values)) {
    let coerced = value;
    if (getType(key) === "boolean" && typeof value === "string") coerced = value !== "false";
    else if (isStringType(key) && typeof value === "boolean") coerced = "";
    out[key] = coerced;
  }
  for (const [name] of Object.entries(negatedFlags)) {
    out[name] = false;
    const mainName = aliasToMain.get(name);
    if (mainName) out[mainName] = false;
    const aliases = mainToAliases.get(name);
    if (aliases) for (const alias of aliases) out[alias] = false;
  }
  for (const [alias, main2] of aliasToMain.entries()) {
    if (out[alias] !== void 0 && out[main2] === void 0) out[main2] = out[alias];
    if (out[main2] !== void 0 && out[alias] === void 0) out[alias] = out[main2];
    if (out[alias] !== out[main2] && defaults[main2] === out[main2]) out[main2] = out[alias];
  }
  return out;
}
var noColor = /* @__PURE__ */ (() => {
  const env = globalThis.process?.env ?? {};
  return env.NO_COLOR === "1" || env.TERM === "dumb" || env.TEST || env.CI;
})();
var _c = (c, r = 39) => (t) => noColor ? t : `\x1B[${c}m${t}\x1B[${r}m`;
var cyan = /* @__PURE__ */ _c(36);
function parseArgs(rawArgs, argsDef) {
  const parseOptions = {
    boolean: [],
    string: [],
    alias: {},
    default: {}
  };
  const args3 = resolveArgs(argsDef);
  for (const arg of args3) {
    if (arg.type === "positional") continue;
    if (arg.type === "string" || arg.type === "enum") parseOptions.string.push(arg.name);
    else if (arg.type === "boolean") parseOptions.boolean.push(arg.name);
    if (arg.default !== void 0) parseOptions.default[arg.name] = arg.default;
    if (arg.alias) parseOptions.alias[arg.name] = arg.alias;
    const camelName = camelCase(arg.name);
    const kebabName = kebabCase(arg.name);
    if (camelName !== arg.name || kebabName !== arg.name) {
      const existingAliases = toArray(parseOptions.alias[arg.name] || []);
      if (camelName !== arg.name && !existingAliases.includes(camelName)) existingAliases.push(camelName);
      if (kebabName !== arg.name && !existingAliases.includes(kebabName)) existingAliases.push(kebabName);
      if (existingAliases.length > 0) parseOptions.alias[arg.name] = existingAliases;
    }
  }
  const parsed = parseRawArgs(rawArgs, parseOptions);
  const [...positionalArguments] = parsed._;
  const parsedArgsProxy = new Proxy(parsed, { get(target, prop) {
    return target[prop] ?? target[camelCase(prop)] ?? target[kebabCase(prop)];
  } });
  for (const [, arg] of args3.entries()) if (arg.type === "positional") {
    const nextPositionalArgument = positionalArguments.shift();
    if (nextPositionalArgument !== void 0) parsedArgsProxy[arg.name] = nextPositionalArgument;
    else if (arg.default === void 0 && arg.required !== false) throw new CLIError(`Missing required positional argument: ${arg.name.toUpperCase()}`, "EARG");
    else parsedArgsProxy[arg.name] = arg.default;
  } else if (arg.type === "enum") {
    const argument = parsedArgsProxy[arg.name];
    const options = arg.options || [];
    if (argument !== void 0 && options.length > 0 && !options.includes(argument)) throw new CLIError(`Invalid value for argument: ${cyan(`--${arg.name}`)} (${cyan(argument)}). Expected one of: ${options.map((o) => cyan(o)).join(", ")}.`, "EARG");
  } else if (arg.required && parsedArgsProxy[arg.name] === void 0) throw new CLIError(`Missing required argument: --${arg.name}`, "EARG");
  return parsedArgsProxy;
}
function resolveArgs(argsDef) {
  const args3 = [];
  for (const [name, argDef] of Object.entries(argsDef || {})) args3.push({
    ...argDef,
    name,
    alias: toArray(argDef.alias)
  });
  return args3;
}
async function resolvePlugins(plugins) {
  return Promise.all(plugins.map((p) => resolveValue(p)));
}
function defineCommand(def) {
  return def;
}
async function runCommand(cmd, opts) {
  const cmdArgs = await resolveValue(cmd.args || {});
  const parsedArgs = parseArgs(opts.rawArgs, cmdArgs);
  const context = {
    rawArgs: opts.rawArgs,
    args: parsedArgs,
    data: opts.data,
    cmd
  };
  const plugins = await resolvePlugins(cmd.plugins ?? []);
  let result;
  let runError;
  try {
    for (const plugin of plugins) await plugin.setup?.(context);
    if (typeof cmd.setup === "function") await cmd.setup(context);
    const subCommands = await resolveValue(cmd.subCommands);
    if (subCommands && Object.keys(subCommands).length > 0) {
      const subCommandArgIndex = findSubCommandIndex(opts.rawArgs, cmdArgs);
      const explicitName = opts.rawArgs[subCommandArgIndex];
      if (explicitName) {
        const subCommand = await _findSubCommand(subCommands, explicitName);
        if (!subCommand) throw new CLIError(`Unknown command ${cyan(explicitName)}`, "E_UNKNOWN_COMMAND");
        await runCommand(subCommand, { rawArgs: opts.rawArgs.slice(subCommandArgIndex + 1) });
      } else {
        const defaultSubCommand = await resolveValue(cmd.default);
        if (defaultSubCommand) {
          if (cmd.run) throw new CLIError(`Cannot specify both 'run' and 'default' on the same command.`, "E_DEFAULT_CONFLICT");
          const subCommand = await _findSubCommand(subCommands, defaultSubCommand);
          if (!subCommand) throw new CLIError(`Default sub command ${cyan(defaultSubCommand)} not found in subCommands.`, "E_UNKNOWN_COMMAND");
          await runCommand(subCommand, { rawArgs: opts.rawArgs });
        } else if (!cmd.run) throw new CLIError(`No command specified.`, "E_NO_COMMAND");
      }
    }
    if (typeof cmd.run === "function") result = await cmd.run(context);
  } catch (error) {
    runError = error;
  }
  const cleanupErrors = [];
  if (typeof cmd.cleanup === "function") try {
    await cmd.cleanup(context);
  } catch (error) {
    cleanupErrors.push(error);
  }
  for (const plugin of [...plugins].reverse()) try {
    await plugin.cleanup?.(context);
  } catch (error) {
    cleanupErrors.push(error);
  }
  if (runError) throw runError;
  if (cleanupErrors.length === 1) throw cleanupErrors[0];
  if (cleanupErrors.length > 1) throw new Error("Multiple cleanup errors", { cause: cleanupErrors });
  return { result };
}
async function _findSubCommand(subCommands, name) {
  if (name in subCommands) return resolveValue(subCommands[name]);
  for (const sub of Object.values(subCommands)) {
    const resolved = await resolveValue(sub);
    const meta = await resolveValue(resolved?.meta);
    if (meta?.alias) {
      if (toArray(meta.alias).includes(name)) return resolved;
    }
  }
}
function findSubCommandIndex(rawArgs, argsDef) {
  for (let i = 0; i < rawArgs.length; i++) {
    const arg = rawArgs[i];
    if (arg === "--") return -1;
    if (arg.startsWith("-")) {
      if (!arg.includes("=") && _isValueFlag(arg, argsDef)) i++;
      continue;
    }
    return i;
  }
  return -1;
}
function _isValueFlag(flag, argsDef) {
  const name = flag.replace(/^-{1,2}/, "");
  const normalized = camelCase(name);
  for (const [key, def] of Object.entries(argsDef)) {
    if (def.type !== "string" && def.type !== "enum") continue;
    if (normalized === camelCase(key)) return true;
    if ((Array.isArray(def.alias) ? def.alias : def.alias ? [def.alias] : []).includes(name)) return true;
  }
  return false;
}

// src/lib/errors.ts
var EXIT = Object.freeze({
  OK: 0,
  FAIL: 1,
  // publish・作成の失敗
  USAGE: 2,
  // 使い方の誤り
  BUSY: 3,
  // 別の build が lock を持っている（macbuild tauri）
  ENV: 4
  // host の設定の誤り・道具や認証の不足
});
var UsageError = class extends Error {
  get exitCode() {
    return EXIT.USAGE;
  }
};
var EnvError = class extends Error {
  get exitCode() {
    return EXIT.ENV;
  }
};

// src/lib/argv.ts
var isNegated = (def) => def.type === "boolean" && def.default === true;
var kebab = (key) => key.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
var manifestKey = (key, def) => isNegated(def) ? "no" + key[0].toUpperCase() + key.slice(1) : key;
function normalizeArgv(args3, rest) {
  const flags = /* @__PURE__ */ new Map();
  const positionals = [];
  for (const [key, def] of Object.entries(args3 ?? {})) {
    if (def.type === "positional") {
      positionals.push({ name: key, required: def.required === true });
    } else {
      const flag = isNegated(def) ? `--no-${kebab(key)}` : `--${kebab(key)}`;
      flags.set(flag, { key, boolean: def.type === "boolean" });
    }
  }
  const seen = /* @__PURE__ */ new Set();
  const out = [];
  let i = 0;
  for (; i < rest.length; i++) {
    const tok = rest[i];
    if (tok === "--") {
      i++;
      break;
    }
    if (!tok.startsWith("-") || tok === "-") break;
    const opt = flags.get(tok);
    if (!opt) throw new UsageError(`\u672A\u77E5\u306E option: ${tok}`);
    if (seen.has(opt.key)) throw new UsageError(`option \u304C 2 \u5EA6\u3042\u308B: ${tok}`);
    seen.add(opt.key);
    if (opt.boolean) {
      out.push(tok);
    } else {
      if (i + 1 >= rest.length) throw new UsageError(`${tok} \u306B\u5024\u304C\u7121\u3044`);
      out.push(`${tok}=${rest[++i]}`);
    }
  }
  const pos = rest.slice(i);
  if (pos.length > positionals.length) {
    throw new UsageError(`\u5F15\u6570\u304C\u591A\u3044: ${pos.slice(positionals.length).join(" ")}`);
  }
  positionals.forEach((p, idx) => {
    if (idx >= pos.length && p.required) throw new UsageError(`\u5FC5\u9808\u306E\u5F15\u6570\u304C\u7121\u3044: <${p.name}>`);
  });
  return [...out, "--", ...pos];
}
function findLeaf(main2, argv, helpHint) {
  let node = main2;
  let i = 0;
  while (node.subCommands) {
    const word = argv[i];
    const next = word === void 0 || word === "help" ? void 0 : node.subCommands[word];
    if (!next || !Object.prototype.hasOwnProperty.call(node.subCommands, word)) {
      throw new UsageError(`\u672A\u77E5\u306E\u526F command: ${argv.slice(0, 3).join(" ")}\uFF08${helpHint}\uFF09`);
    }
    node = next;
    i++;
  }
  return { names: argv.slice(0, i), cmd: node, rest: argv.slice(i) };
}
function valuesOf(defs, args3) {
  const values = {};
  for (const [key, def] of Object.entries(defs ?? {})) {
    const k = manifestKey(key, def);
    if (def.type === "boolean") {
      values[k] = isNegated(def) ? args3[key] === false : Boolean(args3[key]);
    } else if (args3[key] !== void 0) {
      values[k] = args3[key];
    }
  }
  return values;
}

// src/lib/secrets.ts
var MIN_SECRET_LENGTH = 4;
var MIN_ENV_SECRET_LENGTH = 8;
var PLAIN_VALUE_RE = /^(true|false|null|undefined|\d+)$/i;
var SECRET_NAME_RE = /(TOKEN|PASSWORD|PASSWD|SECRET|CREDENTIAL|AUTH)/i;
var PATTERNS = [
  [/(_authToken|_auth|_password)(\s*=\s*)\S+/gi, "$1$2<secret>"],
  [/\bnpm_[A-Za-z0-9]{20,}/g, "<secret>"],
  [/\bgh[pousr]_[A-Za-z0-9]{20,}/g, "<secret>"],
  [/\bgithub_pat_[A-Za-z0-9_]{20,}/g, "<secret>"],
  [/(authorization\s*[:=]\s*)(bearer|token|basic)\s+\S+/gi, "$1$2 <secret>"],
  [/(\b[a-z][a-z0-9+.-]*:\/\/)[^\s/@:]+(?::[^\s/@]*)?@/gi, "$1<credentials>@"]
];
function envSecrets(env = process.env) {
  const out = [];
  for (const [k, v] of Object.entries(env)) {
    if (SECRET_NAME_RE.test(k) && typeof v === "string" && v.length >= MIN_ENV_SECRET_LENGTH && !PLAIN_VALUE_RE.test(v)) out.push(v);
  }
  return out;
}
function makeRedactor(values = []) {
  const set = /* @__PURE__ */ new Set();
  const add = (v) => {
    if (typeof v === "string" && v.length >= MIN_SECRET_LENGTH) set.add(v);
  };
  values.forEach(add);
  const redact2 = (text) => {
    let s = String(text);
    for (const v of [...set].sort((a, b) => b.length - a.length)) s = s.split(v).join("<secret>");
    for (const [re, to] of PATTERNS) s = s.replace(re, to);
    return s;
  };
  const redactDeep2 = (value) => {
    if (typeof value === "string") return redact2(value);
    if (Array.isArray(value)) return value.map(redactDeep2);
    if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, redactDeep2(v)]));
    return value;
  };
  return { add, redact: redact2, redactDeep: redactDeep2 };
}

// src/lib/runtime.ts
var redactor = makeRedactor(envSecrets(process.env));
var { redact, redactDeep, add: addSecret } = redactor;
var stderr = { write: (s) => process.stderr.write(redact(s)) };
function writeJson(value, stream = process.stdout) {
  stream.write(JSON.stringify(redactDeep(value), null, 2) + "\n");
}
async function runLeaf(tool, work) {
  const ctx = { env: process.env, cwd: process.cwd(), stderr, redact, addSecret };
  const { exitCode, result } = await work(ctx);
  if (!result.ok) stderr.write(`${tool}: ${result.error}
`);
  writeJson(result);
  process.exitCode = exitCode ?? EXIT.OK;
}

// src/lib/module.ts
function makeRun(main2, tool) {
  function toRawArgs(argv) {
    const [first] = argv;
    if (first === void 0 || first === "-h" || first === "--help") return ["help"];
    if (first === "help") return argv;
    const { names, cmd, rest } = findLeaf(main2, argv, `${tool} help \u3067\u4E00\u89A7`);
    return [...names, ...normalizeArgv(cmd.args, rest)];
  }
  return async function run3(rawArgs) {
    const before = process.exitCode;
    process.exitCode = void 0;
    try {
      await runCommand(main2, { rawArgs: toRawArgs(rawArgs) });
      return Number(process.exitCode ?? EXIT.OK);
    } catch (e) {
      const code = typeof e?.exitCode === "number" ? e.exitCode : e?.name === "CLIError" ? EXIT.USAGE : EXIT.FAIL;
      const message = redact(String(e?.message ?? e));
      process.stderr.write(`${tool}: ${message}
`);
      if (code !== EXIT.USAGE) writeJson({ ok: false, error: message });
      return code;
    } finally {
      process.exitCode = before;
    }
  };
}

// src/lib/manifest.ts
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
function findManifest() {
  let dir = path.dirname(fileURLToPath(import.meta.url));
  for (; ; ) {
    const candidate = path.join(dir, ".manifest", "toolconfig.json");
    if (fs.existsSync(candidate)) return candidate;
    const parent = path.dirname(dir);
    if (parent === dir) throw new Error(".manifest/toolconfig.json \u304C\u898B\u3064\u304B\u3089\u306A\u3044");
    dir = parent;
  }
}
function loadManifest(file = findManifest()) {
  return JSON.parse(fs.readFileSync(file, "utf8"));
}
function toolCommands(tool, manifest = loadManifest()) {
  return (manifest.commands || []).filter((c) => c.tool === tool);
}
function findElement(commands, words) {
  const ws = words.flatMap((w) => String(w).split(/\s+/)).filter((w) => w !== "");
  if (ws.length === 0) return null;
  const descend = (node, rest) => {
    for (const w of rest) {
      node = (node.subcommands || []).find((c) => c.name === w);
      if (!node) return null;
    }
    return node;
  };
  for (const top of commands) {
    if (top.name === ws[0] || top.spec && top.spec.subcommand === ws[0]) {
      const hit = descend(top, ws.slice(1));
      if (hit) return hit;
    }
  }
  for (const top of commands) {
    if (top.spec && top.spec.subcommand) continue;
    const hit = descend(top, ws);
    if (hit) return hit;
  }
  return null;
}

// src/lib/help.ts
function runHelp(io, words) {
  const commands = toolCommands(io.tool);
  if (words.length === 0) {
    io.writeJson({ tool: io.tool, usage: io.usage, commands });
    return EXIT.OK;
  }
  const c = findElement(commands, words);
  if (!c) {
    io.stderr.write(`${io.tool}: \u672A\u77E5\u306E command: ${words.join(" ")}
`);
    return EXIT.USAGE;
  }
  io.writeJson(c);
  return EXIT.OK;
}

// src/github/command/help.ts
var help = defineCommand({
  meta: { name: "help", description: "\u5B9A\u7FA9\uFF08.manifest/toolconfig.json\uFF09\u306E\u5185\u5BB9\u3092\u51FA\u3059\u3002\u5F15\u6570\u306F\u4E26\u3073\u306E\u540D\u524D\uFF08\u7701\u7565\u3059\u308B\u3068\u5168\u4F53\uFF09" },
  args: {
    words: { type: "positional", required: false, description: "\u4E26\u3073\u306E\u540D\u524D" }
  },
  run({ rawArgs }) {
    process.exitCode = runHelp({ tool: "github", usage: "github <\u4E26\u3073> ... | github help [<\u4E26\u3073>]", writeJson, stderr }, rawArgs);
  }
});

// src/lib/common.ts
import fs2 from "node:fs";
import path2 from "node:path";
var REPO_RE = /^([A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?)\/([A-Za-z0-9._-]+)$/;
var TAG_RE = /^[A-Za-z0-9][A-Za-z0-9._\/+-]*$/;
var TARGET_RE = /^[A-Za-z0-9][A-Za-z0-9._\/+-]*$/;
function parseRepo(repo2) {
  const m = repo2.match(REPO_RE);
  if (!m || m[2] === "." || m[2] === ".." || m[2].endsWith(".git")) throw new UsageError(`repo \u306F owner/name \u306E\u5F62: ${repo2}`);
  return { owner: m[1], name: m[2], full: `${m[1]}/${m[2]}` };
}
function checkTag(tag) {
  if (!TAG_RE.test(tag)) throw new UsageError(`tag \u306E\u5F62\u304C\u4E0D\u6B63: ${tag}`);
  return tag;
}
function checkTarget(target) {
  if (target !== void 0 && !TARGET_RE.test(target)) throw new UsageError(`target\uFF08branch \u304B commit\uFF09\u306E\u5F62\u304C\u4E0D\u6B63: ${target}`);
  return target;
}
function checkVisibility(value, allowed) {
  const v = value === void 0 ? "private" : value;
  if (!allowed.includes(v)) throw new UsageError(`visibility \u306F ${allowed.join(" \u304B ")}: ${v}`);
  return v;
}
function checkDescription(value) {
  if (value !== void 0 && /[\0]/.test(value)) throw new UsageError("description \u306B NUL \u306F\u4F7F\u3048\u306A\u3044");
  return value;
}
function readNotes(notesFile, cwd) {
  if (notesFile === void 0) return null;
  const abs = path2.resolve(cwd, notesFile);
  let st;
  try {
    st = fs2.statSync(abs);
  } catch {
    throw new UsageError(`notes \u306E file \u304C\u7121\u3044: ${abs}`);
  }
  if (!st.isFile()) throw new UsageError(`notes \u306F file \u3067\u306A\u3051\u308C\u3070\u306A\u3089\u306A\u3044: ${abs}`);
  return { abs, text: fs2.readFileSync(abs, "utf8") };
}
function resolveAssets(assets, cwd) {
  if (assets === void 0 || assets === "") return [];
  const out = [];
  for (const raw of assets.split(",")) {
    const p = raw.trim();
    if (p === "") continue;
    const abs = path2.resolve(cwd, p);
    let st;
    try {
      st = fs2.statSync(abs);
    } catch {
      throw new UsageError(`asset \u304C\u7121\u3044: ${abs}`);
    }
    if (!st.isFile()) throw new UsageError(`asset \u306F file \u3067\u306A\u3051\u308C\u3070\u306A\u3089\u306A\u3044: ${abs}`);
    if (abs.includes("#")) throw new UsageError(`asset \u306E path \u306B # \u306F\u4F7F\u3048\u306A\u3044\uFF08gh \u306E label \u306E\u533A\u5207\u308A\u3068\u6DF7\u3056\u308B\uFF09: ${abs}`);
    out.push(abs);
  }
  return out;
}

// src/lib/proc.ts
import { spawn } from "node:child_process";
import fs3 from "node:fs";
import path3 from "node:path";
function isExecutableFile(p) {
  try {
    if (!fs3.statSync(p).isFile()) return false;
    fs3.accessSync(p, fs3.constants.X_OK);
    return true;
  } catch {
    return false;
  }
}
function which(cmd, env = process.env) {
  for (const dir of (env.PATH || "").split(path3.delimiter)) {
    if (!dir) continue;
    const p = path3.join(dir, cmd);
    if (isExecutableFile(p)) return p;
  }
  return null;
}
var MAX_OUTPUT = 4 * 1024 * 1024;
function run(cmd, args3, { cwd, env, input, timeout = 9 * 6e4 } = {}) {
  return new Promise((resolve) => {
    let child;
    try {
      child = spawn(cmd, args3, { cwd, env, stdio: [input === void 0 ? "ignore" : "pipe", "pipe", "pipe"] });
    } catch (error) {
      resolve({ status: null, signal: null, stdout: "", stderr: "", error, timedOut: false });
      return;
    }
    let stdout = "";
    let stderr2 = "";
    let timedOut = false;
    const take = (cur, chunk) => cur.length >= MAX_OUTPUT ? cur : (cur + chunk).slice(0, MAX_OUTPUT);
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (c) => stdout = take(stdout, c));
    child.stderr.on("data", (c) => stderr2 = take(stderr2, c));
    const timer = setTimeout(() => {
      timedOut = true;
      child.kill("SIGTERM");
    }, timeout);
    if (input !== void 0) {
      child.stdin.on("error", () => {
      });
      child.stdin.end(input);
    }
    child.on("error", (error) => {
      clearTimeout(timer);
      resolve({ status: null, signal: null, stdout, stderr: stderr2, error, timedOut });
    });
    child.on("close", (status, signal) => {
      clearTimeout(timer);
      resolve({ status, signal, stdout, stderr: stderr2, error: null, timedOut });
    });
  });
}
function firstLines(text, n = 5) {
  return String(text || "").split("\n").map((s) => s.trim()).filter((s) => s !== "").slice(0, n).join("\n").slice(0, 1e3);
}

// src/github/lib/github.ts
var URL_RE = /https?:\/\/[^\s'"<>]+/;
function ghEnv(env) {
  return { ...env, GH_PROMPT_DISABLED: "1", NO_COLOR: "1", GH_NO_UPDATE_NOTIFIER: "1" };
}
async function runGh(args3, ctx) {
  const gh = which("gh", ctx.env);
  if (!gh) throw new EnvError("gh \u304C PATH \u306B\u7121\u3044");
  return run(gh, args3, { env: ghEnv(ctx.env), cwd: ctx.cwd });
}
function failure(r, what, ctx) {
  const why = r.timedOut ? "\u6642\u9593\u5207\u308C" : r.error ? r.error.code || r.error.message : `gh \u304C\u7D42\u4E86 code ${r.status}`;
  const detail = firstLines(ctx.redact(r.stderr || r.stdout));
  return ctx.redact(`${what}\u304C\u5931\u6557: ${why}${detail ? "\n" + detail : ""}`);
}
function findUrl(r, ctx) {
  const m = r.stdout.match(URL_RE) || r.stderr.match(URL_RE);
  return m ? ctx.redact(m[0]) : null;
}
async function repoCreate(values, ctx) {
  const repo2 = parseRepo(values.repo);
  const visibility = checkVisibility(values.visibility, ["public", "private", "internal"]);
  checkDescription(values.description);
  const args3 = ["repo", "create", repo2.full, `--${visibility}`];
  if (values.description !== void 0) args3.push(`--description=${values.description}`);
  ctx.stderr.write(`publish: github repo create: ${repo2.full}\uFF08${visibility}\uFF09
`);
  const r = await runGh(args3, ctx);
  if (r.error || r.status !== 0 || r.timedOut) {
    return { exitCode: 1, result: { ok: false, repo: repo2.full, visibility, error: failure(r, "repo \u306E\u4F5C\u6210", ctx) } };
  }
  const url = findUrl(r, ctx);
  return { exitCode: 0, result: { ok: true, repo: repo2.full, visibility, url } };
}
async function releaseCreate(values, ctx) {
  const repo2 = parseRepo(values.repo);
  const tag = checkTag(values.tag);
  checkTarget(values.target);
  const notes = readNotes(values.notesFile, ctx.cwd);
  const assets = resolveAssets(values.assets, ctx.cwd);
  const title = values.title !== void 0 ? values.title : tag;
  const args3 = ["release", "create", tag, ...assets, `--repo=${repo2.full}`, `--title=${title}`];
  args3.push(notes ? `--notes-file=${notes.abs}` : "--notes=");
  if (values.target !== void 0) args3.push(`--target=${values.target}`);
  if (values.draft) args3.push("--draft");
  if (values.prerelease) args3.push("--prerelease");
  ctx.stderr.write(`publish: github release create: ${repo2.full} ${tag}\uFF08asset ${assets.length} \u4EF6\uFF09
`);
  const r = await runGh(args3, ctx);
  const base = { repo: repo2.full, tag, draft: values.draft, prerelease: values.prerelease, assets };
  if (r.error || r.status !== 0 || r.timedOut) {
    return { exitCode: 1, result: { ok: false, ...base, error: failure(r, "release \u306E\u4F5C\u6210", ctx) } };
  }
  const url = findUrl(r, ctx);
  return { exitCode: 0, result: { ok: true, ...base, url } };
}

// src/github/command/repo/create.ts
var args = {
  visibility: { type: "string", description: "\u516C\u958B\u7BC4\u56F2\uFF08public\u30FBprivate\u30FBinternal\uFF09\u3002\u7701\u7565\u6642\u306F private" },
  description: { type: "string", description: "repo \u306E\u8AAC\u660E" },
  repo: { type: "positional", required: true, description: "owner/name" }
};
var create = defineCommand({
  meta: { name: "create", description: "host \u306E gh \u306E CLI\uFF08gh repo create\uFF09\u3067 GitHub \u306E repo \u3092\u4F5C\u308B\u3002\u8A8D\u8A3C\u306F host \u306E gh \u306E\u8A8D\u8A3C\u3092\u305D\u306E\u307E\u307E\u4F7F\u3046\u3002\u516C\u958B\u7BC4\u56F2\u306E\u65E2\u5B9A\u306F private\u3002" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    await runLeaf("github", (ctx) => repoCreate(values, ctx));
  }
});

// src/github/command/repo/index.ts
var repo = defineCommand({
  meta: { name: "repo", description: "repo \u306E\u64CD\u4F5C" },
  subCommands: { create }
});

// src/github/command/release/create.ts
var args2 = {
  title: { type: "string", description: "release \u306E\u984C\u3002\u7701\u7565\u6642\u306F tag" },
  notesFile: { type: "string", description: "release \u306E\u672C\u6587\u306E file \u306E path\u3002\u7701\u7565\u6642\u306F\u7A7A" },
  target: { type: "string", description: "tag \u304C\u7121\u3044\u6642\u306B\u305D\u306E tag \u3092\u4F5C\u308B branch \u304B commit\u3002\u7701\u7565\u6642\u306F repo \u306E\u65E2\u5B9A" },
  draft: { type: "boolean", description: "\u4E0B\u66F8\u304D\u306E release \u306B\u3059\u308B" },
  prerelease: { type: "boolean", description: "prerelease \u306B\u3059\u308B" },
  assets: { type: "string", description: "\u6DFB\u4ED8\u3059\u308B file \u306E path \u3092 , \u3067\u533A\u5207\u308B\uFF08\u76F8\u5BFE path \u306F cwd \u304B\u3089\u3002path \u306B , \u3068 # \u306F\u4F7F\u3048\u306A\u3044\uFF09" },
  repo: { type: "positional", required: true, description: "owner/name" },
  tag: { type: "positional", required: true, description: "release \u306E tag\uFF08- \u3067\u59CB\u3081\u306A\u3044\uFF09" }
};
var create2 = defineCommand({
  meta: { name: "create", description: "host \u306E gh \u306E CLI\uFF08gh release create\uFF09\u3067 GitHub \u306E release \u3092\u4F5C\u308B\uFF08tag\u30FB\u984C\u30FB\u672C\u6587\u306E file\u30FBtarget\u30FBdraft\u30FBprerelease\u30FBasset \u306E\u6DFB\u4ED8\uFF09\u3002\u8A8D\u8A3C\u306F host \u306E gh \u306E\u8A8D\u8A3C\u3092\u305D\u306E\u307E\u307E\u4F7F\u3046\u3002" },
  args: args2,
  async run({ args: parsed }) {
    const values = valuesOf(args2, parsed);
    await runLeaf("github", (ctx) => releaseCreate(values, ctx));
  }
});

// src/github/command/release/index.ts
var release = defineCommand({
  meta: { name: "release", description: "release \u306E\u64CD\u4F5C" },
  subCommands: { create: create2 }
});

// src/lib/stdin.ts
async function readStdinText(stream = process.stdin, maxBytes = 64 * 1024) {
  if (stream.isTTY) throw new UsageError("\u5024\u306F stdin \u3067\u6E21\u3059\uFF08\u7AEF\u672B\u304B\u3089\u306E\u5165\u529B\u306F\u53D7\u3051\u306A\u3044\uFF09");
  const chunks = [];
  let size = 0;
  for await (const chunk of stream) {
    const b = Buffer.isBuffer(chunk) ? chunk : Buffer.from(String(chunk), "utf8");
    size += b.length;
    if (size > maxBytes) throw new UsageError(`stdin \u306E\u5165\u529B\u304C\u5927\u304D\u3059\u304E\u308B\uFF08\u4E0A\u9650 ${maxBytes} byte\uFF09`);
    chunks.push(b);
  }
  return Buffer.concat(chunks).toString("utf8");
}

// src/github/lib/registration.ts
import crypto from "node:crypto";
var REQUEST_TIMEOUT_MS = 3e4;
var PER_PAGE = 100;
var MAX_PAGES = 50;
var DEFAULT_API_VERSION = "2022-11-28";
var CREDENTIAL_KIND = "github-app-user-token";
var LEVEL = { read: 1, write: 2, admin: 3 };
var FEATURES = {
  "repo.create": {
    label: "repository \u3092\u4F5C\u308B",
    permissions: { administration: "write", metadata: "read" }
  },
  "release.create": {
    label: "release \u3092\u4F5C\u308B",
    permissions: { contents: "write", metadata: "read" }
  }
};
var failed = (reason) => ({ kind: "failed", reason });
var isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText = (v) => typeof v === "string" && v !== "";
var isId = (v) => typeof v === "number" && Number.isSafeInteger(v) && v > 0;
function baseOf(value) {
  if (!isText(value)) return void 0;
  let u;
  try {
    u = new URL(value);
  } catch {
    return void 0;
  }
  if (u.protocol !== "http:" && u.protocol !== "https:") return void 0;
  if (u.username !== "" || u.password !== "" || u.search !== "" || u.hash !== "") return void 0;
  return `${u.origin}${u.pathname.replace(/\/+$/, "")}`;
}
function normalizeLogin(login) {
  return login.replace(/[A-Z]/g, (c) => c.toLowerCase());
}
function permitsAll(have, features) {
  if (!isObject(have)) return false;
  for (const f of features) {
    for (const [name, need] of Object.entries(FEATURES[f].permissions)) {
      const got = have[name];
      if (typeof got !== "string" || !(LEVEL[got] >= LEVEL[need])) return false;
    }
  }
  return true;
}
function base64url(buf) {
  return buf.toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
function challengeOf(verifier) {
  return base64url(crypto.createHash("sha256").update(verifier).digest());
}
function rfc3339(ms) {
  return new Date(ms).toISOString().replace(/\.\d{3}Z$/, "Z");
}
async function appConfig(deps) {
  const c = await deps.resolveAppConfig();
  if (!isObject(c)) return void 0;
  const web = baseOf(deps.endpoints?.web);
  const api = baseOf(deps.endpoints?.api);
  if (web === void 0 || api === void 0) return void 0;
  if (!isText(c.slug) || !/^[A-Za-z0-9][A-Za-z0-9-]*$/.test(c.slug)) return void 0;
  if (!isText(c.clientId) || !isText(c.clientSecret) || !isText(c.callbackUrl)) return void 0;
  if (c.callbackUrl.includes("#")) return void 0;
  if (!isObject(c.permissions)) return void 0;
  if (c.apiVersion !== void 0 && !isText(c.apiVersion)) return void 0;
  return {
    slug: c.slug,
    client_id: c.clientId,
    client_secret: c.clientSecret,
    callback_url: c.callbackUrl,
    web,
    api,
    api_version: c.apiVersion ?? DEFAULT_API_VERSION,
    permissions: c.permissions
  };
}
async function call(deps, url, init) {
  const f = deps.fetch ?? fetch;
  try {
    const res = await f(url, { ...init, redirect: "manual", signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS) });
    const text = await res.text();
    let data;
    try {
      data = JSON.parse(text);
    } catch {
      data = void 0;
    }
    return { status: res.status, data };
  } catch {
    return void 0;
  }
}
function apiGet(deps, cfg, token, pathAndQuery) {
  return call(deps, `${cfg.api}${pathAndQuery}`, {
    method: "GET",
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: "application/vnd.github+json",
      "X-GitHub-Api-Version": cfg.api_version
    }
  });
}
function featuresOf(value) {
  const list = typeof value === "string" ? [value] : value;
  if (!Array.isArray(list) || list.length === 0) return void 0;
  if (!list.every((f) => typeof f === "string" && Object.hasOwn(FEATURES, f))) return void 0;
  return [...new Set(list)].sort();
}
function contextOf(context, phase) {
  return isObject(context) && context.v === 1 && context.phase === phase ? context : void 0;
}
async function begin(req, deps) {
  const { input, context } = req;
  if (!isObject(input) || !isObject(context)) return failed("invalid_input");
  if (Object.keys(input).length !== 0) return failed("invalid_input");
  const cfg = await appConfig(deps);
  if (!cfg) return failed("app_config_missing");
  if (!isText(context.callbackUrl)) return failed("app_config_missing");
  if (cfg.callback_url !== context.callbackUrl) return failed("callback_mismatch");
  return {
    kind: "input",
    screen: {
      title: "GitHub \u3067\u5229\u7528\u3059\u308B\u6A5F\u80FD",
      fields: [
        {
          name: "features",
          label: "\u5229\u7528\u3059\u308B\u6A5F\u80FD",
          type: "multiselect",
          required: true,
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label }))
        }
      ]
    },
    context: { v: 1, phase: "features" }
  };
}
async function resumeFeatures(req, event, deps) {
  const start = req.start;
  if (!isObject(start) || !isText(start.state)) return failed("invalid_input");
  const features = featuresOf(isObject(event.values) ? event.values.features : void 0);
  if (!features) return failed("invalid_feature_selection");
  const cfg = await appConfig(deps);
  if (!cfg) return failed("app_config_missing");
  if (cfg.callback_url !== start.callbackUrl) return failed("callback_mismatch");
  if (!permitsAll(cfg.permissions, features)) return failed("feature_not_permitted");
  const query = new URLSearchParams({ state: start.state });
  return {
    kind: "interaction",
    url: `${cfg.web}/apps/${cfg.slug}/installations/new?${query.toString()}`,
    wait: { type: "callback" },
    context: { v: 1, phase: "setup", features }
  };
}
async function resumeSetup(req, ctx, event, deps) {
  const features = featuresOf(ctx.features);
  const start = req.start;
  if (!features || !isObject(start) || !isText(start.state)) return failed("invalid_input");
  const params = event.params;
  if (!isObject(params)) return failed("callback_invalid");
  if (typeof params.installation_id !== "string" || !/^[1-9]\d{0,15}$/.test(params.installation_id)) return failed("callback_invalid");
  const installation_id = Number(params.installation_id);
  const cfg = await appConfig(deps);
  if (!cfg) return failed("app_config_missing");
  if (cfg.callback_url !== start.callbackUrl) return failed("callback_mismatch");
  const code_verifier = base64url(crypto.randomBytes(48));
  const query = new URLSearchParams({
    client_id: cfg.client_id,
    redirect_uri: cfg.callback_url,
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: "S256"
  });
  return {
    kind: "interaction",
    url: `${cfg.web}/login/oauth/authorize?${query.toString()}`,
    wait: { type: "callback" },
    context: { v: 1, phase: "oauth", features, installation_id, code_verifier, redirect_uri: cfg.callback_url }
  };
}
async function verify(deps, cfg, token, installationId, features) {
  let inst;
  for (let page = 1; page <= MAX_PAGES && !inst; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.installations)) return { reason: "verification_failed" };
    const list = res.data.installations;
    inst = list.find((i) => isObject(i) && i.id === installationId);
    if (list.length < PER_PAGE) break;
  }
  if (!inst) return { reason: "installation_not_found" };
  if (inst.suspended_at !== null && inst.suspended_at !== void 0) return { reason: "installation_suspended" };
  const account = inst.account;
  if (!isObject(account) || !isText(account.login) || !isId(account.id) || !isText(account.type)) return { reason: "verification_failed" };
  const selection = inst.repository_selection;
  if (selection !== "all" && selection !== "selected") return { reason: "verification_failed" };
  if (!permitsAll(inst.permissions, features)) return { reason: "permission_missing" };
  const repositories = [];
  if (selection === "all") {
    const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=1&page=1`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.repositories)) return { reason: "verification_failed" };
  }
  if (selection === "selected") {
    let done = false;
    for (let page = 1; page <= MAX_PAGES && !done; page++) {
      const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=${PER_PAGE}&page=${page}`);
      if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.repositories)) return { reason: "verification_failed" };
      for (const r of res.data.repositories) {
        if (!isObject(r) || !isId(r.id) || !isText(r.full_name)) return { reason: "verification_failed" };
        repositories.push({ id: r.id, fullName: r.full_name });
      }
      done = res.data.repositories.length < PER_PAGE;
    }
    if (!done) return { reason: "verification_failed" };
  }
  return { account: { login: account.login, id: account.id, type: account.type }, repositorySelection: selection, repositories };
}
var isSeconds = (v) => typeof v === "number" && Number.isFinite(v) && v > 0;
async function resumeOauth(ctx, event, deps) {
  const features = featuresOf(ctx.features);
  const { installation_id, code_verifier, redirect_uri } = ctx;
  if (!features || !isId(installation_id) || !isText(code_verifier) || !isText(redirect_uri)) return failed("invalid_input");
  const params = event.params;
  if (!isObject(params)) return failed("callback_invalid");
  if (params.error !== void 0) return failed("authorization_denied");
  if (!isText(params.code)) return failed("callback_invalid");
  const cfg = await appConfig(deps);
  if (!cfg) return failed("app_config_missing");
  if (cfg.callback_url !== redirect_uri) return failed("callback_mismatch");
  const now = deps.now ?? Date.now;
  const body = new URLSearchParams({
    client_id: cfg.client_id,
    client_secret: cfg.client_secret,
    code: params.code,
    redirect_uri,
    code_verifier
  });
  const ex = await call(deps, `${cfg.web}/login/oauth/access_token`, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded", Accept: "application/json" },
    body: body.toString()
  });
  const received = now();
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed("exchange_failed");
  const t = ex.data;
  const access_token = t.access_token;
  deps.addSecret?.(access_token);
  if (isText(t.refresh_token)) deps.addSecret?.(t.refresh_token);
  if (!isSeconds(t.expires_in) || !isText(t.refresh_token) || !isSeconds(t.refresh_token_expires_in)) return failed("token_not_expiring");
  const v = await verify(deps, cfg, access_token, installation_id, features);
  if ("reason" in v) return failed(v.reason);
  const target = normalizeLogin(v.account.login);
  return {
    kind: "input",
    screen: {
      title: "GitHub \u306E\u767B\u9332\u5BFE\u8C61\u306E\u78BA\u8A8D",
      fields: [
        {
          name: "target",
          label: "\u767B\u9332\u3059\u308B\u5BFE\u8C61",
          type: "select",
          required: true,
          options: [{ value: target, label: `${v.account.login}\uFF08${v.account.type}\uFF09` }]
        }
      ]
    },
    context: {
      v: 1,
      phase: "confirm",
      features,
      installation_id,
      account_id: v.account.id,
      target,
      access_token,
      access_token_expires_at: received + t.expires_in * 1e3,
      refresh_token: t.refresh_token,
      refresh_token_expires_at: received + t.refresh_token_expires_in * 1e3
    }
  };
}
async function resumeConfirm(ctx, event, deps) {
  const features = featuresOf(ctx.features);
  const { installation_id, account_id, target, access_token, access_token_expires_at, refresh_token, refresh_token_expires_at } = ctx;
  if (!features || !isId(installation_id) || !isId(account_id) || !isText(target)) return failed("invalid_input");
  if (!isText(access_token) || !isText(refresh_token)) return failed("invalid_input");
  if (typeof access_token_expires_at !== "number" || typeof refresh_token_expires_at !== "number") return failed("invalid_input");
  deps.addSecret?.(access_token);
  deps.addSecret?.(refresh_token);
  const chosen = isObject(event.values) ? event.values.target : void 0;
  if (chosen !== target) return failed("invalid_target_selection");
  const cfg = await appConfig(deps);
  if (!cfg) return failed("app_config_missing");
  const v = await verify(deps, cfg, access_token, installation_id, features);
  if ("reason" in v) return failed(v.reason);
  if (v.account.id !== account_id || normalizeLogin(v.account.login) !== target) return failed("verification_failed");
  const verifiedAt = (deps.now ?? Date.now)();
  if (verifiedAt >= access_token_expires_at || verifiedAt >= refresh_token_expires_at) return failed("token_expired");
  return {
    kind: "completed",
    target,
    credentials: {
      kind: CREDENTIAL_KIND,
      accessToken: access_token,
      accessTokenExpiresAt: rfc3339(access_token_expires_at),
      refreshToken: refresh_token,
      refreshTokenExpiresAt: rfc3339(refresh_token_expires_at),
      installationId: installation_id,
      account: v.account,
      repositorySelection: v.repositorySelection,
      repositories: v.repositories,
      features,
      verifiedAt: rfc3339(verifiedAt)
    }
  };
}
function isRegistrationRequest(req) {
  if (!isObject(req)) return false;
  if (req.op === "begin") return isObject(req.input) && isObject(req.context);
  if (req.op === "resume") return isObject(req.event) && typeof req.event.type === "string" && Object.hasOwn(req, "context");
  return false;
}
async function handleRegistration(req, deps) {
  if (req.op === "begin") return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed("invalid_input");
  if (event.type === "input") {
    if (contextOf(req.context, "features")) return resumeFeatures(req, event, deps);
    const confirm = contextOf(req.context, "confirm");
    if (confirm) return resumeConfirm(confirm, event, deps);
    return failed("invalid_input");
  }
  if (event.type === "callback") {
    const setup = contextOf(req.context, "setup");
    if (setup) return resumeSetup(req, setup, event, deps);
    const oauth = contextOf(req.context, "oauth");
    if (oauth) return resumeOauth(oauth, event, deps);
    return failed("invalid_input");
  }
  return failed("invalid_input");
}

// src/github/lib/register.ts
var unsetAppConfig = () => void 0;
var GITHUB_ENDPOINTS = { web: "https://github.com", api: "https://api.github.com" };
var isObject2 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
function createGithubRegistration(opts) {
  const deps = {
    resolveAppConfig: opts.resolveAppConfig,
    ...opts.endpoints ? { endpoints: opts.endpoints } : {},
    ...opts.now ? { now: opts.now } : {},
    ...opts.fetch ? { fetch: opts.fetch } : {},
    ...opts.addSecret ? { addSecret: opts.addSecret } : {}
  };
  return {
    /** 順 1。start は共通側が渡す開始の情報（registrationId・state・callbackUrl）。 */
    beginRegistration(input, start) {
      return handleRegistration({ op: "begin", input, context: start }, deps);
    },
    /** 順 2 以降。req は { op: 'resume', event, context, start }。 */
    completeRegistration(req) {
      return handleRegistration({ ...isObject2(req) ? req : {}, op: "resume" }, deps);
    }
  };
}
function requestOf(text) {
  const raw = text.replace(/\r?\n$/, "");
  if (raw === "" || /[\r\n]/.test(raw)) throw new UsageError("stdin \u306F 1 \u884C\u306E JSON\uFF08\u767B\u9332\u306E\u8981\u6C42\uFF09\u3067\u6E21\u3059");
  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch {
    throw new UsageError("stdin \u304C JSON \u306E\u5F62\u3067\u306A\u3044");
  }
  if (!isRegistrationRequest(parsed)) throw new UsageError("stdin \u306E JSON \u304C\u767B\u9332\u306E\u8981\u6C42\u306E\u5F62\u3067\u306A\u3044");
  return parsed;
}
async function credentialRegister(io) {
  const text = await (io.readInput ?? (() => readStdinText()))();
  const req = requestOf(text);
  const reg = createGithubRegistration({
    resolveAppConfig: io.resolveAppConfig ?? unsetAppConfig,
    addSecret: io.addSecret,
    endpoints: io.endpoints ?? GITHUB_ENDPOINTS,
    ...io.fetch ? { fetch: io.fetch } : {},
    ...io.now ? { now: io.now } : {}
  });
  const step = req.op === "begin" ? await reg.beginRegistration(req.input, req.context) : await reg.completeRegistration(req);
  return { exitCode: EXIT.OK, step };
}

// src/github/command/credential/register.ts
var register = defineCommand({
  meta: { name: "register", description: "GitHub App \u306E\u63A5\u7D9A\u3092\u767B\u9332\u3059\u308B\u51E6\u7406\u306E 1 \u6BB5\u3092\u9032\u3081\u308B\uFF08\u767B\u9332\u5C02\u7528\u3002\u4FDD\u5B58\u306F\u3057\u306A\u3044\uFF09\u3002\u8981\u6C42\u306F stdin \u306E 1 \u884C\u306E JSON \u3067\u53D7\u3051\u3001\u6B21\u306E\u6BB5\u3092 stdout \u306E 1 \u884C\u306E JSON \u3067\u8FD4\u3059\u3002token\u30FBPAT \u306E\u5165\u529B\u306F\u53D7\u3051\u306A\u3044\u3002host \u306E\u8A8D\u8A3C\u306F\u4F7F\u308F\u306A\u3044\u3002" },
  args: {},
  async run() {
    const { exitCode, step } = await credentialRegister({ addSecret });
    process.stdout.write(JSON.stringify(step) + "\n");
    process.exitCode = exitCode;
  }
});

// src/github/command/credential/index.ts
var credential = defineCommand({
  meta: { name: "credential", description: "\u8CC7\u683C\u60C5\u5831\u306E\u767B\u9332\u306E\u64CD\u4F5C" },
  subCommands: { register }
});

// src/github/main.ts
var main = defineCommand({
  meta: {
    name: "github",
    version: "0.9.0",
    description: "GitHub \u306E repo \u3068 release \u3092\u4F5C\u308B\uFF08\u5B9F\u969B\u306B\u4F5C\u3089\u308C\u308B\uFF09\u3002host \u306E gh \u306E\u8A8D\u8A3C\u3092\u4F7F\u3046\u3002"
  },
  subCommands: { help, repo, release, credential }
});

// src/github/module.ts
var run2 = makeRun(main, "github");

// src/github/cli.ts
process.exitCode = await run2(process.argv.slice(2));
