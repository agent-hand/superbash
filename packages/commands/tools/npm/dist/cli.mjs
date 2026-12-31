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
var FailError = class extends Error {
  get exitCode() {
    return EXIT.FAIL;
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

// src/npm/lib/register.ts
import { randomBytes as nodeRandomBytes } from "node:crypto";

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

// src/npm/lib/registry.ts
var NPM_REGISTRY = "https://registry.npmjs.org/";
var OFFICIAL_HOSTS = ["registry.npmjs.org", "www.npmjs.com"];
function officialUrl(value, hosts = OFFICIAL_HOSTS) {
  if (typeof value !== "string" || value === "") return null;
  let u;
  try {
    u = new URL(value);
  } catch {
    return null;
  }
  if (u.protocol !== "https:") return null;
  if (u.username !== "" || u.password !== "") return null;
  if (!hosts.includes(u.host)) return null;
  return u;
}

// src/npm/lib/private-registry.ts
var NPMJS_TYPE = "npmjs";
var PRIVATE_TYPE = "private-registry";
var UI_OPTIONS_PATH = "-/static/ui-options.js";
var WEB_LOGIN_PATH = "-/verdaccio/sec/login";
var TOKENS_PATH = "-/npm/v1/tokens";
var WHOAMI_PATH = "-/whoami";
var UI_OPTIONS_PREFIX = "window.__VERDACCIO_BASENAME_UI_OPTIONS=";
var SUPPORTED_VERSIONS = ["6.11.6", "7.0.0", "7.2.1"];
var LOOPBACK_HOSTS = ["127.0.0.1", "localhost", "[::1]"];
var MAX_URL_LENGTH = 2048;
var isSupportedVersion = (v) => typeof v === "string" && SUPPORTED_VERSIONS.includes(v);
var seriesOf = (version) => Number(version.split(".")[0]);
function privateBase(value) {
  if (typeof value !== "string" || value === "" || value.length > MAX_URL_LENGTH) return null;
  let u;
  try {
    u = new URL(value);
  } catch {
    return null;
  }
  if (u.protocol !== "https:" && !(u.protocol === "http:" && LOOPBACK_HOSTS.includes(u.hostname))) return null;
  if (u.username !== "" || u.password !== "") return null;
  u.search = "";
  u.hash = "";
  if (!u.pathname.endsWith("/")) u.pathname += "/";
  return u.href;
}
function privateUrl(base, rel) {
  let b;
  let u;
  try {
    b = new URL(base);
    u = new URL(rel, b);
  } catch {
    return null;
  }
  if (u.origin !== b.origin || !u.href.startsWith(b.href)) return null;
  if (u.username !== "" || u.password !== "" || u.search !== "" || u.hash !== "") return null;
  return u.href;
}
function publicVersion(text) {
  if (!text.startsWith(UI_OPTIONS_PREFIX) || !text.endsWith(";")) return null;
  let v;
  try {
    v = JSON.parse(text.slice(UI_OPTIONS_PREFIX.length, -1));
  } catch {
    return null;
  }
  if (v === null || typeof v !== "object" || Array.isArray(v)) return null;
  const version = v.version;
  return isSupportedVersion(version) ? version : null;
}

// src/npm/lib/register.ts
var PERMISSION = "read-write";
var EXPIRES = ["7", "30", "90"];
var RETRY_MIN_MS = 1e3;
var RETRY_MAX_MS = 3e4;
var HTTP_TIMEOUT_MS = 15e3;
var MAX_REPLY_CHARS = 256 * 1024;
var DAY_MS = 864e5;
var NAME_PREFIX = "superbash-";
var NAME_RE = /^superbash-[0-9a-f]{16}$/;
var PART = "[a-z0-9~-][a-z0-9._~-]*";
var PACKAGE_RE = new RegExp(`^(?:@${PART}/)?${PART}$`);
var SCOPE_RE = new RegExp(`^@${PART}$`);
var MAX_NAME_LENGTH = 214;
var isObj = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
var isText = (v) => typeof v === "string" && v !== "";
var onlyKeys = (o, keys) => Object.keys(o).every((k) => keys.includes(k));
var failed = (reason, exitCode = EXIT.OK) => ({ exitCode, result: { kind: "failed", reason } });
function targetOk(type, name) {
  if (typeof name !== "string" || name.length > MAX_NAME_LENGTH) return false;
  if (type === "package") return PACKAGE_RE.test(name);
  if (type === "scope") return SCOPE_RE.test(name);
  return false;
}
function issueOf(v) {
  if (!isObj(v)) return null;
  if (!onlyKeys(v, ["name", "packages", "scopes", "packages_and_scopes_permission", "expires"])) return null;
  if (typeof v.name !== "string" || !NAME_RE.test(v.name)) return null;
  if (v.packages_and_scopes_permission !== PERMISSION) return null;
  if (typeof v.expires !== "number" || !EXPIRES.includes(String(v.expires))) return null;
  const one = (list, type) => Array.isArray(list) && list.length === 1 && targetOk(type, list[0]) ? list[0] : null;
  const hasP = v.packages !== void 0;
  const hasS = v.scopes !== void 0;
  if (hasP === hasS) return null;
  const target = hasP ? one(v.packages, "package") : one(v.scopes, "scope");
  if (target === null) return null;
  return { name: v.name, ...hasP ? { packages: [target] } : { scopes: [target] }, packages_and_scopes_permission: PERMISSION, expires: v.expires };
}
function retryAfterMs(reply) {
  const h = (reply.headers.get("retry-after") ?? "").trim();
  if (!/^\d+(\.\d+)?$/.test(h)) return RETRY_MIN_MS;
  const ms = Number(h) * 1e3;
  if (!Number.isFinite(ms) || ms <= 0) return RETRY_MIN_MS;
  return Math.min(RETRY_MAX_MS, Math.max(RETRY_MIN_MS, Math.round(ms)));
}
function isOtpChallenge(reply) {
  if (reply.status !== 401) return false;
  const h = reply.headers.get("www-authenticate");
  if (h) return h.split(/,\s*/).map((s) => s.toLowerCase()).includes("otp");
  return /one-time pass/.test(reply.text);
}
var selectScreen = () => ({
  title: "npm Token \u306E\u5BFE\u8C61\u3068\u671F\u9650",
  fields: [
    { name: "targetType", label: "\u5BFE\u8C61\u306E\u7A2E\u985E", type: "select", required: true, options: [{ value: "package", label: "1 \u3064\u306E package" }, { value: "scope", label: "1 \u3064\u306E @scope" }] },
    { name: "targetName", label: "package \u306E\u540D\u524D\uFF08name \u304B @scope/name\uFF09\u3001\u307E\u305F\u306F @scope", type: "text", required: true },
    { name: "permission", label: "\u6A29\u9650", type: "select", required: true, options: [{ value: PERMISSION, label: "Read and write (publish and stage)" }] },
    { name: "expires", label: "\u671F\u9650\uFF08\u65E5\u6570\uFF09", type: "select", required: true, options: EXPIRES.map((d) => ({ value: d, label: `${d} \u65E5` })) }
  ]
});
var reauthScreen = () => ({
  title: "npm \u30D1\u30B9\u30EF\u30FC\u30C9\u306E\u518D\u5165\u529B",
  fields: [{ name: "password", label: "npm \u306E\u30D1\u30B9\u30EF\u30FC\u30C9", type: "password", required: true }]
});
var privateAuthScreen = () => ({
  title: "Private Registry \u306E\u8A8D\u8A3C",
  fields: [
    { name: "username", label: "ID", type: "text", required: true },
    { name: "password", label: "\u30D1\u30B9\u30EF\u30FC\u30C9", type: "password", required: true }
  ]
});
async function credentialRegister(_values, ctx, deps = {}) {
  const doFetch = deps.fetch ?? ((input, init) => globalThis.fetch(input, init));
  const now = deps.now ?? (() => /* @__PURE__ */ new Date());
  const randomBytes = deps.randomBytes ?? ((len) => nodeRandomBytes(len));
  const readInput = deps.readInput ?? (() => readStdinText());
  const registryHost = new URL(NPM_REGISTRY).host;
  async function call(method, url, opt = {}) {
    if (officialUrl(url.href) === null) return null;
    const headers = { accept: "application/json" };
    if (opt.body !== void 0) headers["content-type"] = "application/json";
    if (opt.authType) headers["npm-auth-type"] = opt.authType;
    if (opt.bearer && url.host === registryHost) headers.authorization = `Bearer ${opt.bearer}`;
    if (opt.otp) headers["npm-otp"] = opt.otp;
    try {
      const res = await doFetch(url.href, {
        method,
        headers,
        body: opt.body === void 0 ? void 0 : JSON.stringify(opt.body),
        redirect: "manual",
        signal: AbortSignal.timeout(HTTP_TIMEOUT_MS)
      });
      const text = String(await res.text());
      if (text.length > MAX_REPLY_CHARS) return null;
      let json = null;
      try {
        json = JSON.parse(text);
      } catch {
      }
      return { status: res.status, headers: res.headers, text, json };
    } catch {
      return null;
    }
  }
  async function begin() {
    const reply = await call("POST", new URL("-/v1/login", NPM_REGISTRY), { body: {}, authType: "web" });
    if (!reply || reply.status !== 200 || !isObj(reply.json)) return failed("login_start_failed");
    const loginUrl = officialUrl(reply.json.loginUrl);
    const doneUrl = officialUrl(reply.json.doneUrl);
    if (!loginUrl || !doneUrl) return failed("url_invalid");
    return {
      exitCode: EXIT.OK,
      result: { kind: "interaction", url: loginUrl.href, wait: { type: "poll", retryAfterMs: RETRY_MIN_MS }, context: { phase: "login", doneUrl: doneUrl.href } }
    };
  }
  async function pollDone(doneUrl, bearer) {
    const reply = await call("GET", doneUrl, { bearer });
    if (!reply) return null;
    if (reply.status === 202) return { pending: retryAfterMs(reply) };
    if (reply.status === 200 && isObj(reply.json) && isText(reply.json.token)) {
      ctx.addSecret(reply.json.token);
      return { token: reply.json.token };
    }
    return null;
  }
  async function issueToken(session, issue, password, otp) {
    const before = now().getTime();
    const target = (issue.packages ?? issue.scopes ?? [])[0];
    const body = { name: issue.name, password };
    if (issue.packages) body.packages = issue.packages;
    else body.scopes = issue.scopes;
    body.packages_and_scopes_permission = issue.packages_and_scopes_permission;
    body.expires = issue.expires;
    const reply = await call("POST", new URL("-/npm/v1/tokens", NPM_REGISTRY), { bearer: session, otp, body });
    if (!reply) return failed("issue_failed");
    if (isOtpChallenge(reply)) {
      if (otp !== void 0) return failed("otp_failed");
      const b2 = isObj(reply.json) ? reply.json : {};
      if (!isText(b2.authUrl) || !isText(b2.doneUrl)) return failed("otp_unsupported");
      const authUrl = officialUrl(b2.authUrl);
      const doneUrl = officialUrl(b2.doneUrl);
      if (!authUrl || !doneUrl) return failed("url_invalid");
      return {
        exitCode: EXIT.OK,
        result: {
          kind: "interaction",
          url: authUrl.href,
          wait: { type: "poll", retryAfterMs: RETRY_MIN_MS },
          context: { phase: "otp", session, issue, reauth: { password }, doneUrl: doneUrl.href }
        }
      };
    }
    if (reply.status < 200 || reply.status > 299 || !isObj(reply.json)) return failed("issue_failed");
    const b = reply.json;
    if (!isText(b.token)) return failed("issue_failed");
    ctx.addSecret(b.token);
    const same = (v, want) => Array.isArray(v) && v.length === want.length && v.every((x, i) => x === want[i]);
    const none = (v) => v === void 0 || v === null || Array.isArray(v) && v.length === 0;
    const targetSame = issue.packages ? same(b.packages, issue.packages) && none(b.scopes) : same(b.scopes, issue.scopes ?? []) && none(b.packages);
    if (!targetSame || b.packages_and_scopes_permission !== PERMISSION) return failed("issue_mismatch");
    if (b.packages_all === true || b.bypass_2fa === true || !none(b.orgs)) return failed("issue_mismatch");
    let expiresMs;
    if (b.expires === void 0 || b.expires === null) {
      expiresMs = before + issue.expires * DAY_MS;
    } else {
      const t = typeof b.expires === "string" ? Date.parse(b.expires) : NaN;
      if (!Number.isFinite(t) || t <= before || t > before + (issue.expires + 1) * DAY_MS) return failed("issue_mismatch");
      expiresMs = t;
    }
    if (!Number.isFinite(expiresMs)) return failed("issue_failed");
    return {
      exitCode: EXIT.OK,
      result: {
        kind: "completed",
        target,
        credentials: {
          kind: "granular",
          registry: NPM_REGISTRY,
          token: b.token,
          targetType: issue.packages ? "package" : "scope",
          targetName: target,
          permission: PERMISSION,
          expiresInDays: issue.expires,
          expiresAt: new Date(expiresMs).toISOString()
        }
      }
    };
  }
  const is2xx = (reply) => reply !== null && reply.status >= 200 && reply.status <= 299;
  async function callPrivate(method, base, rel, opt = {}) {
    const href = privateUrl(base, rel);
    if (href === null) return null;
    const headers = { accept: opt.authorization === void 0 && opt.body === void 0 ? "*/*" : "application/json" };
    if (opt.body !== void 0) headers["content-type"] = "application/json";
    if (opt.authorization !== void 0) headers.authorization = opt.authorization;
    try {
      const res = await doFetch(href, {
        method,
        headers,
        body: opt.body === void 0 ? void 0 : JSON.stringify(opt.body),
        redirect: "manual",
        signal: AbortSignal.timeout(HTTP_TIMEOUT_MS)
      });
      const text = String(await res.text());
      if (text.length > MAX_REPLY_CHARS) return null;
      let json = null;
      try {
        json = JSON.parse(text);
      } catch {
      }
      return { status: res.status, headers: res.headers, text, json };
    } catch {
      return null;
    }
  }
  async function privateBegin(registry) {
    const base = privateBase(registry);
    if (base === null) return failed("registry_invalid");
    const reply = await callPrivate("GET", base, UI_OPTIONS_PATH);
    const version = reply !== null && reply.status === 200 ? publicVersion(reply.text) : null;
    if (version === null) return failed("version_unknown");
    return { exitCode: EXIT.OK, result: { kind: "input", screen: privateAuthScreen(), context: { phase: "private-auth", registry: base, version } } };
  }
  async function privateIssue(base, version, username, password) {
    const body = { password, readonly: false, cidr_whitelist: [] };
    let authorization;
    if (seriesOf(version) === 6) {
      if (username.includes(":")) return failed("auth_failed");
      const basic = Buffer.from(`${username}:${password}`, "utf8").toString("base64");
      ctx.addSecret(basic);
      authorization = `Basic ${basic}`;
    } else {
      const login = await callPrivate("POST", base, WEB_LOGIN_PATH, { body: { username, password } });
      if (!is2xx(login) || !isObj(login.json) || !isText(login.json.token)) return failed("auth_failed");
      ctx.addSecret(login.json.token);
      authorization = `Bearer ${login.json.token}`;
    }
    const issued = await callPrivate("POST", base, TOKENS_PATH, { authorization, body });
    if (!is2xx(issued) || !isObj(issued.json) || !isText(issued.json.token)) return failed("issue_failed");
    const token = issued.json.token;
    ctx.addSecret(token);
    const who = await callPrivate("GET", base, WHOAMI_PATH, { authorization: `Bearer ${token}` });
    if (!is2xx(who) || !isObj(who.json) || who.json.username !== username) return failed("verify_failed");
    return { exitCode: EXIT.OK, result: { kind: "completed", target: base, credentials: { kind: PRIVATE_TYPE, registry: base, token, expiresAt: null } } };
  }
  const raw = (await readInput()).replace(/\r?\n$/, "");
  if (raw === "" || /[\r\n]/.test(raw)) return failed("bad_request", EXIT.USAGE);
  let req;
  try {
    req = JSON.parse(raw);
  } catch {
    return failed("bad_request", EXIT.USAGE);
  }
  if (!isObj(req)) return failed("bad_request", EXIT.USAGE);
  if (req.op === "begin") {
    const c2 = req.context;
    if (!isObj(req.input) || !isObj(c2) || !isText(c2.registrationId) || !isText(c2.state)) return failed("bad_request", EXIT.USAGE);
    const input = req.input;
    if (Object.keys(input).length === 0) return begin();
    if (!onlyKeys(input, ["registryType", "registry"])) return failed("bad_request");
    if (input.registryType === NPMJS_TYPE) return input.registry === void 0 || input.registry === "" ? begin() : failed("bad_request");
    if (input.registryType === PRIVATE_TYPE) return privateBegin(input.registry);
    return failed("bad_request");
  }
  if (req.op !== "resume") return failed("bad_request", EXIT.USAGE);
  const event = req.event;
  if (!isObj(event) || !("context" in req)) return failed("bad_request", EXIT.USAGE);
  if (event.type === "input" ? !isObj(event.values) : event.type === "callback" ? !isObj(event.params) : event.type !== "poll") {
    return failed("bad_request", EXIT.USAGE);
  }
  const c = req.context;
  if (!isObj(c)) return failed("bad_request");
  if (isObj(c.reauth)) ctx.addSecret(c.reauth.password);
  ctx.addSecret(c.session);
  const values = event.type === "input" ? event.values : null;
  if (values) ctx.addSecret(values.password);
  if (c.phase === "login") {
    if (event.type !== "poll" || !onlyKeys(c, ["phase", "doneUrl"])) return failed("bad_request");
    const doneUrl = officialUrl(c.doneUrl);
    if (!doneUrl) return failed("bad_request");
    const got = await pollDone(doneUrl);
    if (!got) return failed("login_poll_failed");
    if ("pending" in got) return { exitCode: EXIT.OK, result: { kind: "pending", retryAfterMs: got.pending, context: { phase: "login", doneUrl: doneUrl.href } } };
    return { exitCode: EXIT.OK, result: { kind: "input", screen: selectScreen(), context: { phase: "select", session: got.token } } };
  }
  if (c.phase === "select") {
    if (!values || !onlyKeys(c, ["phase", "session"]) || !isText(c.session)) return failed("bad_request");
    if (!onlyKeys(values, ["targetType", "targetName", "permission", "expires"])) return failed("selection_invalid");
    const { targetType, targetName, permission, expires } = values;
    if (!targetOk(targetType, targetName)) return failed("selection_invalid");
    if (permission !== PERMISSION || typeof expires !== "string" || !EXPIRES.includes(expires)) return failed("selection_invalid");
    const name = NAME_PREFIX + Buffer.from(randomBytes(8)).toString("hex");
    const issue = issueOf({
      name,
      ...targetType === "package" ? { packages: [targetName] } : { scopes: [targetName] },
      packages_and_scopes_permission: PERMISSION,
      expires: Number(expires)
    });
    if (!issue) return failed("selection_invalid");
    return { exitCode: EXIT.OK, result: { kind: "input", screen: reauthScreen(), context: { phase: "reauth", session: c.session, issue } } };
  }
  if (c.phase === "reauth") {
    if (!values || !onlyKeys(c, ["phase", "session", "issue"]) || !isText(c.session)) return failed("bad_request");
    const issue = issueOf(c.issue);
    if (!issue || !onlyKeys(values, ["password"]) || !isText(values.password)) return failed("bad_request");
    return issueToken(c.session, issue, values.password);
  }
  if (c.phase === "otp") {
    if (event.type !== "poll" || !onlyKeys(c, ["phase", "session", "issue", "reauth", "doneUrl"]) || !isText(c.session)) return failed("bad_request");
    const issue = issueOf(c.issue);
    const doneUrl = officialUrl(c.doneUrl);
    if (!issue || !doneUrl || !isObj(c.reauth) || !onlyKeys(c.reauth, ["password"]) || !isText(c.reauth.password)) return failed("bad_request");
    const got = await pollDone(doneUrl, c.session);
    if (!got) return failed("otp_failed");
    if ("pending" in got) {
      return {
        exitCode: EXIT.OK,
        result: { kind: "pending", retryAfterMs: got.pending, context: { phase: "otp", session: c.session, issue, reauth: { password: c.reauth.password }, doneUrl: doneUrl.href } }
      };
    }
    return issueToken(c.session, issue, c.reauth.password, got.token);
  }
  if (c.phase === "private-auth") {
    if (!values || !onlyKeys(c, ["phase", "registry", "version"])) return failed("bad_request");
    const base = privateBase(c.registry);
    if (base === null || base !== c.registry || !isSupportedVersion(c.version)) return failed("bad_request");
    if (!onlyKeys(values, ["username", "password"]) || !isText(values.username) || !isText(values.password)) return failed("bad_request");
    return privateIssue(base, c.version, values.username, values.password);
  }
  return failed("bad_request");
}

// src/npm/command/credential/register.ts
var args = {
  stdinJson: { type: "boolean", description: "stdin \u3092 1 \u884C\u306E JSON\uFF08RegistrationRequest\uFF09\u3068\u3057\u3066\u8AAD\u3080\uFF08\u767B\u9332\u5C02\u7528\u30D7\u30ED\u30C8\u30B3\u30EB\u306E\u5F62\u3002\u4ED8\u3051\u306A\u304F\u3066\u3082\u540C\u3058\uFF09" }
};
var register = defineCommand({
  meta: { name: "register", description: "npmjs.com \u306E Granular Access Token \u3092\u767A\u884C\u3057\u3066\u767B\u9332\u306E\u7D50\u679C\u3068\u3057\u3066\u8FD4\u3059\u3001\u767B\u9332\u5C02\u7528\u306E command\uFF08Superbash \u306E server \u304C\u767B\u9332\u306E\u6642\u3060\u3051\u8D77\u3053\u3059\uFF09\u3002stdin \u306E 1 \u884C\u306E JSON\uFF08RegistrationRequest\uFF09\u3092\u53D7\u3051\u30011 \u884C\u306E JSON\uFF08RegistrationStep\uFF09\u3092 stdout \u306B\u8FD4\u3059\u3002\u63A5\u7D9A\u5148\u306F\u6B63\u898F\u306E registry \u306B\u56FA\u5B9A\u3067\u3001host \u306E npm \u306E\u8A2D\u5B9A\u30FBenv \u306E token \u306F\u8AAD\u307E\u306A\u3044\u3002\u8CC7\u683C\u60C5\u5831\u306E\u4FDD\u5B58\u306F\u3057\u306A\u3044\u3002stdin \u304C RegistrationRequest \u3067\u7121\u3044\u6642\u306F\u3001registry \u3078\u8981\u6C42\u305B\u305A\u7D42\u4E86 code 2 \u3067\u7D42\u308F\u308B\u3002" },
  args,
  async run() {
    const { exitCode, result } = await credentialRegister({}, { stderr, addSecret });
    process.stdout.write(JSON.stringify(result) + "\n");
    process.exitCode = exitCode;
  }
});

// src/npm/command/credential/index.ts
var credential = defineCommand({
  meta: { name: "credential", description: "npmjs.com \u306E\u8CC7\u683C\u60C5\u5831\u306E\u767B\u9332" },
  subCommands: { register }
});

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

// src/npm/command/help.ts
var help = defineCommand({
  meta: { name: "help", description: "\u5B9A\u7FA9\uFF08.manifest/toolconfig.json\uFF09\u306E\u5185\u5BB9\u3092\u51FA\u3059\u3002\u5F15\u6570\u306F\u4E26\u3073\u306E\u540D\u524D\uFF08\u7701\u7565\u3059\u308B\u3068\u5168\u4F53\uFF09" },
  args: {
    words: { type: "positional", required: false, description: "\u4E26\u3073\u306E\u540D\u524D" }
  },
  run({ rawArgs }) {
    process.exitCode = runHelp({ tool: "npm", usage: "npm <\u4E26\u3073> ... | npm help [<\u4E26\u3073>]", writeJson, stderr }, rawArgs);
  }
});

// src/npm/lib/npm.ts
import fs3 from "node:fs";
import path3 from "node:path";

// src/lib/common.ts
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

// src/lib/proc.ts
import { spawn } from "node:child_process";
import fs2 from "node:fs";
import path2 from "node:path";
function isExecutableFile(p) {
  try {
    if (!fs2.statSync(p).isFile()) return false;
    fs2.accessSync(p, fs2.constants.X_OK);
    return true;
  } catch {
    return false;
  }
}
function which(cmd, env = process.env) {
  for (const dir of (env.PATH || "").split(path2.delimiter)) {
    if (!dir) continue;
    const p = path2.join(dir, cmd);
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

// src/npm/lib/npm.ts
var ACCESS = /* @__PURE__ */ new Set(["public", "restricted"]);
var TAG_RE = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
var PING_FETCH_TIMEOUT_MS = 1e4;
var PING_PROCESS_TIMEOUT_MS = PING_FETCH_TIMEOUT_MS + 5e3;
function checkOptions(values) {
  if (values.tag !== void 0 && !TAG_RE.test(values.tag)) throw new UsageError(`tag \u306E\u5F62\u304C\u4E0D\u6B63: ${values.tag}`);
  if (values.access !== void 0 && !ACCESS.has(values.access)) throw new UsageError("access \u306F public \u304B restricted");
}
function resolveTarget(target, cwd) {
  const abs = path3.resolve(cwd, target);
  let st;
  try {
    st = fs3.statSync(abs);
  } catch {
    throw new UsageError(`target \u304C\u7121\u3044: ${abs}`);
  }
  if (st.isDirectory()) return { abs, kind: "dir" };
  if (st.isFile() && /\.(tgz|tar\.gz)$/.test(abs)) return { abs, kind: "tarball" };
  throw new UsageError(`target \u306F dir \u304B tarball\uFF08.tgz\u30FB.tar.gz\uFF09\u3067\u306A\u3051\u308C\u3070\u306A\u3089\u306A\u3044: ${abs}`);
}
async function readManifest(t, env) {
  try {
    if (t.kind === "dir") return JSON.parse(fs3.readFileSync(path3.join(t.abs, "package.json"), "utf8"));
    const tar = which("tar", env);
    if (!tar) return null;
    const r = await run(tar, ["-xzOf", t.abs, "package/package.json"], { env, timeout: 3e4 });
    return r.status === 0 ? JSON.parse(r.stdout) : null;
  } catch {
    return null;
  }
}
function sameRegistry(a, b) {
  const norm = (u) => String(u).replace(/\/+$/, "");
  return norm(a) === norm(b);
}
function parseJson(text) {
  const s = String(text);
  const i = s.indexOf("{");
  if (i < 0) return null;
  try {
    return JSON.parse(s.slice(i));
  } catch {
    return null;
  }
}
async function checkReachable(npm, registry, { env, cwd, redact: redact2 }) {
  const r = await run(
    npm,
    ["ping", ...registry ? ["--registry", registry] : [], "--fetch-retries=0", `--fetch-timeout=${PING_FETCH_TIMEOUT_MS}`],
    { env, cwd, timeout: PING_PROCESS_TIMEOUT_MS }
  );
  if (!r.error && r.status === 0 && !r.timedOut) return null;
  const why = r.timedOut ? "\u6642\u9593\u5207\u308C" : r.error ? r.error.code || r.error.message : `npm ping \u304C\u7D42\u4E86 code ${r.status}`;
  const detail = firstLines(redact2(r.stderr || r.stdout));
  return redact2(
    `registry \u306B\u5C4A\u304B\u306A\u3044\uFF08${why}\uFF09${registry ? ": " + registry : "\uFF08npm \u81EA\u8EAB\u306E\u8A2D\u5B9A\u306E registry\uFF09"}\u3002publish \u306F\u8D70\u3089\u305B\u3066\u3044\u306A\u3044\u3002launchd \u5E38\u99D0\u306E process \u3067\u306F macOS \u306E\u30ED\u30FC\u30AB\u30EB\u30CD\u30C3\u30C8\u30EF\u30FC\u30AF\u5236\u9650\u3067\u5C4A\u304B\u306A\u3044\u53EF\u80FD\u6027\u304C\u3042\u308B\u3002` + (detail ? "\n" + detail : "")
  );
}
async function publishPackage(values, ctx) {
  const { env, redact: redact2 } = ctx;
  checkOptions(values);
  const registry = values.registry === void 0 ? null : normalizeUrl(values.registry, "--registry").href;
  const t = resolveTarget(values.target, ctx.cwd || process.cwd());
  const npm = which("npm", env);
  if (!npm) throw new EnvError("npm \u304C PATH \u306B\u7121\u3044");
  const pkg = await readManifest(t, env);
  const name = pkg && typeof pkg.name === "string" ? pkg.name : null;
  const version = pkg && typeof pkg.version === "string" ? pkg.version : null;
  const pcReg = pkg && pkg.publishConfig && pkg.publishConfig.registry;
  if (registry && typeof pcReg === "string" && !sameRegistry(pcReg, registry)) {
    throw new FailError("package \u306E publishConfig.registry \u304C\u6307\u5B9A\u306E registry \u3068\u9055\u3046\u306E\u3067 publish \u3057\u306A\u3044");
  }
  const args3 = ["publish", t.abs];
  if (registry) args3.push("--registry", registry);
  args3.push("--json");
  if (registry && name && name.startsWith("@")) args3.push(`--${name.split("/")[0]}:registry=${registry}`);
  if (values.tag !== void 0) args3.push("--tag", values.tag);
  if (values.access !== void 0) args3.push("--access", values.access);
  if (values.dryRun) args3.push("--dry-run");
  ctx.stderr.write(
    `publish: ${ctx.label}: ${name || path3.basename(t.abs)}${version ? "@" + version : ""} -> ${registry || "npm \u306E\u8A2D\u5B9A\u306E registry"}${values.dryRun ? "\uFF08dry-run\uFF09" : ""}
`
  );
  const cwd = t.kind === "dir" ? t.abs : path3.dirname(t.abs);
  const base = {
    registry,
    target: t.abs,
    targetKind: t.kind,
    name,
    version,
    tag: values.tag ?? null,
    access: values.access ?? null,
    dryRun: values.dryRun
  };
  base.pingSkipped = !registry && (name !== null && name.startsWith("@") || typeof pcReg === "string");
  if (base.pingSkipped) {
    ctx.stderr.write("publish: npm ping \u3092\u7701\u304F\uFF08scope \u304B publishConfig.registry \u306E registry \u306F ping \u3067\u78BA\u304B\u3081\u3089\u308C\u306A\u3044\uFF09\u3002publish \u306B\u4EFB\u305B\u308B\n");
  } else {
    const unreachable = await checkReachable(npm, registry, { env, cwd, redact: redact2 });
    if (unreachable) return { exitCode: 1, result: { ok: false, ...base, error: unreachable } };
  }
  const r = await run(npm, args3, { env, cwd });
  if (r.error || r.status !== 0 || r.timedOut) {
    const why = r.timedOut ? "\u6642\u9593\u5207\u308C" : r.error ? r.error.code || r.error.message : `npm \u304C\u7D42\u4E86 code ${r.status}`;
    const detail = firstLines(redact2(r.stderr || r.stdout));
    return { exitCode: 1, result: { ok: false, ...base, error: redact2(`npm publish \u304C\u5931\u6557: ${why}${detail ? "\n" + detail : ""}`) } };
  }
  const out = parseJson(r.stdout);
  if (out && typeof out.name === "string") base.name = out.name;
  if (out && typeof out.version === "string") base.version = out.version;
  return { exitCode: 0, result: { ok: true, ...base } };
}

// src/npm/command/publish.ts
var args2 = {
  registry: { type: "string", description: "publish \u3059\u308B registry \u306E URL\uFF08http \u304B https\u3002\u8A8D\u8A3C\u60C5\u5831\u3092\u5165\u308C\u306A\u3044\uFF09\u3002\u7701\u7565\u6642\u306F npm \u81EA\u8EAB\u306E\u8A2D\u5B9A\uFF08host \u306E npm \u306E\u8A2D\u5B9A\uFF09\u306E\u307E\u307E" },
  tag: { type: "string", description: "dist-tag\uFF08\u7701\u7565\u6642\u306F npm \u306E\u65E2\u5B9A\u306E latest\uFF09" },
  access: { type: "string", description: "public \u304B restricted\uFF08scope \u306E package \u306E\u516C\u958B\u7BC4\u56F2\u3002\u7701\u7565\u6642\u306F npm \u306E\u65E2\u5B9A\uFF09" },
  dryRun: { type: "boolean", description: "\u5B9F\u969B\u306B\u306F\u51FA\u3055\u305A\u3001npm \u306E dry-run \u3067\u78BA\u304B\u3081\u308B" },
  target: { type: "positional", required: true, description: "publish \u3059\u308B tarball\uFF08.tgz\u30FB.tar.gz\uFF09\u304B package \u306E dir\u3002\u76F8\u5BFE path \u306F\u8D77\u52D5\u3057\u305F cwd \u304B\u3089" }
};
var publish = defineCommand({
  meta: { name: "publish", description: "\u6307\u5B9A\u306E tarball \u304B dir \u3092 npm publish \u3067 registry \u306B publish \u3059\u308B\u3002registry \u306F --registry \u3067\u53D7\u3051\u3001\u7701\u7565\u6642\u306F npm \u81EA\u8EAB\u306E\u8A2D\u5B9A\u306E\u307E\u307E\uFF08wrapper \u306F\u5B9B\u5148\u3092\u6301\u305F\u306A\u3044\uFF09\u3002\u8A8D\u8A3C\u306F host \u306E npm login\uFF08host \u306E npm \u306E\u8A2D\u5B9A\uFF09\u3092\u305D\u306E\u307E\u307E\u4F7F\u3044\u3001wrapper \u306F token \u3092\u8AAD\u307E\u306A\u3044\u3002--registry \u3092\u4ED8\u3051\u305F\u6642\u3001package \u306E publishConfig.registry \u304C\u305D\u308C\u3068\u9055\u3048\u3070 publish \u3057\u306A\u3044\u3002publish\uFF08dry-run \u542B\u3080\uFF09\u306E\u524D\u306B\u3001--registry \u3092\u4ED8\u3051\u305F\u6642\u3001\u307E\u305F\u306F scope \u3082 publishConfig.registry \u3082\u7121\u3044 package \u306E\u6642\u306F\u3001\u305D\u306E registry\uFF08--registry \u304B npm \u306E\u65E2\u5B9A\u306E registry\uFF09\u306B\u77ED\u3044\u4E0A\u9650\uFF0810 \u79D2\u30FBretry \u7121\u3057\uFF09\u3067\u5C4A\u304F\u304B npm ping \u3067\u78BA\u304B\u3081\u3001\u5C4A\u304B\u306A\u3051\u308C\u3070 publish \u305B\u305A\u3059\u3050 ok:false\uFF08\u7D42\u4E86 code 1\uFF09\u3092\u8FD4\u3059\u3002--registry \u304C\u7121\u304F\u3001package \u304C scope \u4ED8\u304D\u304B publishConfig.registry \u3092\u6301\u3064\u6642\u306F\u3001npm ping \u304C\u5225\u306E registry \u3092\u78BA\u304B\u3081\u3066\u8AA4\u5224\u5B9A\u3059\u308B\u306E\u3067 ping \u3092\u7701\u304D\u3001publish \u81EA\u8EAB\u306B\u4EFB\u305B\u308B\uFF08\u51FA\u529B\u306E pingSkipped \u304C true\uFF09\uFF08launchd \u5E38\u99D0\u306E process \u306F macOS \u306E\u30ED\u30FC\u30AB\u30EB\u30CD\u30C3\u30C8\u30EF\u30FC\u30AF\u5236\u9650\u3067\u5C4A\u304B\u306A\u3044\u4E8B\u304C\u3042\u308B\uFF09\u3002dry-run \u306E\u6210\u529F\u306F registry \u306B\u5C4A\u304F\u4E8B\u3068\u8A8D\u8A3C\u3092\u4FDD\u8A3C\u3057\u306A\u3044\uFF08\u3053\u306E\u78BA\u304B\u3081\u306F\u5C4A\u304F\u4E8B\u3060\u3051\u3092\u624B\u5F53\u3066\u3059\u308B\uFF09\u3002\u5B9F\u969B\u306B\u516C\u958B\u3055\u308C\u308B\u306E\u3067\u3001dry-run \u3067\u78BA\u304B\u3081\u3066\u304B\u3089\u4F7F\u3046\u3002\u9577\u304F\u306A\u308A\u3046\u308B\u306E\u3067 run_in_background \u3067\u547C\u3076\u3002Claude Code \u306E 1 \u56DE\u306E\u547C\u3073\u51FA\u3057\u306E\u4E0A\u9650\uFF08\u65E2\u5B9A 60 \u79D2\u3001mcp \u8A2D\u5B9A\u306E timeout \u3067\u5EF6\u3070\u3059\uFF09\u3067\u6253\u3061\u5207\u3089\u308C\u3066\u3082 command \u306F\u8D70\u308A\u7D9A\u3051\u308B\u306E\u3067\u3001\u672C\u756A publish \u3092\u547C\u3073\u76F4\u3059\u524D\u306B registry \u306B\u51FA\u305F\u304B\u3092\u78BA\u304B\u3081\u308B\u3002" },
  args: args2,
  async run({ args: parsed }) {
    const values = valuesOf(args2, parsed);
    await runLeaf("npm", (ctx) => publishPackage(values, { ...ctx, label: "npm publish" }));
  }
});

// src/npm/main.ts
var main = defineCommand({
  meta: {
    name: "npm",
    version: "0.9.0",
    description: "npm \u306E package \u3092 publish \u3059\u308B\uFF08\u5B9F\u969B\u306B\u516C\u958B\u3055\u308C\u308B\uFF09\u3002host \u306E npm \u306E\u8A2D\u5B9A\uFF08npm login\uFF09\u3092\u4F7F\u3046\u3002"
  },
  subCommands: { help, publish, credential }
});

// src/npm/module.ts
var run2 = makeRun(main, "npm");

// src/npm/cli.ts
process.exitCode = await run2(process.argv.slice(2));
