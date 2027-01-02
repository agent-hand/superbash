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
  const redact3 = (text) => {
    let s = String(text);
    for (const v of [...set].sort((a, b) => b.length - a.length)) s = s.split(v).join("<secret>");
    for (const [re, to] of PATTERNS) s = s.replace(re, to);
    return s;
  };
  const redactDeep2 = (value) => {
    if (typeof value === "string") return redact3(value);
    if (Array.isArray(value)) return value.map(redactDeep2);
    if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, redactDeep2(v)]));
    return value;
  };
  return { add, redact: redact3, redactDeep: redactDeep2 };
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
  return async function run2(rawArgs) {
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

// src/github/lib/github.ts
import fs3 from "node:fs";
import path3 from "node:path";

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

// src/github/lib/github.ts
var API_HOST = "api.github.com";
var UPLOAD_HOST = "uploads.github.com";
var API_ORIGIN = `https://${API_HOST}`;
var API_VERSION = "2022-11-28";
var REQUEST_TIMEOUT_MS = 12e4;
var UPLOAD_TIMEOUT_MS = 9 * 6e4;
var CREDENTIAL_REF = "github";
var CREDENTIAL_KIND = "github-app-user-token";
var TYPE_ORG = "Organization";
var TYPE_USER = "User";
var REREGISTER = "\u767B\u9332\u3092\u3084\u308A\u76F4\u3059";
var GithubError = class extends Error {
  brief;
  constructor(message, brief) {
    super(message);
    this.brief = brief;
  }
};
var asciiLower = (s) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());
var enc = encodeURIComponent;
async function readCredentials(feature, owner, ctx, deps) {
  const env4 = (why) => ({ exitCode: EXIT.ENV, why });
  let text;
  try {
    text = await (deps.readStdin ? deps.readStdin() : readStdinText());
  } catch {
    return env4("stdin \u304B\u3089\u8CC7\u683C\u60C5\u5831\u3092\u8AAD\u3081\u306A\u3044");
  }
  if (typeof text !== "string") return env4("stdin \u304B\u3089\u8CC7\u683C\u60C5\u5831\u3092\u8AAD\u3081\u306A\u3044");
  const line = text.replace(/\r?\n$/, "");
  const multiLine = /[\r\n]/.test(line);
  let doc = null;
  let parsed = true;
  try {
    doc = JSON.parse(line);
  } catch {
    parsed = false;
  }
  const isObject6 = Boolean(doc) && typeof doc === "object" && !Array.isArray(doc);
  const c = isObject6 && doc.credentials && typeof doc.credentials === "object" && !Array.isArray(doc.credentials) ? doc.credentials : null;
  if (c) {
    ctx.addSecret(c.accessToken);
    ctx.addSecret(c.refreshToken);
  }
  if (multiLine) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C 1 \u884C\u306E JSON \u3067\u7121\u3044\uFF08\u8907\u6570\u884C\uFF09");
  if (!parsed) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C JSON \u3067\u7121\u3044");
  if (!isObject6) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C JSON \u306E object \u3067\u7121\u3044");
  if (doc.credentialRef !== CREDENTIAL_REF) return env4("\u8CC7\u683C\u60C5\u5831\u306E credentialRef \u304C github \u3067\u7121\u3044");
  if (!c) return env4("\u8CC7\u683C\u60C5\u5831\u306E credentials \u304C object \u3067\u7121\u3044");
  if (c.kind !== CREDENTIAL_KIND) return env4(`\u8CC7\u683C\u60C5\u5831\u306E kind \u304C ${CREDENTIAL_KIND} \u3067\u7121\u3044`);
  if (typeof c.accessToken !== "string" || c.accessToken === "") return env4("\u8CC7\u683C\u60C5\u5831\u306B accessToken \u304C\u7121\u3044");
  const account = c.account && typeof c.account === "object" ? c.account : null;
  if (!account || typeof account.login !== "string" || asciiLower(account.login) !== asciiLower(owner)) {
    return env4("\u8CC7\u683C\u60C5\u5831\u306E account \u304C\u5F15\u6570\u306E owner \u3068\u4E00\u81F4\u3057\u306A\u3044");
  }
  if (account.type !== TYPE_ORG && account.type !== TYPE_USER) return env4("\u8CC7\u683C\u60C5\u5831\u306E account.type \u304C\u500B\u4EBA\u3067\u3082 organization \u3067\u3082\u7121\u3044");
  if (!Array.isArray(c.features) || !c.features.includes(feature)) return env4(`\u8CC7\u683C\u60C5\u5831\u306E features \u306B ${feature} \u304C\u7121\u3044`);
  const exp = typeof c.accessTokenExpiresAt === "string" && c.accessTokenExpiresAt !== "" ? Date.parse(c.accessTokenExpiresAt) : NaN;
  if (!Number.isFinite(exp)) return { exitCode: EXIT.FAIL, why: `\u8CC7\u683C\u60C5\u5831\u306E\u671F\u9650\uFF08accessTokenExpiresAt\uFF09\u304C\u7121\u3044\u304B\u8AAD\u3081\u306A\u3044\u3002${REREGISTER}` };
  const now = deps.now ? deps.now() : Date.now();
  if (now >= exp) return { exitCode: EXIT.FAIL, why: `\u8CC7\u683C\u60C5\u5831\u306E\u671F\u9650\u304C\u5207\u308C\u3066\u3044\u308B\u3002${REREGISTER}` };
  return { token: c.accessToken, accountType: account.type };
}
function responseDetail(data, text, ctx) {
  let msg = "";
  if (data && typeof data === "object") {
    if (typeof data.message === "string") msg = data.message;
    if (Array.isArray(data.errors)) {
      const codes = data.errors.map((e) => e && typeof e === "object" ? e.code || e.message : e).filter((v) => typeof v === "string");
      if (codes.length) msg += `\uFF08${codes.join(", ")}\uFF09`;
    }
  } else if (typeof text === "string") {
    msg = text;
  }
  return ctx.redact(msg).split("\n").slice(0, 3).join("\n").slice(0, 300).trim();
}
function client(token, ctx, deps) {
  const doFetch = deps.fetch || fetch;
  return async function call2(method, url, { json, binary, timeout = REQUEST_TIMEOUT_MS } = {}) {
    const u = new URL(url);
    if (u.protocol !== "https:" || u.host !== API_HOST && u.host !== UPLOAD_HOST || u.username || u.password) {
      throw new GithubError("\u5B9B\u5148\u304C GitHub \u306E\u56FA\u5B9A\u306E host \u3067\u7121\u3044\uFF08request \u3092\u9001\u3089\u306A\u3044\uFF09", "\u5B9B\u5148\u304C GitHub \u306E\u56FA\u5B9A\u306E host \u3067\u7121\u3044");
    }
    const label = `${method} ${u.pathname}`;
    const headers = { Authorization: `Bearer ${token}`, Accept: "application/vnd.github+json", "X-GitHub-Api-Version": API_VERSION, "User-Agent": "superbash-github" };
    let body;
    if (json !== void 0) {
      headers["Content-Type"] = "application/json";
      body = JSON.stringify(json);
    } else if (binary !== void 0) {
      headers["Content-Type"] = "application/octet-stream";
      headers["Content-Length"] = String(binary.length);
      body = binary;
    }
    let res;
    let text;
    try {
      res = await doFetch(u.href, { method, headers, body, redirect: "manual", signal: AbortSignal.timeout(timeout) });
      text = await res.text();
    } catch (e) {
      const timedOut = Boolean(e) && (e.name === "TimeoutError" || e.name === "AbortError");
      const why = timedOut ? "\u6642\u9593\u5207\u308C" : `\u63A5\u7D9A\u3067\u304D\u306A\u3044: ${e && e.cause && e.cause.code || e && e.name || "error"}`;
      throw new GithubError(ctx.redact(`${label}: ${why}`), timedOut ? "\u6642\u9593\u5207\u308C" : "\u63A5\u7D9A\u3067\u304D\u306A\u3044");
    }
    let data = null;
    try {
      data = JSON.parse(text);
    } catch {
    }
    if (res.status >= 300) {
      const loc = res.status < 400 ? "\uFF08redirect \u306F\u8FFD\u308F\u306A\u3044\uFF09" : "";
      const hint = res.status === 401 ? `\uFF08\u8A8D\u8A3C\u306E\u8AA4\u308A\u3002${REREGISTER}\uFF09` : "";
      const brief = `HTTP ${res.status}${loc}${hint}`;
      throw new GithubError(ctx.redact(`${label}: ${brief} ${responseDetail(data, text, ctx)}`.trim()), brief);
    }
    return data;
  };
}
var webUrl = (data, ctx) => data && typeof data.html_url === "string" && data.html_url !== "" ? ctx.redact(data.html_url) : null;
async function repoCreate(values, ctx, deps = {}) {
  const repo2 = parseRepo(values.repo);
  const visibility = checkVisibility(values.visibility, ["public", "private", "internal"]);
  checkDescription(values.description);
  const base = { repo: repo2.full, visibility };
  const fail = (exitCode, why) => ({ exitCode, result: { ok: false, ...base, error: ctx.redact(`repo \u306E\u4F5C\u6210\u304C\u5931\u6557: ${why}`) } });
  const cred = await readCredentials("repo.create", repo2.owner, ctx, deps);
  ctx.stderr.write(`publish: github repo create: ${repo2.full}\uFF08${visibility}\uFF09
`);
  if (!cred.token) return fail(cred.exitCode, cred.why);
  const api = client(cred.token, ctx, deps);
  const org = cred.accountType === TYPE_ORG;
  const payload = org ? { name: repo2.name, visibility } : { name: repo2.name, private: visibility !== "public" };
  if (!org && visibility === "internal") payload.visibility = "internal";
  if (values.description !== void 0) payload.description = values.description;
  try {
    const data = await api("POST", org ? `${API_ORIGIN}/orgs/${enc(repo2.owner)}/repos` : `${API_ORIGIN}/user/repos`, { json: payload });
    if (data && typeof data.visibility === "string" && data.visibility !== visibility) {
      return fail(EXIT.FAIL, `GitHub \u304C ${visibility} \u3067\u4F5C\u3089\u306A\u304B\u3063\u305F\uFF08\u4F5C\u3089\u308C\u305F repo \u306E\u516C\u958B\u7BC4\u56F2: ${data.visibility}\uFF09`);
    }
    return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(data, ctx) } };
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, e.message);
  }
}
function uploadBase(release2) {
  if (!release2 || typeof release2.upload_url !== "string") return null;
  const i = release2.upload_url.indexOf("{");
  let u;
  try {
    u = new URL(i > 0 ? release2.upload_url.slice(0, i) : release2.upload_url);
  } catch {
    return null;
  }
  if (u.protocol !== "https:" || u.host !== UPLOAD_HOST || u.username || u.password) return null;
  u.search = "";
  u.hash = "";
  return u;
}
async function releaseCreate(values, ctx, deps = {}) {
  const repo2 = parseRepo(values.repo);
  const tag = checkTag(values.tag);
  checkTarget(values.target);
  const notes = readNotes(values.notesFile, ctx.cwd);
  const assets = resolveAssets(values.assets, ctx.cwd);
  const base = { repo: repo2.full, tag, draft: values.draft, prerelease: values.prerelease, assets };
  const fail = (exitCode, why) => ({ exitCode, result: { ok: false, ...base, error: ctx.redact(`release \u306E\u4F5C\u6210\u304C\u5931\u6557: ${why}`) } });
  const cred = await readCredentials("release.create", repo2.owner, ctx, deps);
  ctx.stderr.write(`publish: github release create: ${repo2.full} ${tag}\uFF08asset ${assets.length} \u4EF6\uFF09
`);
  if (!cred.token) return fail(cred.exitCode, cred.why);
  const api = client(cred.token, ctx, deps);
  const releases = `${API_ORIGIN}/repos/${enc(repo2.owner)}/${enc(repo2.name)}/releases`;
  const draftWhileUploading = assets.length > 0 && !values.draft;
  const payload = {
    tag_name: tag,
    name: values.title !== void 0 ? values.title : tag,
    body: notes ? notes.text : "",
    draft: draftWhileUploading ? true : Boolean(values.draft),
    prerelease: Boolean(values.prerelease)
  };
  if (values.target !== void 0) payload.target_commitish = values.target;
  let release2;
  try {
    release2 = await api("POST", releases, { json: payload });
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, e.message);
  }
  if (assets.length === 0) return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(release2, ctx) } };
  const id = release2 && Number.isSafeInteger(release2.id) && release2.id > 0 ? release2.id : null;
  const cleanup = async () => {
    if (!draftWhileUploading) return "--draft \u3067\u4F5C\u3063\u305F release \u306F\u6B8B\u3063\u3066\u3044\u308B";
    if (id === null) return "\u4ECA\u56DE\u4F5C\u3063\u305F draft \u306F\u524A\u9664\u3067\u304D\u306A\u304B\u3063\u305F\uFF08release \u306E id \u304C\u5FDC\u7B54\u306B\u7121\u3044\uFF09";
    try {
      await api("DELETE", `${releases}/${id}`);
      return "\u4ECA\u56DE\u4F5C\u3063\u305F draft \u306F\u524A\u9664\u3057\u305F";
    } catch (e) {
      if (!(e instanceof GithubError)) throw e;
      return "\u4ECA\u56DE\u4F5C\u3063\u305F draft \u306F\u524A\u9664\u3067\u304D\u306A\u304B\u3063\u305F";
    }
  };
  const upload = uploadBase(release2);
  if (!upload) return fail(EXIT.FAIL, `asset \u306E\u6DFB\u4ED8\u5148\uFF08upload_url\uFF09\u304C https://${UPLOAD_HOST} \u3067\u7121\u3044\uFF08\u9001\u3089\u306A\u3044\uFF09\u3002${await cleanup()}`);
  for (const abs of assets) {
    const name = path3.basename(abs);
    try {
      const u = new URL(upload.href);
      u.searchParams.set("name", name);
      await api("POST", u.href, { binary: fs3.readFileSync(abs), timeout: UPLOAD_TIMEOUT_MS });
    } catch {
      return fail(EXIT.FAIL, `asset \u306E\u6DFB\u4ED8\u304C\u5931\u6557\u3002${await cleanup()}`);
    }
  }
  if (!draftWhileUploading) return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(release2, ctx) } };
  if (id === null) return fail(EXIT.FAIL, `\u516C\u958B\u3078\u306E\u66F4\u65B0\u304C\u5931\u6557: release \u306E id \u304C\u5FDC\u7B54\u306B\u7121\u3044\u3002${await cleanup()}`);
  try {
    const published = await api("PATCH", `${releases}/${id}`, { json: { draft: false } });
    return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(published, ctx) } };
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, `\u516C\u958B\u3078\u306E\u66F4\u65B0\u304C\u5931\u6557\u3002${await cleanup()}`);
  }
}

