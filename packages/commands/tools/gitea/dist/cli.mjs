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
function parseRawArgs(args4 = [], opts = {}) {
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
  for (let i = 0; i < args4.length; i++) {
    const arg = args4[i];
    if (arg === "--") {
      processedArgs.push(...args4.slice(i));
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
  const args4 = resolveArgs(argsDef);
  for (const arg of args4) {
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
  for (const [, arg] of args4.entries()) if (arg.type === "positional") {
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
  const args4 = [];
  for (const [name, argDef] of Object.entries(argsDef || {})) args4.push({
    ...argDef,
    name,
    alias: toArray(argDef.alias)
  });
  return args4;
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
function normalizeArgv(args4, rest) {
  const flags = /* @__PURE__ */ new Map();
  const positionals = [];
  for (const [key, def] of Object.entries(args4 ?? {})) {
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
function valuesOf(defs, args4) {
  const values = {};
  for (const [key, def] of Object.entries(defs ?? {})) {
    const k = manifestKey(key, def);
    if (def.type === "boolean") {
      values[k] = isNegated(def) ? args4[key] === false : Boolean(args4[key]);
    } else if (args4[key] !== void 0) {
      values[k] = args4[key];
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

// src/gitea/command/help.ts
var help = defineCommand({
  meta: { name: "help", description: "\u5B9A\u7FA9\uFF08.manifest/toolconfig.json\uFF09\u306E\u5185\u5BB9\u3092\u51FA\u3059\u3002\u5F15\u6570\u306F\u4E26\u3073\u306E\u540D\u524D\uFF08\u7701\u7565\u3059\u308B\u3068\u5168\u4F53\uFF09" },
  args: {
    words: { type: "positional", required: false, description: "\u4E26\u3073\u306E\u540D\u524D" }
  },
  run({ rawArgs }) {
    process.exitCode = runHelp({ tool: "gitea", usage: "gitea <\u4E26\u3073> ... | gitea help [<\u4E26\u3073>]", writeJson, stderr }, rawArgs);
  }
});

// src/gitea/lib/gitea.ts
import fs6 from "node:fs";
import path6 from "node:path";

// src/lib/common.ts
import fs2 from "node:fs";
import path2 from "node:path";
var REPO_RE = /^([A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?)\/([A-Za-z0-9._-]+)$/;
var TAG_RE = /^[A-Za-z0-9][A-Za-z0-9._\/+-]*$/;
var TARGET_RE = /^[A-Za-z0-9][A-Za-z0-9._\/+-]*$/;
function normalizeUrl(value, where) {
  let u;
  try {
    u = new URL(value);
  } catch {
    throw new UsageError(`${where} \u306F URL \u3067\u306A\u3051\u308C\u3070\u306A\u3089\u306A\u3044`);
  }
  if (u.protocol !== "http:" && u.protocol !== "https:") throw new UsageError(`${where} \u306F http \u304B https \u306E URL \u3067\u306A\u3051\u308C\u3070\u306A\u3089\u306A\u3044`);
  if (u.username || u.password) throw new UsageError(`${where} \u306B\u8A8D\u8A3C\u60C5\u5831\uFF08user:pass@\uFF09\u3092\u5165\u308C\u3066\u306F\u306A\u3089\u306A\u3044`);
  if (u.search || u.hash) throw new UsageError(`${where} \u306B query\u30FBfragment \u3092\u5165\u308C\u3066\u306F\u306A\u3089\u306A\u3044`);
  return u;
}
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
function run(cmd, args4, { cwd, env, input, timeout = 9 * 6e4 } = {}) {
  return new Promise((resolve) => {
    let child;
    try {
      child = spawn(cmd, args4, { cwd, env, stdio: [input === void 0 ? "ignore" : "pipe", "pipe", "pipe"] });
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

// src/lib/credentials.ts
import crypto from "node:crypto";
import fs4 from "node:fs";
import path4 from "node:path";
var CredentialError = class extends Error {
  code;
  constructor(code, message) {
    super(message);
    this.name = "CredentialError";
    this.code = code;
  }
};
var DEFAULT_MAX_LENGTH = 4096;
var COMMAND_RE = /^[a-z][a-z0-9-]{0,63}$/;
var UnboundScopeResolver = class {
  async resolve() {
    throw new CredentialError("scope_unbound", "\u63A5\u7D9A\u306E scope \u304C\u672A\u78BA\u5B9A\u306E\u305F\u3081\u3001\u8CC7\u683C\u60C5\u5831\u3092\u6271\u3048\u306A\u3044");
  }
};
var PROJECT_HEADER = "x-superbash-project";
var PROJECT_NAME_RE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
var ProjectScopeResolver = class {
  async resolve(conn) {
    const vals = conn?.projectHeader;
    if (vals === void 0 || vals === null || Array.isArray(vals) && vals.length === 0) {
      throw new CredentialError("scope_unbound", `\u63A5\u7D9A\u306B ${PROJECT_HEADER} \u304C\u7121\u3044\u305F\u3081\u3001\u8CC7\u683C\u60C5\u5831\u3092\u6271\u3048\u306A\u3044`);
    }
    if (!Array.isArray(vals) || vals.length !== 1 || typeof vals[0] !== "string" || !PROJECT_NAME_RE.test(vals[0])) {
      throw new CredentialError("scope_invalid", `${PROJECT_HEADER} \u306E\u5024\u304C\u4F7F\u3048\u306A\u3044\uFF081 \u3064\u3060\u3051\u30011\u301C64 \u6587\u5B57\u3001\u82F1\u6570\u5B57\u3068 . _ -\u3001\u5148\u982D\u306F\u82F1\u6570\u5B57\uFF09`);
    }
    return `project:${vals[0]}`;
  }
};
var PROJECT_ENV = "SUPERBASH_PROJECT";
var PROJECT_STATE_ENV = "SUPERBASH_PROJECT_STATE";
function connectionFromEnv(env = process.env, id = "env") {
  const state = env[PROJECT_STATE_ENV];
  if (state === void 0 || state === "missing") return { id };
  if (state === "valid") return { id, projectHeader: [env[PROJECT_ENV] ?? ""] };
  return { id, projectHeader: [""] };
}
function ensureDir(dir) {
  fs4.mkdirSync(dir, { recursive: true, mode: 448 });
  fs4.chmodSync(dir, 448);
}
function writeAtomic(file, body, mode = 384) {
  ensureDir(path4.dirname(file));
  const tmp = `${file}.${crypto.randomBytes(6).toString("hex")}.tmp`;
  try {
    fs4.writeFileSync(tmp, body, { mode, flag: "wx" });
    fs4.renameSync(tmp, file);
  } catch (e) {
    fs4.rmSync(tmp, { force: true });
    throw e;
  }
}
function validateInput(manifest, input) {
  const bad = (m) => new CredentialError("invalid_input", `${manifest.command}: ${m}`);
  const fields = manifest.form?.fields;
  if (!Array.isArray(fields)) throw bad("form \u3067\u306E\u5165\u529B\u3092\u53D7\u3051\u306A\u3044");
  if (input === null || typeof input !== "object" || Array.isArray(input)) throw bad("\u5165\u529B\u306F object \u3067\u6E21\u3059");
  const names = new Set(fields.map((f) => f.name));
  for (const k of Object.keys(input)) if (!names.has(k)) throw bad("\u5BA3\u8A00\u306B\u7121\u3044\u9805\u76EE\u304C\u3042\u308B");
  const out = {};
  for (const f of fields) {
    const v = Object.hasOwn(input, f.name) ? input[f.name] : void 0;
    if (v === void 0) {
      if (f.required !== false) throw bad(`${f.name} \u306F\u5FC5\u9808`);
      continue;
    }
    if (f.type === "file") throw bad(`${f.name}: \u578B file \u306E\u5165\u529B\u306F\u53D7\u3051\u306A\u3044`);
    if (f.type !== "text" && f.type !== "password") throw bad(`${f.name}: \u578B\u304C\u4E0D\u660E`);
    if (typeof v !== "string" || v.length === 0) throw bad(`${f.name} \u306F\u7A7A\u3067\u306A\u3044\u6587\u5B57\u5217\u3067\u6E21\u3059`);
    if (v.length > (f.maxLength ?? DEFAULT_MAX_LENGTH)) throw bad(`${f.name} \u304C\u9577\u3059\u304E\u308B`);
    if (/[\0\r\n]/.test(v)) throw bad(`${f.name} \u306B\u6539\u884C\u30FBNUL \u306F\u5165\u308C\u3089\u308C\u306A\u3044`);
    out[f.name] = v;
  }
  return out;
}
var CredentialCore = class {
  #root;
  #providers;
  #resolver;
  #now;
  #redactor = makeRedactor();
  constructor(opts) {
    this.#root = path4.resolve(opts.root);
    this.#providers = /* @__PURE__ */ new Map();
    for (const [name, p] of Object.entries(opts.providers)) {
      if (!COMMAND_RE.test(name) || p?.manifest?.command !== name) throw new TypeError("provider \u306E\u540D\u524D\u304C manifest \u306E command \u3068\u5408\u308F\u306A\u3044\u3001\u307E\u305F\u306F\u4F7F\u3048\u306A\u3044\u540D\u524D");
      this.#providers.set(name, p);
    }
    this.#resolver = opts.resolver ?? new UnboundScopeResolver();
    this.#now = opts.now ?? Date.now;
  }
  /** 出力に通す伏字化（Core が知っている秘密を伏せる）。 */
  redact(text) {
    return this.#redactor.redact(text);
  }
  async #open(conn, command) {
    const provider = typeof command === "string" ? this.#providers.get(command) : void 0;
    if (!provider) throw new CredentialError("target_not_allowed", "\u8A31\u53EF\u3055\u308C\u3066\u3044\u306A\u3044 command");
    const scope = await this.#resolver.resolve(conn);
    const key = crypto.createHash("sha256").update(scope).digest("hex").slice(0, 32);
    ensureDir(this.#root);
    ensureDir(path4.join(this.#root, key));
    const scopeDir = path4.join(this.#root, key, command);
    ensureDir(scopeDir);
    const ctx = { scope, scopeDir, addSecret: (v) => this.#redactor.add(v), now: this.#now };
    return { provider, ctx };
  }
  /** 自前の error は message を伏せて投げ直し、それ以外は handler_failed にする（元の error は付けない）。 */
  async #guard(work) {
    try {
      return await work();
    } catch (e) {
      if (e instanceof CredentialError) throw new CredentialError(e.code, this.#redactor.redact(e.message));
      throw new CredentialError("handler_failed", this.#redactor.redact(String(e?.message ?? e)));
    }
  }
  async status(conn, command) {
    return this.#guard(async () => {
      const { provider, ctx } = await this.#open(conn, command);
      return this.#redactor.redactDeep(await provider.status(ctx));
    });
  }
  async register(conn, command, input) {
    return this.#guard(async () => {
      const { provider, ctx } = await this.#open(conn, command);
      const clean = validateInput(provider.manifest, input);
      for (const f of provider.manifest.form?.fields ?? []) if (f.type === "password" && clean[f.name] !== void 0) ctx.addSecret(clean[f.name]);
      return this.#redactor.redactDeep(await provider.register(ctx, clean));
    });
  }
  /** 実行時の参照。caller（呼んでいる command）と対象が同じ時だけ返す。未登録・期限切れは拒否する。 */
  async resolve(conn, command, caller) {
    return this.#guard(async () => {
      if (caller !== command) throw new CredentialError("target_not_allowed", "\u4ED6\u306E command \u306E\u8CC7\u683C\u60C5\u5831\u306F\u53C2\u7167\u3067\u304D\u306A\u3044");
      const { provider, ctx } = await this.#open(conn, command);
      const st = await provider.status(ctx);
      if (st.state === "unset") throw new CredentialError("not_registered", `${command}: \u8CC7\u683C\u60C5\u5831\u304C\u767B\u9332\u3055\u308C\u3066\u3044\u306A\u3044`);
      if (st.state === "expired") throw new CredentialError("expired", `${command}: \u8CC7\u683C\u60C5\u5831\u306E\u671F\u9650\u304C\u5207\u308C\u3066\u3044\u308B`);
      if (st.state !== "ready") throw new CredentialError("handler_failed", `${command}: \u767B\u9332\u304C\u4F7F\u3048\u308B\u72B6\u614B\u3067\u306A\u3044`);
      const use = await provider.resolve(ctx);
      for (const v of Object.values(use.env ?? {})) ctx.addSecret(v);
      return use;
    });
  }
};

// src/gitea/lib/credential.ts
import crypto2 from "node:crypto";
import fs5 from "node:fs";
import path5 from "node:path";
var CREDENTIAL_ROOT_ENV = "SUPERBASH_CREDENTIAL_ROOT";
var COMMAND = "gitea";
var TOKEN_ENV = "GITEA_TOKEN";
function credentialRoot(env) {
  const explicit = env[CREDENTIAL_ROOT_ENV];
  if (explicit === void 0 || explicit === "") throw new EnvError(`${CREDENTIAL_ROOT_ENV} \u304C\u7121\u3044\uFF08\u4FDD\u5B58\u5148\u306F server \u304C\u6C7A\u3081\u308B\u3002\u4ED6\u306E\u5834\u6240\u3078 fallback \u3057\u306A\u3044\uFF09`);
  if (!path5.isAbsolute(explicit)) throw new EnvError(`${CREDENTIAL_ROOT_ENV} \u306F\u7D76\u5BFE path \u3067\u6E21\u3059`);
  return explicit;
}
function giteaProvider(target) {
  const name = crypto2.createHash("sha256").update(`${target.protocol}://${target.host}`).digest("hex").slice(0, 32) + ".json";
  const file = (ctx) => path5.join(ctx.scopeDir, name);
  const read = (ctx) => {
    let text;
    try {
      text = fs5.readFileSync(file(ctx), "utf8");
    } catch (e) {
      if (e?.code === "ENOENT") return void 0;
      return null;
    }
    try {
      const v = JSON.parse(text);
      return v && typeof v.token === "string" && v.token !== "" ? { token: v.token } : null;
    } catch {
      return null;
    }
  };
  const status = async (ctx) => {
    const v = read(ctx);
    if (v === void 0) return { state: "unset", source: "none" };
    if (v === null) return { state: "invalid", source: "registered", detail: "\u4FDD\u5B58\u3057\u305F\u5185\u5BB9\u3092\u8AAD\u3081\u306A\u3044" };
    return { state: "ready", source: "registered", fields: { token: "set" } };
  };
  return {
    manifest: { command: COMMAND, version: 1, form: { fields: [{ name: "token", type: "password" }] } },
    status,
    async register(ctx, input) {
      writeAtomic(file(ctx), JSON.stringify({ token: input.token }));
      return status(ctx);
    },
    async resolve(ctx) {
      const v = read(ctx);
      if (!v) throw new CredentialError("handler_failed", `${COMMAND}: \u4FDD\u5B58\u3057\u305F\u5185\u5BB9\u3092\u8AAD\u3081\u306A\u3044`);
      return { env: { [TOKEN_ENV]: v.token } };
    }
  };
}
function core(target, env) {
  return new CredentialCore({ root: credentialRoot(env), providers: { [COMMAND]: giteaProvider(target) }, resolver: new ProjectScopeResolver() });
}
async function projectToken(target, ctx) {
  try {
    const use = await core(target, ctx.env).resolve(connectionFromEnv(ctx.env), COMMAND, COMMAND);
    const token = use.env?.[TOKEN_ENV];
    if (typeof token !== "string" || token === "") throw new CredentialError("handler_failed", `${COMMAND}: token \u304C\u7A7A`);
    ctx.addSecret(token);
    return token;
  } catch (e) {
    if (e instanceof CredentialError) throw new EnvError(`project \u306E\u8CC7\u683C\u60C5\u5831\u3067 ${target.host} \u306E token \u304C\u53D6\u308C\u306A\u3044\uFF08${e.code}\uFF09: ${e.message}`);
    throw e;
  }
}

// src/gitea/lib/gitea.ts
var REQUEST_TIMEOUT_MS = 12e4;
function giteaTarget(values) {
  if (values.url === void 0 || values.url === "") throw new UsageError("--url\uFF08Gitea \u306E URL\uFF09\u304C\u8981\u308B");
  const u = normalizeUrl(values.url, "--url");
  return { baseUrl: (u.origin + u.pathname).replace(/\/+$/, ""), host: u.host, protocol: u.protocol.slice(0, -1) };
}
async function fetchToken(cfg, ctx) {
  if (ctx.env[PROJECT_STATE_ENV] !== void 0) return projectToken(cfg, ctx);
  const git = which("git", ctx.env);
  if (!git) throw new EnvError("git \u304C PATH \u306B\u7121\u3044");
  const input = `protocol=${cfg.protocol}
host=${cfg.host}

`;
  const env = { ...ctx.env, GIT_TERMINAL_PROMPT: "0", GCM_INTERACTIVE: "never" };
  const r = await run(git, ["credential", "fill"], { env, input, timeout: 3e4 });
  const m = r.stdout.match(/^password=(.*)$/m);
  if (r.status !== 0 || !m || m[1] === "") {
    throw new EnvError(`git credential fill \u3067 ${cfg.host} \u306E token \u304C\u53D6\u308C\u306A\u3044`);
  }
  ctx.addSecret(m[1]);
  return m[1];
}
var GiteaError = class extends Error {
};
function client(cfg, token, ctx) {
  const apiBase = `${cfg.baseUrl}/api/v1`;
  return async function api(method, apiPath, { json, form } = {}) {
    const headers = { Authorization: `token ${token}`, Accept: "application/json" };
    let body;
    if (json !== void 0) {
      headers["Content-Type"] = "application/json";
      body = JSON.stringify(json);
    } else if (form !== void 0) {
      body = form;
    }
    let res;
    try {
      res = await fetch(apiBase + apiPath, {
        method,
        headers,
        body,
        redirect: "manual",
        // 別の host に token を持ち出さない
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS)
      });
    } catch (e) {
      throw new GiteaError(ctx.redact(`${method} ${apiPath}: \u63A5\u7D9A\u3067\u304D\u306A\u3044: ${e.cause && e.cause.code ? e.cause.code : e.name}`));
    }
    const text = await res.text();
    let data = null;
    try {
      data = JSON.parse(text);
    } catch {
    }
    if (res.status >= 300) {
      const msg = data && typeof data.message === "string" ? data.message : text.slice(0, 200);
      const loc = res.status < 400 ? "\uFF08redirect \u306F\u8FFD\u308F\u306A\u3044\uFF09" : "";
      throw new GiteaError(ctx.redact(`${method} ${apiPath}: HTTP ${res.status}${loc} ${msg}`.trim()));
    }
    return data;
  };
}
async function prepare(cfg, ctx) {
  const token = await fetchToken(cfg, ctx);
  return { cfg, api: client(cfg, token, ctx) };
}
async function repoCreate(values, ctx) {
  const target = giteaTarget(values);
  const repo2 = parseRepo(values.repo);
  const visibility = checkVisibility(values.visibility, ["public", "private"]);
  checkDescription(values.description);
  const { api } = await prepare(target, ctx);
  const payload = { name: repo2.name, private: visibility === "private" };
  if (values.description !== void 0) payload.description = values.description;
  ctx.stderr.write(`publish: gitea repo create: ${repo2.full}\uFF08${visibility}\uFF09
`);
  try {
    const me = await api("GET", "/user");
    const own = me && typeof me.login === "string" && repo2.owner.toLowerCase() === me.login.toLowerCase();
    const apiPath = own ? "/user/repos" : `/orgs/${encodeURIComponent(repo2.owner)}/repos`;
    const data = await api("POST", apiPath, { json: payload });
    const url = data && typeof data.html_url === "string" ? ctx.redact(data.html_url) : null;
    return { exitCode: 0, result: { ok: true, repo: repo2.full, visibility, url } };
  } catch (e) {
    if (!(e instanceof GiteaError)) throw e;
    return { exitCode: 1, result: { ok: false, repo: repo2.full, visibility, error: e.message } };
  }
}
async function releaseCreate(values, ctx) {
  const target = giteaTarget(values);
  const repo2 = parseRepo(values.repo);
  const tag = checkTag(values.tag);
  checkTarget(values.target);
  const notes = readNotes(values.notesFile, ctx.cwd);
  const assets = resolveAssets(values.assets, ctx.cwd);
  const { api } = await prepare(target, ctx);
  const base = { repo: repo2.full, tag, draft: values.draft, prerelease: values.prerelease, assets };
  const rel = `/repos/${encodeURIComponent(repo2.owner)}/${encodeURIComponent(repo2.name)}/releases`;
  const payload = {
    tag_name: tag,
    name: values.title !== void 0 ? values.title : tag,
    body: notes ? notes.text : "",
    draft: values.draft,
    prerelease: values.prerelease
  };
  if (values.target !== void 0) payload.target_commitish = values.target;
  ctx.stderr.write(`publish: gitea release create: ${repo2.full} ${tag}\uFF08asset ${assets.length} \u4EF6\uFF09
`);
  let release2;
  try {
    release2 = await api("POST", rel, { json: payload });
  } catch (e) {
    if (!(e instanceof GiteaError)) throw e;
    return { exitCode: 1, result: { ok: false, ...base, error: e.message } };
  }
  const url = release2 && typeof release2.html_url === "string" ? ctx.redact(release2.html_url) : null;
  const uploaded = [];
  for (const file of assets) {
    try {
      const form = new FormData();
      form.append("attachment", new Blob([fs6.readFileSync(file)]), path6.basename(file));
      await api("POST", `${rel}/${encodeURIComponent(release2.id)}/assets?name=${encodeURIComponent(path6.basename(file))}`, { form });
      uploaded.push(file);
    } catch (e) {
      if (!(e instanceof GiteaError)) throw e;
      return { exitCode: 1, result: { ok: false, ...base, url, uploaded, failedAsset: file, error: `asset \u306E\u6DFB\u4ED8\u304C\u5931\u6557\uFF08release \u306F\u4F5C\u6210\u6E08\u307F\uFF09: ${e.message}` } };
    }
  }
  return { exitCode: 0, result: { ok: true, ...base, url, uploaded } };
}

// src/gitea/command/repo/create.ts
var args = {
  url: { type: "string", description: "Gitea \u306E URL\uFF08\u5FC5\u9808\u3002http \u304B https\u3002API \u306F <URL>/api/v1\u3002\u8A8D\u8A3C\u60C5\u5831\u3092\u5165\u308C\u306A\u3044\uFF09" },
  visibility: { type: "string", description: "\u516C\u958B\u7BC4\u56F2\uFF08public\u30FBprivate\uFF09\u3002\u7701\u7565\u6642\u306F private" },
  description: { type: "string", description: "repo \u306E\u8AAC\u660E" },
  repo: { type: "positional", required: true, description: "owner/name" }
};
var create = defineCommand({
  meta: { name: "create", description: "Gitea \u306E REST API\uFF08/api/v1\uFF09\u3092 node \u306E fetch \u304B\u3089\u547C\u3093\u3067 repo \u3092\u4F5C\u308B\uFF08curl \u306F\u4F7F\u308F\u306A\u3044\uFF09\u3002Gitea \u306E URL \u306F --url \u3067\u53D7\u3051\u308B\uFF08\u5FC5\u9808\uFF09\u3002token \u306F\u5B9F\u884C\u6642\u306B git credential fill\uFF08protocol\u30FBhost \u306F --url \u304B\u3089\uFF09\u3067\u53D6\u308A\u51FA\u3057\u3001\u51FA\u529B\u306B\u51FA\u3055\u306A\u3044\u3002token \u306E\u6301\u3061\u4E3B\uFF08GET /user \u306E login\uFF09\u304C owner \u3068\u540C\u3058\u306A\u3089 user \u306E repo\u3001\u9055\u3048\u3070 organization \u306E repo\u3002\u516C\u958B\u7BC4\u56F2\u306E\u65E2\u5B9A\u306F private\u3002" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    await runLeaf("gitea", (ctx) => repoCreate(values, ctx));
  }
});

// src/gitea/command/repo/index.ts
var repo = defineCommand({
  meta: { name: "repo", description: "repo \u306E\u64CD\u4F5C" },
  subCommands: { create }
});

// src/gitea/command/release/create.ts
var args2 = {
  url: { type: "string", description: "Gitea \u306E URL\uFF08\u5FC5\u9808\u3002http \u304B https\u3002API \u306F <URL>/api/v1\u3002\u8A8D\u8A3C\u60C5\u5831\u3092\u5165\u308C\u306A\u3044\uFF09" },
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
  meta: { name: "create", description: "Gitea \u306E REST API\uFF08/api/v1\uFF09\u3092 node \u306E fetch \u304B\u3089\u547C\u3093\u3067 release \u3092\u4F5C\u308A\u3001asset \u3092\u6DFB\u4ED8\u3059\u308B\uFF08curl \u306F\u4F7F\u308F\u306A\u3044\uFF09\u3002Gitea \u306E URL \u306F --url \u3067\u53D7\u3051\u308B\uFF08\u5FC5\u9808\uFF09\u3002token \u306F\u5B9F\u884C\u6642\u306B git credential fill\uFF08protocol\u30FBhost \u306F --url \u304B\u3089\uFF09\u3067\u53D6\u308A\u51FA\u3057\u3001\u51FA\u529B\u306B\u51FA\u3055\u306A\u3044\u3002asset \u306E\u6DFB\u4ED8\u304C\u9014\u4E2D\u3067\u5931\u6557\u3057\u305F\u6642\u306F\u3001release \u306F\u4F5C\u6210\u6E08\u307F\u306E\u307E\u307E\u3001url\u30FBuploaded\u30FBfailedAsset \u3092\u8FD4\u3059\u3002" },
  args: args2,
  async run({ args: parsed }) {
    const values = valuesOf(args2, parsed);
    await runLeaf("gitea", (ctx) => releaseCreate(values, ctx));
  }
});

// src/gitea/command/release/index.ts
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

// src/gitea/lib/client-config.ts
import fs7 from "node:fs";
import path7 from "node:path";

// src/gitea/lib/registration.ts
import crypto3 from "node:crypto";
var REQUEST_TIMEOUT_MS2 = 3e4;
var MIN_VERSION = [1, 23, 0];
var FEATURES = {
  repo_user: {
    label: "\u81EA\u5206\u306E\u914D\u4E0B\u306B repository \u3092\u4F5C\u308B\uFF08\u5229\u7528\u8005\u306E\u8A2D\u5B9A\u306E\u5909\u66F4\u3082\u8A31\u3059\u6A29\u9650 write:user \u3092\u542B\u3080\uFF09",
    scopes: ["write:user", "write:repository"]
  },
  repo_org: {
    label: "organization \u306E\u914D\u4E0B\u306B repository \u3092\u4F5C\u308B",
    scopes: ["read:user", "write:organization", "write:repository"]
  },
  release: {
    label: "release \u3092\u4F5C\u308A asset \u3092\u4E0A\u3052\u308B",
    scopes: ["write:repository"]
  }
};
var failed = (reason) => ({ kind: "failed", reason });
var isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText = (v) => typeof v === "string" && v !== "";
function normalizeInstanceUrl(value) {
  if (!isText(value)) return void 0;
  let u;
  try {
    u = new URL(value);
  } catch {
    return void 0;
  }
  if (u.protocol !== "http:" && u.protocol !== "https:") return void 0;
  if (u.username !== "" || u.password !== "") return void 0;
  if (u.search !== "" || u.hash !== "" || value.includes("?") || value.includes("#")) return void 0;
  if (u.host === "") return void 0;
  return `${u.protocol}//${u.host}${u.pathname.replace(/\/+$/, "")}`;
}
function scopesFor(features) {
  const set = /* @__PURE__ */ new Set(["read:user"]);
  for (const f of features) for (const s of FEATURES[f].scopes) set.add(s);
  if (set.has("write:user")) set.delete("read:user");
  return [...set].sort();
}
function satisfies(have, need) {
  if (have === need) return true;
  return need.startsWith("read:") && have === `write:${need.slice("read:".length)}`;
}
function scopesMatch(requested, granted) {
  const enough = requested.every((r) => granted.some((g) => satisfies(g, r)));
  const noExtra = granted.every((g) => requested.some((r) => satisfies(r, g)));
  return enough && noExtra;
}
function versionSupported(version) {
  if (typeof version !== "string") return false;
  const m = version.trim().match(/^v?(\d+)\.(\d+)\.(\d+)(?![\d.])/);
  if (!m) return false;
  const got = [Number(m[1]), Number(m[2]), Number(m[3])];
  for (let i = 0; i < 3; i++) {
    if (got[i] !== MIN_VERSION[i]) return got[i] > MIN_VERSION[i];
  }
  return true;
}
function base64url(buf) {
  return buf.toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
function challengeOf(verifier) {
  return base64url(crypto3.createHash("sha256").update(verifier).digest());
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
async function clientFor(deps, base, callbackUrl) {
  if (!isText(callbackUrl)) return { reason: "client_config_missing" };
  const config = await deps.resolveClientConfig(base);
  if (!config || !isText(config.client_id)) return { reason: "client_config_missing" };
  if (config.redirect_uri !== callbackUrl) return { reason: "callback_mismatch" };
  return { config };
}
async function begin(req, deps) {
  const { input, context } = req;
  if (!isObject(input) || !isObject(context)) return failed("invalid_input");
  const keys = Object.keys(input);
  if (keys.length !== 1 || keys[0] !== "url" || typeof input.url !== "string") return failed("invalid_input");
  const base = normalizeInstanceUrl(input.url);
  if (base === void 0) return failed("invalid_url");
  const client2 = await clientFor(deps, base, context.callbackUrl);
  if ("reason" in client2) return failed(client2.reason);
  const res = await call(deps, `${base}/api/v1/version`, { method: "GET", headers: { Accept: "application/json" } });
  if (!res || res.status !== 200 || !isObject(res.data) || !versionSupported(res.data.version)) return failed("unsupported_version");
  return {
    kind: "input",
    screen: {
      title: "Gitea \u3067\u8A31\u53EF\u3059\u308B\u64CD\u4F5C",
      fields: [
        {
          name: "features",
          label: "\u5229\u7528\u3059\u308B\u64CD\u4F5C",
          type: "multiselect",
          required: true,
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label }))
        }
      ]
    },
    context: { v: 1, base }
  };
}
function baseOf(context) {
  if (!isObject(context) || context.v !== 1 || !isText(context.base)) return void 0;
  return normalizeInstanceUrl(context.base) === context.base ? context.base : void 0;
}
async function resumeInput(req, event, deps) {
  const base = baseOf(req.context);
  if (base === void 0) return failed("invalid_input");
  const start = req.start;
  if (!isObject(start)) return failed("invalid_input");
  const features = isObject(event.values) ? event.values.features : void 0;
  if (!Array.isArray(features) || features.length === 0) return failed("invalid_scope_selection");
  if (!features.every((f) => typeof f === "string" && Object.hasOwn(FEATURES, f))) return failed("invalid_scope_selection");
  const scopes = scopesFor(features);
  if (scopes.length === 0) return failed("invalid_scope_selection");
  const code_verifier = base64url(crypto3.randomBytes(48));
  const client2 = await clientFor(deps, base, start.callbackUrl);
  if ("reason" in client2) return failed(client2.reason);
  if (!isText(start.state)) return failed("invalid_input");
  const { client_id, redirect_uri } = client2.config;
  const query = new URLSearchParams({
    client_id,
    redirect_uri,
    response_type: "code",
    scope: scopes.join(" "),
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: "S256"
  });
  return {
    kind: "interaction",
    url: `${base}/login/oauth/authorize?${query.toString()}`,
    wait: { type: "callback" },
    context: { v: 1, base, scopes, code_verifier, redirect_uri }
  };
}
async function resumeCallback(req, event, deps) {
  const context = req.context;
  const base = baseOf(context);
  if (base === void 0 || !isObject(context)) return failed("invalid_input");
  const { scopes, code_verifier, redirect_uri } = context;
  if (!Array.isArray(scopes) || scopes.length === 0 || !scopes.every(isText)) return failed("invalid_input");
  if (!isText(code_verifier) || !isText(redirect_uri)) return failed("invalid_input");
  const params = event.params;
  if (!isObject(params)) return failed("callback_invalid");
  if (params.error !== void 0) return failed("authorization_denied");
  if (!isText(params.code)) return failed("callback_invalid");
  const config = await deps.resolveClientConfig(base);
  if (!config || !isText(config.client_id)) return failed("client_config_missing");
  const body = {
    grant_type: "authorization_code",
    code: params.code,
    redirect_uri,
    client_id: config.client_id,
    code_verifier
  };
  if (isText(config.client_secret)) body.client_secret = config.client_secret;
  const ex = await call(deps, `${base}/login/oauth/access_token`, {
    method: "POST",
    headers: { "Content-Type": "application/json", Accept: "application/json" },
    body: JSON.stringify(body)
  });
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed("exchange_failed");
  const token = ex.data;
  const access_token = token.access_token;
  deps.addSecret?.(access_token);
  if (isText(token.refresh_token)) deps.addSecret?.(token.refresh_token);
  let scopes_verified = false;
  if (token.scope !== void 0 && token.scope !== null && token.scope !== "") {
    if (typeof token.scope !== "string") return failed("scope_mismatch");
    const granted = token.scope.split(/\s+/).filter((s) => s !== "");
    if (granted.length > 0) {
      if (!scopesMatch(scopes, granted)) return failed("scope_mismatch");
      scopes_verified = true;
    }
  }
  const me = await call(deps, `${base}/api/v1/user`, {
    method: "GET",
    headers: { Authorization: `Bearer ${access_token}`, Accept: "application/json" }
  });
  if (!me || me.status !== 200 || !isObject(me.data) || !isText(me.data.login)) return failed("verification_failed");
  const credentials = { version: 1, url: base, access_token };
  if (isText(token.refresh_token)) credentials.refresh_token = token.refresh_token;
  if (typeof token.expires_in === "number" && Number.isFinite(token.expires_in) && token.expires_in > 0) {
    const at = (deps.now ?? Date.now)() + token.expires_in * 1e3;
    credentials.expires_at = new Date(at).toISOString().replace(/\.\d{3}Z$/, "Z");
  }
  credentials.scopes = scopes;
  credentials.scopes_verified = scopes_verified;
  credentials.login = me.data.login;
  return { kind: "completed", target: base, credentials };
}
function isRegistrationRequest(req) {
  return isObject(req) && (req.op === "begin" || req.op === "resume");
}
async function handleRegistration(req, deps) {
  if (req.op === "begin") return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed("invalid_input");
  if (event.type === "input") return resumeInput(req, event, deps);
  if (event.type === "callback") return resumeCallback(req, event, deps);
  return failed("invalid_input");
}

// src/gitea/lib/client-config.ts
var CLIENT_CONFIG_ENV = "SUPERBASH_GITEA_OAUTH_CLIENTS_FILE";
var MAX_BYTES = 1024 * 1024;
var isObject2 = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText2 = (v) => typeof v === "string" && v !== "";
function entryOf(v) {
  if (!isObject2(v)) return void 0;
  if (!isText2(v.instance) || normalizeInstanceUrl(v.instance) !== v.instance) return void 0;
  if (!isText2(v.client_id) || !isText2(v.redirect_uri)) return void 0;
  if (v.client_secret !== void 0 && !isText2(v.client_secret)) return void 0;
  const out = { instance: v.instance, client_id: v.client_id, redirect_uri: v.redirect_uri };
  if (isText2(v.client_secret)) out.client_secret = v.client_secret;
  return out;
}
function readClients(env) {
  const file = env[CLIENT_CONFIG_ENV];
  if (!isText2(file) || !path7.isAbsolute(file)) return void 0;
  let text;
  try {
    if (fs7.statSync(file).size > MAX_BYTES) return void 0;
    text = fs7.readFileSync(file, "utf8");
  } catch {
    return void 0;
  }
  try {
    const v = JSON.parse(text);
    return Array.isArray(v) ? v : void 0;
  } catch {
    return void 0;
  }
}
function clientConfigResolver(env) {
  return (instance) => {
    const clients = readClients(env);
    if (!clients) return void 0;
    const hits = clients.filter((c) => isObject2(c) && c.instance === instance);
    if (hits.length !== 1) return void 0;
    return entryOf(hits[0]);
  };
}

// src/gitea/command/credential/register.ts
var args3 = {
  stdinJson: { type: "boolean", description: "stdin \u3092 1 \u884C\u306E JSON\uFF08\u767B\u9332\u306E\u8981\u6C42\u3002op \u306F begin \u304B resume\uFF09\u3068\u3057\u3066\u8AAD\u3080\uFF08\u5FC5\u9808\uFF09" }
};
var register = defineCommand({
  meta: { name: "register", description: "Gitea \u306E\u8CC7\u683C\u60C5\u5831\u306E\u767B\u9332\u306E 1 step \u3092\u9032\u3081\u308B\uFF08Superbash \u306E server \u306E\u767B\u9332\u306E\u7D4C\u8DEF\u3060\u3051\u304C\u4F7F\u3046\uFF09\u3002stdin \u306E 1 \u884C\u306E JSON\uFF08\u767B\u9332\u306E\u8981\u6C42\uFF09\u3092\u53D7\u3051\u3001stdout \u306B 1 \u884C\u306E JSON\uFF08\u6B21\u306E step\uFF09\u3092\u8FD4\u3059\u3002token \u306E\u624B\u5165\u529B\u306F\u53D7\u3051\u306A\u3044\u3002\u4FDD\u5B58\u30FB\u914D\u7F6E\u306F\u3057\u306A\u3044\u3002" },
  args: args3,
  async run({ args: parsed }) {
    const values = valuesOf(args3, parsed);
    if (values.stdinJson !== true) throw new UsageError("--stdin-json \u304C\u8981\u308B\uFF08\u767B\u9332\u306E\u8981\u6C42\u306F stdin \u306E 1 \u884C\u306E JSON \u3067\u53D7\u3051\u308B\uFF09");
    const raw = (await readStdinText()).replace(/\r?\n$/, "");
    if (raw === "" || /[\r\n]/.test(raw)) throw new UsageError("stdin \u304C 1 \u884C\u306E JSON \u3067\u306A\u3044");
    let req;
    try {
      req = JSON.parse(raw);
    } catch {
      throw new UsageError("stdin \u304C 1 \u884C\u306E JSON \u3067\u306A\u3044");
    }
    if (!isRegistrationRequest(req)) throw new UsageError("stdin \u304C\u767B\u9332\u306E\u8981\u6C42\u306E\u5F62\u3067\u306A\u3044");
    const resolve = clientConfigResolver(process.env);
    const step = await handleRegistration(req, {
      resolveClientConfig: async (instance) => {
        const config = await resolve(instance);
        if (config?.client_secret) addSecret(config.client_secret);
        return config;
      },
      addSecret
    });
    process.stdout.write(JSON.stringify(step) + "\n");
    process.exitCode = EXIT.OK;
  }
});

// src/gitea/command/credential/index.ts
var credential = defineCommand({
  meta: { name: "credential", description: "project scope \u306E\u8CC7\u683C\u60C5\u5831\u306E\u64CD\u4F5C" },
  subCommands: { register }
});

// src/gitea/main.ts
var main = defineCommand({
  meta: {
    name: "gitea",
    version: "0.9.0",
    description: "Gitea \u306E repo \u3068 release \u3092\u4F5C\u308B\uFF08\u5B9F\u969B\u306B\u4F5C\u3089\u308C\u308B\uFF09\u3002Gitea \u306E URL \u306F\u547C\u3076\u6642\u306E --url \u3067\u53D7\u3051\u3001token \u306F git credential fill \u3067\u5F15\u304F\u3002"
  },
  subCommands: { help, repo, release, credential }
});

// src/gitea/module.ts
var run2 = makeRun(main, "gitea");

// src/gitea/cli.ts
process.exitCode = await run2(process.argv.slice(2));
