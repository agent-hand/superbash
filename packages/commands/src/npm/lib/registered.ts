// 登録済みの資格情報（stdin の 1 行の JSON）を、登録した registry と宛先が一致する時だけ通す。
// 検査だけを行う。HTTP・子 process・host の設定（env・設定 file・fs）は読まない。
// error の文に stdin の内容・token・registry の URL を入れない（項目の名前だけ）。例外は投げない。

import { CREDENTIAL_REF, NPMJS_REGISTRY } from './credential.ts';

// credential.ts の TOKEN_RE と同じ条件。そちらは export していないので、式だけを写す。
const GRANULAR_TOKEN_RE = /^[A-Za-z0-9._~+\/=-]+$/;
const ONE_LINE_RE = /^[^\r\n]+\n?$/;
// HTTP header に載せられない改行・制御文字。private-registry の token はこれ以外の形を見ない。
const CONTROL_RE = /[\u0000-\u001f\u007f\u2028\u2029]/;

/** 親が文言を合わせるための固定文。関数はこの値だけを error に入れる。 */
export const REGISTERED_ERRORS = Object.freeze({
  stdin: '資格情報の入力が型に合わない（stdin）。npm は起動していない',
  notOneLine: '資格情報の入力が型に合わない（1 行の JSON で無い）。npm は起動していない',
  notObject: '資格情報の入力が型に合わない（JSON の object で無い）。npm は起動していない',
  credentialRef: '資格情報の入力が型に合わない（credentialRef）。npm は起動していない',
  credentials: '資格情報の入力が型に合わない（credentials）。npm は起動していない',
  kind: '資格情報の入力が型に合わない（kind）。npm は起動していない',
  registry: '資格情報の入力が型に合わない（registry）。npm は起動していない',
  token: '資格情報の入力が型に合わない（token）。npm は起動していない',
  targetType: '資格情報の入力が型に合わない（targetType）。npm は起動していない',
  targetName: '資格情報の入力が型に合わない（targetName）。npm は起動していない',
  permission: '資格情報の入力が型に合わない（permission）。npm は起動していない',
  expiresAt: '資格情報の入力が型に合わない（expiresAt）。npm は起動していない',
  expiresInDays: '資格情報の入力が型に合わない（expiresInDays）。npm は起動していない',
  now: '資格情報の入力が型に合わない（now）。npm は起動していない',
  expired: '資格情報の期限が過ぎている。npm は起動していない',
  nameUnreadable: '資格情報の対象と package が一致しない（package の名前を読めない）。npm は起動していない',
  name: '資格情報の対象と package が一致しない（名前）。npm は起動していない',
  destRegistry: '資格情報の登録先と宛先が一致しない（registry）。npm は起動していない',
  destPublishConfig: '資格情報の登録先と宛先が一致しない（publishConfig.registry）。npm は起動していない',
});

function fail(error) {
  return { ok: false, error };
}