// src/github/command/repo/create.ts
var args = {
  visibility: { type: "string", description: "\u516C\u958B\u7BC4\u56F2\uFF08public\u30FBprivate\u30FBinternal\uFF09\u3002\u7701\u7565\u6642\u306F private" },
  description: { type: "string", description: "repo \u306E\u8AAC\u660E" },
  repo: { type: "positional", required: true, description: "owner/name" }
};
var create = defineCommand({
  meta: { name: "create", description: "GitHub \u306E REST API \u3067 GitHub \u306E repo \u3092\u4F5C\u308B\u3002\u8A8D\u8A3C\u306F\u767B\u9332\u6E08\u307F\u306E GitHub \u306E\u8CC7\u683C\u60C5\u5831\uFF08stdin \u306E JSON\uFF09\u3060\u3051\u3092\u4F7F\u3046\u3002\u516C\u958B\u7BC4\u56F2\u306E\u65E2\u5B9A\u306F private\u3002" },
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
  meta: { name: "create", description: "GitHub \u306E REST API \u3067 GitHub \u306E release \u3092\u4F5C\u308B\uFF08tag\u30FB\u984C\u30FB\u672C\u6587\u306E file\u30FBtarget\u30FBdraft\u30FBprerelease\u30FBasset \u306E\u6DFB\u4ED8\uFF09\u3002\u8A8D\u8A3C\u306F\u767B\u9332\u6E08\u307F\u306E GitHub \u306E\u8CC7\u683C\u60C5\u5831\uFF08stdin \u306E JSON\uFF09\u3060\u3051\u3092\u4F7F\u3046\u3002" },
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

// src/github/lib/registration.ts
import crypto2 from "node:crypto";

// src/github/lib/app.ts
var SLUG = /^[A-Za-z0-9][A-Za-z0-9-]*$/;
var LOGIN = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/;
var isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isToken = (v) => typeof v === "string" && v !== "" && !/[\s\u0000-\u001f\u007f]/.test(v);
var lower = (s) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());
function appOf(v) {
  if (!isObject(v)) return void 0;
  const { slug, clientId, clientSecret, ownerLogin } = v;
  if (typeof slug !== "string" || !SLUG.test(slug)) return void 0;
  if (!isToken(clientId) || !isToken(clientSecret)) return void 0;
  if (typeof ownerLogin !== "string" || !LOGIN.test(ownerLogin)) return void 0;
  return { slug, clientId, clientSecret, ownerLogin };
}
function discoveryOf(v) {
  if (!isObject(v)) return void 0;
  const { slug, clientId, clientSecret } = v;
  if (typeof slug !== "string" || !SLUG.test(slug) || !isToken(clientId) || !isToken(clientSecret)) return void 0;
  return { slug, clientId, clientSecret };
}
function existingOf(req) {
  if (!isObject(req) || !Object.hasOwn(req, "existing")) return { kind: "none" };
  const existing = req.existing;
  if (!isObject(existing) || !Object.hasOwn(existing, "registration")) return { kind: "invalid" };
  const registration = existing.registration;
  if (!isObject(registration)) return { kind: "invalid" };
  const saved = Object.hasOwn(registration, "discovery");
  const discovery = saved ? discoveryOf(registration.discovery) : void 0;
  if (saved && !discovery) return { kind: "invalid" };
  if (!Object.hasOwn(registration, "app")) return discovery ? { kind: "discovery", discovery } : { kind: "invalid" };
  const app = appOf(registration.app);
  return app ? { kind: "app", app, ...discovery ? { discovery } : {} } : { kind: "invalid" };
}
function registrationOf(app, discovery) {
  return {
    app: { slug: app.slug, clientId: app.clientId, clientSecret: app.clientSecret, ownerLogin: app.ownerLogin },
    ...discovery ? { discovery: { ...discovery } } : {}
  };
}
function installationFor(installations, slug) {
  if (!Array.isArray(installations)) return { kind: "none" };
  const ids = [];
  for (const i of installations) {
    if (!isObject(i) || i.app_slug !== slug) continue;
    const id = i.id;
    if (typeof id !== "number" || !Number.isSafeInteger(id) || id <= 0) continue;
    if (!ids.includes(id)) ids.push(id);
  }
  if (ids.length === 0) return { kind: "none" };
  if (ids.length === 1) return { kind: "one", id: ids[0] };
  return { kind: "many" };
}
function ownerMatches(app, accountLogin) {
  return typeof accountLogin === "string" && accountLogin !== "" && lower(accountLogin) === lower(app.ownerLogin);
}
function holds(value, secret) {
  if (typeof secret !== "string" || secret === "") return false;
  if (typeof value === "string") return value.includes(secret);
  if (Array.isArray(value)) return value.some((v) => holds(v, secret));
  if (isObject(value)) return Object.entries(value).some(([k, v]) => k.includes(secret) || holds(v, secret));
  return false;
}

// src/github/lib/lookup.ts
var PER_PAGE = 100;
var MAX_PAGES = 50;
var REVOKE_TRIES = 3;
var LOGIN2 = /^[A-Za-z0-9](?:[A-Za-z0-9_-]{0,38})$/;
var isObject2 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isId = (v) => typeof v === "number" && Number.isSafeInteger(v) && v > 0;
async function lookupOwners(io, token) {
  const owners = await readOwners(io, token);
  for (let i = 0; i < REVOKE_TRIES; i++) {
    if ((await io.revoke(token))?.status === 204) return owners;
  }
  return void 0;
}
async function readOwners(io, token) {
  const me = await io.get(token, "/user");
  if (!me || me.status !== 200) return void 0;
  const user = ownerOfAccount("User", me.data);
  if (!user) return void 0;
  const orgs = /* @__PURE__ */ new Map();
  for (let page = 1; page <= MAX_PAGES; page++) {
    const res = await io.get(token, `/user/memberships/orgs?state=active&per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !Array.isArray(res.data)) return void 0;
    for (const m of res.data) {
      if (!isObject2(m) || m.state !== "active") return void 0;
      const org = ownerOfAccount("Organization", m.organization);
      if (!org) return void 0;
      orgs.set(org.id, org);
    }
    if (res.data.length < PER_PAGE) {
      return [user, ...[...orgs.values()].sort((a, b) => a.login.toLowerCase() < b.login.toLowerCase() ? -1 : 1)];
    }
  }
  return void 0;
}
function ownerOfAccount(type, v) {
  if (!isObject2(v) || !isId(v.id) || typeof v.login !== "string" || !LOGIN2.test(v.login)) return void 0;
  return { type, id: v.id, login: v.login };
}
function ownerIn(v) {
  if (!isObject2(v) || v.type !== "User" && v.type !== "Organization") return void 0;
  return ownerOfAccount(v.type, v);
}
var ownerValue = (o) => `${o.type}:${o.id}`;
var ownerLabel = (o) => `${o.login}\uFF08${o.type === "User" ? "\u500B\u4EBA" : "Organization"}\uFF09`;

// src/github/lib/manifest.ts
import crypto from "node:crypto";
var LEVEL = { read: 1, write: 2, admin: 3 };
var CODE = /^[A-Za-z0-9_-]{1,200}$/;
var SLUG2 = /^[A-Za-z0-9][A-Za-z0-9-]*$/;
var isObject3 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText = (v) => typeof v === "string" && v !== "";
function manifestName(random, prefix = "superbash-") {
  const bytes = (random ? random() : crypto.randomBytes(4)).subarray(0, 4);
  return `${prefix}${bytes.toString("hex")}`;
}
function buildManifest(a) {
  return {
    name: a.name,
    url: a.url,
    redirect_url: a.callbackUrl,
    callback_urls: [a.callbackUrl],
    setup_url: a.callbackUrl,
    request_oauth_on_install: false,
    public: false,
    default_permissions: { ...a.permissions }
  };
}
function withState(path4, state) {
  const query = new URLSearchParams({ state });
  return `${path4}?${query.toString()}`;
}
function manifestAction(web, org, state) {
  const path4 = org === null ? `${web}/settings/apps/new` : `${web}/organizations/${org}/settings/apps/new`;
  return withState(path4, state);
}
function installUrl(web, slug, state) {
  return withState(`${web}/apps/${slug}/installations/new`, state);
}
function covers(have, required) {
  if (!isObject3(have) && Object.keys(required).length > 0) return false;
  for (const [name, need] of Object.entries(required)) {
    const got = isObject3(have) ? have[name] : void 0;
    if (typeof got !== "string" || !(LEVEL[got] >= LEVEL[need])) return false;
  }
  return true;
}
function redact2(add, data) {
  if (!add) return;
  for (const key of ["client_secret", "pem", "webhook_secret"]) {
    const v = data[key];
    if (typeof v === "string") add(v);
  }
}
async function convertManifest(a) {
  if (typeof a.code !== "string" || !CODE.test(a.code)) return { reason: "callback_invalid" };
  let res;
  try {
    res = await a.call(`${a.api}/app-manifests/${a.code}/conversions`, {
      method: "POST",
      headers: {
        Accept: "application/vnd.github+json",
        "X-GitHub-Api-Version": a.apiVersion
      }
    });
  } catch {
    return { reason: "exchange_failed" };
  }
  try {
    if (res && isObject3(res.data)) redact2(a.addSecret, res.data);
  } catch {
    return { reason: "exchange_failed" };
  }
  if (!res || res.status !== 201 || !isObject3(res.data)) return { reason: "exchange_failed" };
  const data = res.data;
  const owner = data.owner;
  if (!isText(data.slug) || !SLUG2.test(data.slug)) return { reason: "exchange_failed" };
  if (!isText(data.client_id) || !isText(data.client_secret)) return { reason: "exchange_failed" };
  if (!isObject3(owner) || !isText(owner.login)) return { reason: "exchange_failed" };
  if (!covers(data.permissions, a.required)) return { reason: "permission_missing" };
  return {
    app: {
      slug: data.slug,
      clientId: data.client_id,
      clientSecret: data.client_secret,
      ownerLogin: owner.login
    }
  };
}

// src/github/lib/registration.ts
var REQUEST_TIMEOUT_MS2 = 3e4;
var PER_PAGE2 = 100;
var MAX_PAGES2 = 50;
var CONTEXT_VERSION = 2;
var DEFAULT_API_VERSION = "2022-11-28";
var CREDENTIAL_KIND2 = "github-app-user-token";
var LEVEL2 = { read: 1, write: 2, admin: 3 };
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
var isObject4 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText2 = (v) => typeof v === "string" && v !== "";
var isId2 = (v) => typeof v === "number" && Number.isSafeInteger(v) && v > 0;
function baseOf(value) {
  if (!isText2(value)) return void 0;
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
  if (!isObject4(have)) return false;
  for (const f of features) {
    for (const [name, need] of Object.entries(FEATURES[f].permissions)) {
      const got = have[name];
      if (typeof got !== "string" || !(LEVEL2[got] >= LEVEL2[need])) return false;
    }
  }
  return true;
}
function permissionsFor(features) {
  const need = {};
  for (const f of features) {
    for (const [name, level] of Object.entries(FEATURES[f].permissions)) {
      if (need[name] === void 0 || LEVEL2[level] > LEVEL2[need[name]]) need[name] = level;
    }
  }
  return Object.fromEntries(Object.entries(need).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0));
}
function base64url(buf) {
  return buf.toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
function challengeOf(verifier) {
  return base64url(crypto2.createHash("sha256").update(verifier).digest());
}
function rfc3339(ms) {
  return new Date(ms).toISOString().replace(/\.\d{3}Z$/, "Z");
}
function configOf(deps) {
  const web = baseOf(deps.endpoints?.web);
  const api = baseOf(deps.endpoints?.api);
  if (web === void 0 || api === void 0) return void 0;
  const given = deps.endpoints?.home;
  const home = given === void 0 ? void 0 : baseOf(given);
  if (given !== void 0 && home === void 0) return void 0;
  return { web, api, home, api_version: DEFAULT_API_VERSION };
}
function callbackOf(value) {
  return isText2(value) && !value.includes("#") ? value : void 0;
}
function startOf(v) {
  if (!isObject4(v) || !isText2(v.state)) return { reason: "invalid_input" };
  const callbackUrl = callbackOf(v.callbackUrl);
  if (callbackUrl === void 0) return { reason: "app_config_missing" };
  return { state: v.state, callbackUrl };
}
async function call(deps, url, init) {
  const f = deps.fetch ?? fetch;
  try {
    const res = await f(url, { ...init, redirect: "manual", signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS2) });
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
  return isObject4(context) && context.v === CONTEXT_VERSION && context.phase === phase ? context : void 0;
}
function planOf(ctx) {
  if (ctx.reauth === true) return ctx.features === void 0 ? { features: null } : void 0;
  if (ctx.reauth !== void 0) return void 0;
  const features = featuresOf(ctx.features);
  return features ? { features } : void 0;
}
var carry = (plan) => plan.features ? { features: plan.features } : { reauth: true };
function appIn(ctx, deps) {
  const app = appOf(ctx.app);
  if (app) deps.addSecret?.(app.clientSecret);
  return app;
}
function authorizeUrl(cfg, clientId, start) {
  const code_verifier = base64url(crypto2.randomBytes(48));
  const query = new URLSearchParams({
    client_id: clientId,
    redirect_uri: start.callbackUrl,
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: "S256"
  });
  return { url: `${cfg.web}/login/oauth/authorize?${query.toString()}`, code_verifier };
}
function authorize(cfg, app, start, rest) {
  const { url, code_verifier } = authorizeUrl(cfg, app.clientId, start);
  return {
    kind: "interaction",
    url,
    wait: { type: "callback" },
    context: { v: CONTEXT_VERSION, phase: "oauth", ...rest, app: registrationOf(app).app, code_verifier, redirect_uri: start.callbackUrl }
  };
}
function exchange(deps, cfg, app, code, redirect_uri, code_verifier) {
  return call(deps, `${cfg.web}/login/oauth/access_token`, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded", Accept: "application/json" },
    body: new URLSearchParams({ client_id: app.clientId, client_secret: app.clientSecret, code, redirect_uri, code_verifier }).toString()
  });
}
async function begin(req, deps) {
  const { input, context } = req;
  if (!isObject4(input) || !isObject4(context)) return failed("invalid_input");
  if (Object.keys(input).length !== 0) return failed("invalid_input");
  const existing = existingOf(req);
  if (existing.kind === "invalid") return failed("invalid_input");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const callbackUrl = callbackOf(context.callbackUrl);
  if (callbackUrl === void 0) return failed("app_config_missing");
  if (!isText2(context.state)) return failed("invalid_input");
  const start = { state: context.state, callbackUrl };
  if (existing.kind === "app") {
    deps.addSecret?.(existing.app.clientSecret);
    if (existing.discovery) deps.addSecret?.(existing.discovery.clientSecret);
    return authorize(cfg, existing.app, start, { reauth: true, ...existing.discovery ? { discovery: existing.discovery } : {} });
  }
  if (existing.kind === "discovery") {
    deps.addSecret?.(existing.discovery.clientSecret);
    return chooseDiscovery("GitHub \u306E\u767B\u9332\u3092\u7D9A\u3051\u308B", existing.discovery);
  }
  return createDiscovery(deps, cfg, start);
}
function chooseDiscovery(title, discovery) {
  return {
    kind: "input",
    screen: {
      title,
      fields: [
        {
          name: "app",
          label: `\u4E00\u89A7\u7528 App\uFF08${discovery.slug}\uFF09`,
          type: "select",
          required: true,
          display: "list",
          options: [
            { value: "reuse", label: "\u4F5C\u6210\u6E08\u307F\u306E App \u3092\u4F7F\u3046" },
            { value: "recreate", label: "App \u3092\u4F5C\u308A\u76F4\u3059\uFF08GitHub \u3067\u524A\u9664\u3057\u305F\u6642\u3060\u3051\uFF09" }
          ]
        }
      ],
      submitLabel: "GitHub \u3078\u9032\u3080"
    },
    context: { v: CONTEXT_VERSION, phase: "discovery-choice", discovery }
  };
}
function resumeDiscoveryChoice(req, ctx, event, deps) {
  const start = startOf(req.start);
  if ("reason" in start) return failed(start.reason);
  const discovery = discoveryOf(ctx.discovery);
  if (!discovery) return failed("invalid_input");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const values = isObject4(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === "app")) return failed("invalid_input");
  if (values.app === "reuse") return authorizeDiscovery(deps, cfg, discovery, start);
  return values.app === "recreate" ? createDiscovery(deps, cfg, start) : failed("invalid_input");
}
function createDiscovery(deps, cfg, start) {
  if (cfg.home === void 0) return failed("app_config_missing");
  const { callbackUrl } = start;
  const manifest = buildManifest({ name: manifestName(deps.random, "superbash-list-"), url: cfg.home, callbackUrl, permissions: {} });
  return {
    kind: "interaction",
    url: manifestAction(cfg.web, null, start.state),
    post: { fields: { manifest: JSON.stringify(manifest) } },
    autoSubmit: true,
    wait: { type: "callback" },
    context: { v: CONTEXT_VERSION, phase: "discovery-manifest" }
  };
}
function authorizeDiscovery(deps, cfg, discovery, start) {
  deps.addSecret?.(discovery.clientSecret);
  const { url, code_verifier } = authorizeUrl(cfg, discovery.clientId, start);
  return {
    kind: "interaction",
    url,
    wait: { type: "callback" },
    context: { v: CONTEXT_VERSION, phase: "discovery-oauth", discovery, code_verifier, redirect_uri: start.callbackUrl }
  };
}
async function resumeDiscoveryManifest(req, event, deps) {
  const start = startOf(req.start);
  if ("reason" in start) return failed(start.reason);
  const params = event.params;
  if (!isObject4(params)) return failed("callback_invalid");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const got = await convertManifest({
    call: (url, init) => call(deps, url, init),
    api: cfg.api,
    apiVersion: cfg.api_version,
    code: params.code,
    required: {},
    ...deps.addSecret ? { addSecret: deps.addSecret } : {}
  });
  if ("reason" in got) return failed(got.reason);
  const discovery = discoveryOf(got.app);
  if (!discovery) return failed("exchange_failed");
  return { ...authorizeDiscovery(deps, cfg, discovery, start), registration: { discovery } };
}
async function resumeDiscoveryOauth(ctx, event, deps) {
  const discovery = discoveryOf(ctx.discovery);
  const { code_verifier, redirect_uri } = ctx;
  if (!discovery || !isText2(code_verifier) || !isText2(redirect_uri)) return failed("invalid_input");
  deps.addSecret?.(discovery.clientSecret);
  const params = event.params;
  if (!isObject4(params)) return failed("callback_invalid");
  if (params.error !== void 0) return failed("authorization_denied");
  if (!isText2(params.code)) return failed("callback_invalid");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const ex = await exchange(deps, cfg, discovery, params.code, redirect_uri, code_verifier);
  if (ex && (ex.status === 404 || isObject4(ex.data) && ex.data.error === "incorrect_client_credentials")) {
    return chooseDiscovery("\u4E00\u89A7\u7528 App \u3092\u4F7F\u3048\u306A\u3044\uFF08GitHub \u3067\u524A\u9664\u3055\u308C\u305F\u53EF\u80FD\u6027\u304C\u3042\u308B\uFF09", discovery);
  }
  if (!ex || ex.status !== 200 || !isObject4(ex.data) || !isText2(ex.data.access_token)) return failed("exchange_failed");
  deps.addSecret?.(ex.data.access_token);
  if (isText2(ex.data.refresh_token)) deps.addSecret?.(ex.data.refresh_token);
  const basic = Buffer.from(`${discovery.clientId}:${discovery.clientSecret}`).toString("base64");
  deps.addSecret?.(basic);
  const owners = await lookupOwners(
    {
      get: (token, pathAndQuery) => apiGet(deps, cfg, token, pathAndQuery),
      revoke: (access_token) => call(deps, `${cfg.api}/applications/${encodeURIComponent(discovery.clientId)}/grant`, {
        method: "DELETE",
        headers: {
          Authorization: `Basic ${basic}`,
          Accept: "application/vnd.github+json",
          "Content-Type": "application/json",
          "X-GitHub-Api-Version": cfg.api_version
        },
        body: JSON.stringify({ access_token })
      })
    },
    ex.data.access_token
  );
  if (!owners) return failed("verification_failed");
  return {
    kind: "input",
    screen: {
      title: "GitHub \u306E\u5BFE\u8C61\u3092\u9078\u3076",
      fields: [
        {
          name: "owner",
          label: "1 \u3064\u9078\u629E",
          type: "select",
          required: true,
          display: "list",
          options: owners.map((o) => ({ value: ownerValue(o), label: ownerLabel(o) }))
        }
      ],
      submitLabel: "\u6B21\u3078"
    },
    context: { v: CONTEXT_VERSION, phase: "owner", owners, discovery }
  };
}
function resumeOwner(ctx, event) {
  const owners = Array.isArray(ctx.owners) ? ctx.owners.map(ownerIn) : [];
  if (owners.length === 0 || owners.includes(void 0)) return failed("invalid_input");
  const values = isObject4(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === "owner")) return failed("invalid_input");
  const owner = owners.find((o) => ownerValue(o) === values.owner);
  if (!owner) return failed("invalid_target_selection");
  return {
    kind: "input",
    screen: {
      title: `\u5BFE\u8C61: ${ownerLabel(owner)}`,
      fields: [
        {
          name: "features",
          label: "\u5229\u7528\u3059\u308B\u64CD\u4F5C\uFF08\u8907\u6570\u9078\u629E\u53EF\uFF09",
          type: "multiselect",
          required: true,
          display: "list",
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label }))
        }
      ],
      submitLabel: "GitHub \u306E\u8A2D\u5B9A\u753B\u9762\u3078\u9032\u3080"
    },
    context: { v: CONTEXT_VERSION, phase: "operations", owner, ...carried(ctx) }
  };
}
function resumeOperations(req, ctx, event, deps) {
  const start = startOf(req.start);
  if ("reason" in start) return failed(start.reason);
  const owner = ownerIn(ctx.owner);
  if (!owner) return failed("invalid_input");
  const values = isObject4(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === "features")) return failed("invalid_input");
  const features = featuresOf(values.features);
  if (!features) return failed("invalid_feature_selection");
  return manifestStep(deps, start, features, owner.type === "User" ? null : owner.login, { owner_id: owner.id, ...carried(ctx) });
}
var carried = (ctx) => ({
  ...ctx.owner_id === void 0 ? {} : { owner_id: ctx.owner_id },
  ...ctx.discovery === void 0 ? {} : { discovery: ctx.discovery }
});
function manifestStep(deps, start, features, org, rest) {
  const cfg = configOf(deps);
  if (!cfg || cfg.home === void 0) return failed("app_config_missing");
  const manifest = buildManifest({
    name: manifestName(deps.random),
    url: cfg.home,
    callbackUrl: start.callbackUrl,
    permissions: permissionsFor(features)
  });
  return {
    kind: "interaction",
    url: manifestAction(cfg.web, org, start.state),
    post: { fields: { manifest: JSON.stringify(manifest) } },
    autoSubmit: true,
    wait: { type: "callback" },
    context: { v: CONTEXT_VERSION, phase: "manifest", features, ...rest }
  };
}
async function resumeManifest(req, ctx, event, deps) {
  const features = featuresOf(ctx.features);
  if (!features) return failed("invalid_input");
  const start = startOf(req.start);
  if ("reason" in start) return failed(start.reason);
  const params = event.params;
  if (!isObject4(params)) return failed("callback_invalid");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const got = await convertManifest({
    call: (url, init) => call(deps, url, init),
    api: cfg.api,
    apiVersion: cfg.api_version,
    code: params.code,
    required: permissionsFor(features),
    ...deps.addSecret ? { addSecret: deps.addSecret } : {}
  });
  if ("reason" in got) return failed(got.reason);
  const app = appOf(got.app);
  if (!app) return failed("exchange_failed");
  return {
    kind: "interaction",
    url: installUrl(cfg.web, app.slug, start.state),
    wait: { type: "callback" },
    context: { v: CONTEXT_VERSION, phase: "setup", features, app, ...carried(ctx) }
  };
}
async function resumeSetup(req, ctx, event, deps) {
  const plan = planOf(ctx);
  const app = appIn(ctx, deps);
  if (!plan || !app) return failed("invalid_input");
  const start = startOf(req.start);
  if ("reason" in start) return failed(start.reason);
  const params = event.params;
  if (!isObject4(params)) return failed("callback_invalid");
  if (typeof params.installation_id !== "string" || !/^[1-9]\d{0,15}$/.test(params.installation_id)) return failed("callback_invalid");
  const installation_id = Number(params.installation_id);
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  return authorize(cfg, app, start, { ...carry(plan), installation_id, ...carried(ctx) });
}
async function findInstallation(deps, cfg, token, app) {
  const all = [];
  let done = false;
  for (let page = 1; page <= MAX_PAGES2 && !done; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE2}&page=${page}`);
    if (!res || res.status !== 200 || !isObject4(res.data) || !Array.isArray(res.data.installations)) return void 0;
    all.push(...res.data.installations);
    done = res.data.installations.length < PER_PAGE2;
  }
  if (!done) return void 0;
  return installationFor(all, app.slug);
}
async function verify(deps, cfg, token, installationId, features, app) {
  let inst;
  for (let page = 1; page <= MAX_PAGES2 && !inst; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE2}&page=${page}`);
    if (!res || res.status !== 200 || !isObject4(res.data) || !Array.isArray(res.data.installations)) return { reason: "verification_failed" };
    const list = res.data.installations;
    inst = list.find((i) => isObject4(i) && i.id === installationId);
    if (list.length < PER_PAGE2) break;
  }
  if (!inst) return { reason: "installation_not_found" };
  if (inst.app_slug !== app.slug) return { reason: "installation_not_found" };
  if (inst.suspended_at !== null && inst.suspended_at !== void 0) return { reason: "installation_suspended" };
  const account = inst.account;
  if (!isObject4(account) || !isText2(account.login) || !isId2(account.id) || !isText2(account.type)) return { reason: "verification_failed" };
  if (!ownerMatches(app, account.login)) return { reason: "verification_failed" };
  const selection = inst.repository_selection;
  if (selection !== "all" && selection !== "selected") return { reason: "verification_failed" };
  const granted = features ?? Object.keys(FEATURES).filter((f) => permitsAll(inst.permissions, [f])).sort();
  if (granted.length === 0 || !permitsAll(inst.permissions, granted)) return { reason: "permission_missing" };
  const repositories = [];
  if (selection === "all") {
    const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=1&page=1`);
    if (!res || res.status !== 200 || !isObject4(res.data) || !Array.isArray(res.data.repositories)) return { reason: "verification_failed" };
  }
  if (selection === "selected") {
    let done = false;
    for (let page = 1; page <= MAX_PAGES2 && !done; page++) {
      const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=${PER_PAGE2}&page=${page}`);
      if (!res || res.status !== 200 || !isObject4(res.data) || !Array.isArray(res.data.repositories)) return { reason: "verification_failed" };
      for (const r of res.data.repositories) {
        if (!isObject4(r) || !isId2(r.id) || !isText2(r.full_name)) return { reason: "verification_failed" };
        repositories.push({ id: r.id, fullName: r.full_name });
      }
      done = res.data.repositories.length < PER_PAGE2;
    }
    if (!done) return { reason: "verification_failed" };
  }
  return { account: { login: account.login, id: account.id, type: account.type }, repositorySelection: selection, repositories, features: granted };
}
var isSeconds = (v) => typeof v === "number" && Number.isFinite(v) && v > 0;
async function resumeOauth(req, ctx, event, deps) {
  const plan = planOf(ctx);
  const app = appIn(ctx, deps);
  const { code_verifier, redirect_uri } = ctx;
  if (!plan || !app || !isText2(code_verifier) || !isText2(redirect_uri)) return failed("invalid_input");
  const known = ctx.installation_id;
  if (known === void 0 ? plan.features !== null : !isId2(known)) return failed("invalid_input");
  const params = event.params;
  if (!isObject4(params)) return failed("callback_invalid");
  if (params.error !== void 0) return failed("authorization_denied");
  if (!isText2(params.code)) return failed("callback_invalid");
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const now = deps.now ?? Date.now;
  const ex = await exchange(deps, cfg, app, params.code, redirect_uri, code_verifier);
  const received = now();
  if (!ex || ex.status !== 200 || !isObject4(ex.data) || !isText2(ex.data.access_token)) return failed("exchange_failed");
  const t = ex.data;
  const access_token = t.access_token;
  deps.addSecret?.(access_token);
  if (isText2(t.refresh_token)) deps.addSecret?.(t.refresh_token);
  if (!isSeconds(t.expires_in) || !isText2(t.refresh_token) || !isSeconds(t.refresh_token_expires_in)) return failed("token_not_expiring");
  let installation_id;
  if (isId2(known)) {
    installation_id = known;
  } else {
    const found = await findInstallation(deps, cfg, access_token, app);
    if (!found || found.kind === "many") return failed("verification_failed");
    if (found.kind === "none") {
      const start = startOf(req.start);
      if ("reason" in start) return failed(start.reason);
      return {
        kind: "interaction",
        url: installUrl(cfg.web, app.slug, start.state),
        wait: { type: "callback" },
        context: { v: CONTEXT_VERSION, phase: "setup", reauth: true, app, ...carried(ctx) }
      };
    }
    installation_id = found.id;
  }
  const v = await verify(deps, cfg, access_token, installation_id, plan.features, app);
  if ("reason" in v) return failed(v.reason);
  if (ctx.owner_id !== void 0 && v.account.id !== ctx.owner_id) return failed("verification_failed");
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
        },
        // 再認可は機能の入力画面を通らないので、installation の権限が満たす候補をここで示して選ばせる（#100 5.3・6.1）。
        ...plan.features === null ? [
          {
            name: "features",
            label: "\u5229\u7528\u3059\u308B\u6A5F\u80FD",
            type: "multiselect",
            required: true,
            options: v.features.map((value) => ({ value, label: FEATURES[value].label }))
          }
        ] : []
      ]
    },
    context: {
      v: CONTEXT_VERSION,
      phase: "confirm",
      // 再認可は候補だけを持つ（登録する機能は確認の入力で決まる）。初回は順 1 で選んだ機能。
      ...plan.features === null ? { reauth: true, candidates: v.features } : { features: v.features },
      app,
      ...ctx.discovery === void 0 ? {} : { discovery: ctx.discovery },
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
  const reauth = ctx.reauth === true;
  if (ctx.reauth !== void 0 && !reauth) return failed("invalid_input");
  const offered = featuresOf(reauth ? ctx.candidates : ctx.features);
  if (!offered || (reauth ? ctx.features !== void 0 : ctx.candidates !== void 0)) return failed("invalid_input");
  const app = appIn(ctx, deps);
  const { installation_id, account_id, target, access_token, access_token_expires_at, refresh_token, refresh_token_expires_at } = ctx;
  if (!app || !isId2(installation_id) || !isId2(account_id) || !isText2(target)) return failed("invalid_input");
  const discovery = ctx.discovery === void 0 ? void 0 : discoveryOf(ctx.discovery);
  if (ctx.discovery !== void 0 && !discovery) return failed("invalid_input");
  if (!isText2(access_token) || !isText2(refresh_token)) return failed("invalid_input");
  if (typeof access_token_expires_at !== "number" || typeof refresh_token_expires_at !== "number") return failed("invalid_input");
  deps.addSecret?.(access_token);
  deps.addSecret?.(refresh_token);
  const declared = reauth ? ["target", "features"] : ["target"];
  if (isObject4(event.values) && !Object.keys(event.values).every((k) => declared.includes(k))) return failed("invalid_input");
  const chosen = isObject4(event.values) ? event.values.target : void 0;
  if (chosen !== target) return failed("invalid_target_selection");
  let features = offered;
  if (reauth) {
    const picked = featuresOf(isObject4(event.values) ? event.values.features : void 0);
    if (!picked) return failed("invalid_feature_selection");
    if (!picked.every((f) => offered.includes(f))) return failed("feature_not_permitted");
    features = picked;
  }
  const cfg = configOf(deps);
  if (!cfg) return failed("app_config_missing");
  const v = await verify(deps, cfg, access_token, installation_id, features, app);
  if ("reason" in v) return failed(v.reason);
  if (v.account.id !== account_id || normalizeLogin(v.account.login) !== target) return failed("verification_failed");
  const verifiedAt = (deps.now ?? Date.now)();
  if (verifiedAt >= access_token_expires_at || verifiedAt >= refresh_token_expires_at) return failed("token_expired");
  return {
    kind: "completed",
    target,
    credentials: {
      kind: CREDENTIAL_KIND2,
      accessToken: access_token,
      accessTokenExpiresAt: rfc3339(access_token_expires_at),
      refreshToken: refresh_token,
      refreshTokenExpiresAt: rfc3339(refresh_token_expires_at),
      installationId: installation_id,
      account: v.account,
      repositorySelection: v.repositorySelection,
      repositories: v.repositories,
      features,
      verifiedAt: rfc3339(verifiedAt),
      // 登録の時だけ使う値（仕様 6.3・6.4）。共通側は利用の時にこの欄を除く。
      registration: registrationOf(app, discovery)
    }
  };
}
function isRegistrationRequest(req) {
  if (!isObject4(req)) return false;
  if (req.op === "begin") return isObject4(req.input) && isObject4(req.context);
  if (req.op === "resume") return isObject4(req.event) && typeof req.event.type === "string" && Object.hasOwn(req, "context");
  return false;
}
function guarded(step) {
  if (step.kind !== "input" && step.kind !== "interaction") return step;
  const shown = step.kind === "input" ? step.screen : [step.url, step.post ?? null];
  const secrets = [appOf(step.context.app)?.clientSecret, discoveryOf(step.context.discovery)?.clientSecret];
  return secrets.some((s) => s !== void 0 && holds(shown, s)) ? failed("invalid_input") : step;
}
async function route(req, deps) {
  if (req.op === "begin") return begin(req, deps);
  const event = req.event;
  if (!isObject4(event)) return failed("invalid_input");
  if (event.type === "input") {
    const choice = contextOf(req.context, "discovery-choice");
    if (choice) return resumeDiscoveryChoice(req, choice, event, deps);
    const owner = contextOf(req.context, "owner");
    if (owner) return resumeOwner(owner, event);
    const operations = contextOf(req.context, "operations");
    if (operations) return resumeOperations(req, operations, event, deps);
    const confirm = contextOf(req.context, "confirm");
    if (confirm) return resumeConfirm(confirm, event, deps);
    return failed("invalid_input");
  }
  if (event.type === "callback") {
    if (contextOf(req.context, "discovery-manifest")) return resumeDiscoveryManifest(req, event, deps);
    const discovery = contextOf(req.context, "discovery-oauth");
    if (discovery) return resumeDiscoveryOauth(discovery, event, deps);
    const manifest = contextOf(req.context, "manifest");
    if (manifest) return resumeManifest(req, manifest, event, deps);
    const setup = contextOf(req.context, "setup");
    if (setup) return resumeSetup(req, setup, event, deps);
    const oauth = contextOf(req.context, "oauth");
    if (oauth) return resumeOauth(req, oauth, event, deps);
    return failed("invalid_input");
  }
  return failed("invalid_input");
}
async function handleRegistration(req, deps) {
  return guarded(await route(req, deps));
}

// src/github/lib/register.ts
var GITHUB_ENDPOINTS = { web: "https://github.com", api: "https://api.github.com" };
var MANIFEST_HOME = "https://github.com/agent-hand/superbash";
var isObject5 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
function createGithubRegistration(opts) {
  const deps = {
    ...opts.endpoints ? { endpoints: opts.endpoints } : {},
    ...opts.now ? { now: opts.now } : {},
    ...opts.fetch ? { fetch: opts.fetch } : {},
    ...opts.random ? { random: opts.random } : {},
    ...opts.addSecret ? { addSecret: opts.addSecret } : {}
  };
  return {
    /**
     * 順 1。start は共通側が渡す開始の情報（registrationId・state・callbackUrl）。
     * 第 3 引数は要求の existing（在る時だけ渡す。渡した時は値が何であっても「existing が在る」扱い）。
     */
    beginRegistration(input, start, ...existing) {
      return handleRegistration({ op: "begin", input, context: start, ...existing.length > 0 ? { existing: existing[0] } : {} }, deps);
    },
    /** 順 2 以降。req は { op: 'resume', event, context, start }。 */
    completeRegistration(req) {
      return handleRegistration({ ...isObject5(req) ? req : {}, op: "resume" }, deps);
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
    addSecret: io.addSecret,
    // endpoints の注入は合成 fixture 用。home を渡さない注入でも、manifest の url は既定値にする。
    endpoints: { home: MANIFEST_HOME, ...io.endpoints ?? GITHUB_ENDPOINTS },
    ...io.fetch ? { fetch: io.fetch } : {},
    ...io.now ? { now: io.now } : {},
    ...io.random ? { random: io.random } : {}
  });
  let step;
  if (req.op !== "begin") step = await reg.completeRegistration(req);
  else if (Object.hasOwn(req, "existing")) step = await reg.beginRegistration(req.input, req.context, req.existing);
  else step = await reg.beginRegistration(req.input, req.context);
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
    description: "GitHub \u306E repo \u3068 release \u3092\u4F5C\u308B\uFF08\u5B9F\u969B\u306B\u4F5C\u3089\u308C\u308B\uFF09\u3002\u767B\u9332\u6E08\u307F\u306E GitHub \u306E\u8CC7\u683C\u60C5\u5831\uFF08stdin \u306E JSON\uFF09\u3092\u4F7F\u3046\u3002"
  },
  subCommands: { help, repo, release, credential }
});

// src/github/module.ts
var run = makeRun(main, "github");

// src/github/cli.ts
process.exitCode = await run(process.argv.slice(2));
