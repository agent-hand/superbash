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
  const isObject = Boolean(doc) && typeof doc === "object" && !Array.isArray(doc);
  const c = isObject && doc.credentials && typeof doc.credentials === "object" && !Array.isArray(doc.credentials) ? doc.credentials : null;
  if (c) {
    ctx.addSecret(c.accessToken);
    ctx.addSecret(c.refreshToken);
  }
  if (multiLine) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C 1 \u884C\u306E JSON \u3067\u7121\u3044\uFF08\u8907\u6570\u884C\uFF09");
  if (!parsed) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C JSON \u3067\u7121\u3044");
  if (!isObject) return env4("stdin \u306E\u8CC7\u683C\u60C5\u5831\u304C JSON \u306E object \u3067\u7121\u3044");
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
  return async function call(method, url, { json, binary, timeout = REQUEST_TIMEOUT_MS } = {}) {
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
      return `\u4ECA\u56DE\u4F5C\u3063\u305F draft \u306F\u524A\u9664\u3067\u304D\u306A\u304B\u3063\u305F\uFF08${e.brief}\uFF09`;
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
    } catch (e) {
      const why = e instanceof GithubError ? e.brief : `file \u3092\u8AAD\u3081\u306A\u3044: ${e && e.code || "error"}`;
      return fail(EXIT.FAIL, `asset \u306E\u6DFB\u4ED8\u304C\u5931\u6557\uFF08${name}\uFF09: ${why}\u3002${await cleanup()}`);
    }
  }
  if (!draftWhileUploading) return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(release2, ctx) } };
  if (id === null) return fail(EXIT.FAIL, `\u516C\u958B\u3078\u306E\u66F4\u65B0\u304C\u5931\u6557: release \u306E id \u304C\u5FDC\u7B54\u306B\u7121\u3044\u3002${await cleanup()}`);
  try {
    const published = await api("PATCH", `${releases}/${id}`, { json: { draft: false } });
    return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(published, ctx) } };
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, `\u516C\u958B\u3078\u306E\u66F4\u65B0\u304C\u5931\u6557: ${e.brief}\u3002${await cleanup()}`);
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

// src/github/main.ts
var main = defineCommand({
  meta: {
    name: "github",
    version: "0.9.0",
    description: "GitHub \u306E repo \u3068 release \u3092\u4F5C\u308B\uFF08\u5B9F\u969B\u306B\u4F5C\u3089\u308C\u308B\uFF09\u3002\u767B\u9332\u6E08\u307F\u306E GitHub \u306E\u8CC7\u683C\u60C5\u5831\uFF08stdin \u306E JSON\uFF09\u3092\u4F7F\u3046\u3002"
  },
  subCommands: { help, repo, release }
});

// src/github/module.ts
var run = makeRun(main, "github");

// src/github/cli.ts
process.exitCode = await run(process.argv.slice(2));