function parseLoose(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

function isLoopbackHost(hostname) {
  if (hostname === 'localhost' || hostname === '[::1]') return true;
  const m = hostname.match(/^127\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/);
  if (!m) return false;
  return m.slice(1).every((part) => Number(part) <= 255);
}

/**
 * registry の base。URL として読み、query と fragment を除き、path の末尾が / で無ければ足した href。
 * 読めない値は null。userinfo は残す（宛先の比較で、認証情報の付いた表記を登録先と同一にしない）。
 * @param {unknown} value
 * @returns {string | null}
 */
function normalizeRegistryBase(value) {
  if (typeof value !== 'string' || value === '') return null;
  let u;
  try {
    u = new URL(value);
  } catch {
    return null;
  }
  if (u.host === '') return null;
  u.search = '';
  u.hash = '';
  if (!u.pathname.endsWith('/')) u.pathname = `${u.pathname}/`;
  return u.href;
}

function registrySchemeOk(raw) {
  let u;
  try {
    u = new URL(raw);
  } catch {
    return false;
  }
  if (u.username !== '' || u.password !== '') return false;
  if (u.protocol === 'https:') return true;
  if (u.protocol === 'http:' && isLoopbackHost(u.hostname)) return true;
  return false;
}

function expiresOk(expiresAt, now, allowNull) {
  if (expiresAt === null) return allowNull ? { ok: true, expiresAt: null } : fail(REGISTERED_ERRORS.expiresAt);
  if (typeof expiresAt !== 'string') return fail(REGISTERED_ERRORS.expiresAt);
  const expires = Date.parse(expiresAt);
  if (!Number.isFinite(expires)) return fail(REGISTERED_ERRORS.expiresAt);
  if (expires <= now) return fail(REGISTERED_ERRORS.expired);
  return { ok: true, expiresAt };
}

/**
 * stdin の文字列を検査する（手順 1〜6）。HTTP も子 process も出さない。
 * @param {string | undefined} text stdin の全体。渡されていない時は undefined
 * @param {{ now: number }} opt now は実行の時刻（ms）
 * @returns {{ ok: true, credential: { kind: 'granular' | 'private-registry', registry: string, token: string, expiresAt: string | null, targetType?: 'package' | 'scope', targetName?: string } } | { ok: false, error: string }}
 */
function checkRegisteredCredential(text, opt) {
  const now = opt && opt.now;
  if (typeof now !== 'number' || !Number.isFinite(now)) return fail(REGISTERED_ERRORS.now);
  if (text === undefined) return fail(REGISTERED_ERRORS.stdin);
  if (typeof text !== 'string' || !ONE_LINE_RE.test(text)) return fail(REGISTERED_ERRORS.notOneLine);
  const v = parseLoose(text);
  if (!isObject(v)) return fail(REGISTERED_ERRORS.notObject);
  if (v.credentialRef !== CREDENTIAL_REF) return fail(REGISTERED_ERRORS.credentialRef);
  const c = v.credentials;
  if (!isObject(c)) return fail(REGISTERED_ERRORS.credentials);
  if (c.kind !== 'granular' && c.kind !== 'private-registry') return fail(REGISTERED_ERRORS.kind);
  if (typeof c.token !== 'string' || c.token === '') return fail(REGISTERED_ERRORS.token);
  if (c.kind === 'granular') {
    if (!GRANULAR_TOKEN_RE.test(c.token)) return fail(REGISTERED_ERRORS.token);
  } else if (CONTROL_RE.test(c.token)) {
    return fail(REGISTERED_ERRORS.token);
  }
  if (c.kind === 'granular') {
    if (c.registry !== NPMJS_REGISTRY) return fail(REGISTERED_ERRORS.registry);
  } else if (typeof c.registry !== 'string' || !registrySchemeOk(c.registry)) {
    return fail(REGISTERED_ERRORS.registry);
  }
  const registry = normalizeRegistryBase(c.registry);
  if (registry === null) return fail(REGISTERED_ERRORS.registry);
  if (c.kind === 'granular') {
    if (c.targetType !== 'package' && c.targetType !== 'scope') return fail(REGISTERED_ERRORS.targetType);
    if (typeof c.targetName !== 'string' || c.targetName === '') return fail(REGISTERED_ERRORS.targetName);
    if (c.targetType === 'scope' && (!c.targetName.startsWith('@') || c.targetName.includes('/'))) {
      return fail(REGISTERED_ERRORS.targetName);
    }
    if (c.permission !== 'read-write') return fail(REGISTERED_ERRORS.permission);
    if (typeof c.expiresInDays !== 'number' || !Number.isFinite(c.expiresInDays)) {
      return fail(REGISTERED_ERRORS.expiresInDays);
    }
  }
  const exp = expiresOk(c.expiresAt, now, c.kind === 'private-registry');
  if (!exp.ok) return exp;
  /** @type {{ kind: string, registry: string, token: string, expiresAt: string | null, targetType?: string, targetName?: string }} */
  const credential = {
    kind: c.kind,
    registry,
    token: c.token,
    expiresAt: exp.expiresAt,
  };
  if (c.kind === 'granular') {
    credential.targetType = c.targetType;
    credential.targetName = c.targetName;
  }
  return { ok: true, credential };
}

function namesMatch(credential, name) {
  if (credential.kind !== 'granular') return { ok: true };
  if (typeof name !== 'string' || name === '') return fail(REGISTERED_ERRORS.nameUnreadable);
  const type = credential.targetType;
  const target = credential.targetName;
  if (type !== 'package' && type !== 'scope') return fail(REGISTERED_ERRORS.targetType);
  if (typeof target !== 'string' || target === '') return fail(REGISTERED_ERRORS.targetName);
  if (type === 'package' ? name !== target : !name.startsWith(`${target}/`)) return fail(REGISTERED_ERRORS.name);
  return { ok: true };
}

function sameBase(registered, value, error) {
  const base = normalizeRegistryBase(value);
  if (base === null || base !== registered) return fail(error);
  return { ok: true };
}

/**
 * 対象と package の名前（granular だけ）と、宛先の一致を検査する（手順 7・8）。
 * asked は --registry の値か null。publishConfigRegistry は文字列の時だけ比べる。
 * どちらも無い時の宛先は登録先。通った時の registry は正規化済みの登録先（表記のゆれを宛先にしない）。
 * @param {{ kind: string, registry: string, targetType?: string, targetName?: string }} credential
 * @param {{ asked: string | null, publishConfigRegistry?: unknown, name: string | null }} opt
 * @returns {{ ok: true, registry: string } | { ok: false, error: string }}
 */
function checkDestination(credential, opt) {
  if (!isObject(credential) || (credential.kind !== 'granular' && credential.kind !== 'private-registry')) {
    return fail(REGISTERED_ERRORS.kind);
  }
  if (typeof credential.registry !== 'string') return fail(REGISTERED_ERRORS.registry);
  const registered = normalizeRegistryBase(credential.registry);
  if (registered === null || registered !== credential.registry) return fail(REGISTERED_ERRORS.registry);
  const asked = opt ? opt.asked : undefined;
  const name = opt && Object.prototype.hasOwnProperty.call(opt, 'name') ? opt.name : null;
  const publishConfigRegistry = opt ? opt.publishConfigRegistry : undefined;
  const named = namesMatch(credential, name);
  if (!named.ok) return named;
  if (asked !== null && asked !== undefined) {
    const askedOk = sameBase(registered, asked, REGISTERED_ERRORS.destRegistry);
    if (!askedOk.ok) return askedOk;
  }
  if (typeof publishConfigRegistry === 'string') {
    const pubOk = sameBase(registered, publishConfigRegistry, REGISTERED_ERRORS.destPublishConfig);
    if (!pubOk.ok) return pubOk;
  }
  return { ok: true, registry: registered };
}

export { normalizeRegistryBase, checkRegisteredCredential, checkDestination };
