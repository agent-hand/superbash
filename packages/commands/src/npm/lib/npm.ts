// npm publish。登録済みの資格情報の経路だけを使う。
// host の .npmrc・npm の設定・env の認証・proxy は読まない。npm も tar も起こさない。
// 印（PROJECT_STATE_ENV）も stdin も無い直接の起動は、旧い npm CLI へ戻さず固定の文で断る。

import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';

import { normalizeUrl } from '../../lib/common.ts';
import { UsageError } from '../../lib/errors.ts';
import { PROJECT_STATE_ENV } from '../../lib/credentials.ts';
import { registerTokenSecret } from './credential.ts';
import { receiveCredentialInput } from './credential-input.ts';
import { checkDestination, checkRegisteredCredential } from './registered.ts';
import { checkPublishTarget, pingRegistry, putPackage } from './http.ts';
import { packDir, readTarballFile } from './pack.ts';

const ACCESS = new Set(['public', 'restricted']);
const TAG_RE = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
const PING_FETCH_TIMEOUT_MS = 10_000;
const PUT_TIMEOUT_MS = 9 * 60 * 1000;
const TARBALL_MAX_BYTES = 256 * 1024 * 1024;

const DIRECT_REFUSAL =
  '印も stdin も無い直接の起動では publish しない。登録済みの資格情報だけを使い、host の認証も npm の CLI も使わない（npm は起動していない）';

const INPUT_ERRORS = Object.freeze({
  absent: 'Superbash の server からの起動だが、stdin に資格情報が渡されていない。host の認証は使わない（npm は起動していない）',
  timeout: 'stdin の資格情報を読み切れない（時間切れ）。host の認証は使わない（npm は起動していない）',
  too_large: 'stdin の資格情報を読み切れない（上限の大きさを超えた）。host の認証は使わない（npm は起動していない）',
  read_error: 'stdin の資格情報を読み切れない（読取りの error）。host の認証は使わない（npm は起動していない）',
  tty: 'stdin が端末なので資格情報を受けられない。host の認証は使わない（npm は起動していない）',
});

const MANIFEST_UNREADABLE =
  'package の manifest（package.json）を読めないので publish しない（npm は起動していない）';
const MANIFEST_PRIVATE = 'package が private なので publish しない（npm は起動していない）';
const MANIFEST_VERSION =
  'package の version が SemVer として読めないので publish しない（npm は起動していない）';
const MANIFEST_TAG_RANGE =
  'tag が SemVer の範囲として読めるので publish しない（npm は起動していない）';
const MANIFEST_UNSCOPED =
  'scope の無い package に restricted は指定できないので publish しない（npm は起動していない）';
const BAD_CONFIG_TAG =
  'package の publishConfig.tag の値が不正なので publish しない（npm は起動していない）';
const BAD_CONFIG_ACCESS =
  'package の publishConfig.access の値が不正なので publish しない（npm は起動していない）';
const PACK_FAILED = 'tarball を用意できないので publish しない（npm は起動していない）';
const PING_FAILED = 'registry に届かない。publish は走らせていない';
const PUT_FAILED = 'npm publish が失敗: 送信に失敗した';

const LIFECYCLE_HOOKS = Object.freeze(['prepublishOnly', 'prepack', 'prepare', 'postpack', 'publish', 'postpublish']);

/** dir の package.json が断る条件に当たれば固定の文、当たらなければ null。 */
function dirRefusal(pkg) {
  if (!pkg || typeof pkg !== 'object') return null;
  const scripts = pkg.scripts && typeof pkg.scripts === 'object' && !Array.isArray(pkg.scripts) ? pkg.scripts : null;
  if (scripts) {
    for (const h of LIFECYCLE_HOOKS) {
      if (!Object.prototype.hasOwnProperty.call(scripts, h)) continue;
      const v = scripts[h];
      if (typeof v !== 'string') {
        return `dir の package.json の scripts.${h} が文字列で無いので、dir からは publish しない。完成した tarball を渡す事（npm は起動していない）`;
      }
      if (v.length >= 1) {
        return `dir の package.json の scripts.${h} が空で無いので、dir からは publish しない。完成した tarball を渡す事（npm は起動していない）`;
      }
    }
  }
  for (const key of ['bundleDependencies', 'bundledDependencies']) {
    const b = pkg[key];
    if (b === true || (Array.isArray(b) && b.length > 0)) {
      return `dir の package.json の ${key} が空で無いので、dir からは publish しない。完成した tarball を渡す事（npm は起動していない）`;
    }
  }
  return null;
}

function checkOptions(values) {
  if (values.tag !== undefined && !TAG_RE.test(values.tag)) throw new UsageError(`tag の形が不正: ${values.tag}`);
  if (values.access !== undefined && !ACCESS.has(values.access)) throw new UsageError('access は public か restricted');
}

function resolveTarget(target, cwd) {
  const abs = path.resolve(cwd, target);
  let st;
  try {
    st = fs.statSync(abs);
  } catch {
    throw new UsageError(`target が無い: ${abs}`);
  }
  if (st.isDirectory()) return { abs, kind: 'dir' };
  if (st.isFile() && /\.(tgz|tar\.gz)$/.test(abs)) return { abs, kind: 'tarball' };
  throw new UsageError(`target は dir か tarball（.tgz・.tar.gz）でなければならない: ${abs}`);
}

function packageJsonFromTar(buf) {
  let off = 0;
  while (off + 512 <= buf.length) {
    const h = buf.subarray(off, off + 512);
    if (h.every((b) => b === 0)) break;
    const field = (start, len) => {
      const end = h.indexOf(0, start);
      return h.toString('utf8', start, end >= start && end < start + len ? end : start + len);
    };
    const size = parseInt(field(124, 12).trim() || '0', 8);
    if (!Number.isFinite(size) || size < 0) return null;
    const prefix = field(345, 155);
    const name = prefix ? `${prefix}/${field(0, 100)}` : field(0, 100);
    const type = h[156];
    if ((type === 0 || type === 0x30) && name === 'package/package.json') {
      if (off + 512 + size > buf.length) return null;
      return JSON.parse(buf.toString('utf8', off + 512, off + 512 + size));
    }
    off += 512 + Math.ceil(size / 512) * 512;
  }
  return null;
}

function readManifestInProcess(t) {
  try {
    if (t.kind === 'dir') return JSON.parse(fs.readFileSync(path.join(t.abs, 'package.json'), 'utf8'));
    return packageJsonFromTar(zlib.gunzipSync(fs.readFileSync(t.abs), { maxOutputLength: TARBALL_MAX_BYTES }));
  } catch {
    return null;
  }
}

function manifestObject(pkg) {
  return pkg !== null && typeof pkg === 'object' && !Array.isArray(pkg) ? pkg : null;
}

function fieldString(pkg, key) {
  return pkg && typeof pkg[key] === 'string' ? pkg[key] : null;
}

function tagLooksLikeRange(tag) {
  return /^[\s]*([\^~><=*]|v\d|\d)/.test(tag) || /\|\|/.test(tag);
}

function versionReadable(v) {
  return typeof v === 'string' && /^v?\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/.test(v);
}

function resolveSendTagAccess(values, pkg) {
  const pc = pkg && pkg.publishConfig && typeof pkg.publishConfig === 'object' && !Array.isArray(pkg.publishConfig) ? pkg.publishConfig : null;
  if (pc && Object.prototype.hasOwnProperty.call(pc, 'tag')) {
    const t = pc.tag;
    if (typeof t !== 'string' || t === '' || !TAG_RE.test(t)) return { ok: false, error: BAD_CONFIG_TAG };
  }
  if (pc && Object.prototype.hasOwnProperty.call(pc, 'access')) {
    const a = pc.access;
    if (typeof a !== 'string' || !ACCESS.has(a)) return { ok: false, error: BAD_CONFIG_ACCESS };
  }
  const tag = values.tag !== undefined ? values.tag : pc && typeof pc.tag === 'string' ? pc.tag : 'latest';
  const access = values.access !== undefined ? values.access : pc && typeof pc.access === 'string' ? pc.access : null;
  return { ok: true, tag, access };
}

function transportOf(ctx) {
  return ctx.transport && typeof ctx.transport.pingRegistry === 'function' ? ctx.transport : { pingRegistry, putPackage };
}

function packerOf(ctx) {
  return ctx.packer && typeof ctx.packer.packDir === 'function' ? ctx.packer : { packDir, readTarballFile };
}

function safeText(ctx, value) {
  const s = value === undefined || value === null ? '' : String(value);
  return typeof ctx.redact === 'function' ? ctx.redact(s) : s;
}

function inputError(input) {
  if (input.state === 'absent') return INPUT_ERRORS.absent;
  return INPUT_ERRORS[input.reason] || INPUT_ERRORS.read_error;
}

/**
 * 登録済みの資格情報を使う経路。順は仕様 14.3。npm も tar も起こさない。
 * 結果の key は現行の契約のまま。結果の tag・access・registry は明示の引数か null。
 */
async function publishRegistered(values, ctx, input, asked, t) {
  const pkg = manifestObject(readManifestInProcess(t));
  const name = fieldString(pkg, 'name');
  const version = fieldString(pkg, 'version');
  const base = {
    registry: asked,
    target: t.abs,
    targetKind: t.kind,
    name,
    version,
    tag: values.tag ?? null,
    access: values.access ?? null,
    dryRun: values.dryRun,
    pingSkipped: false,
  };
  const refuse = (error) => ({ exitCode: 1, result: { ok: false, ...base, error: safeText(ctx, error) } });
  if (input.state !== 'present') return refuse(inputError(input));
  const c = checkRegisteredCredential(input.text, { now: typeof ctx.now === 'function' ? ctx.now() : Date.now() });
  if (!c.ok) return refuse(c.error);
  if (!pkg) return refuse(MANIFEST_UNREADABLE);
  if (t.kind === 'dir') {
    const why = dirRefusal(pkg);
    if (why) return refuse(why);
  }
  const d = checkDestination(c.credential, {
    asked,
    publishConfigRegistry: pkg.publishConfig ? pkg.publishConfig.registry : undefined,
    name,
  });
  if (!d.ok) return refuse(d.error);
  const send = resolveSendTagAccess(values, pkg);
  if (!send.ok) return refuse(send.error);
  if (pkg.private === true) return refuse(MANIFEST_PRIVATE);
  if (!versionReadable(version)) return refuse(MANIFEST_VERSION);
  if (tagLooksLikeRange(send.tag)) return refuse(MANIFEST_TAG_RANGE);
  if (send.access === 'restricted' && typeof name === 'string' && !name.startsWith('@')) return refuse(MANIFEST_UNSCOPED);

  const packer = packerOf(ctx);
  const packed = await (t.kind === 'dir' ? packer.packDir(t.abs, pkg) : packer.readTarballFile(t.abs));
  if (!packed || packed.ok !== true) return refuse((packed && packed.error) || PACK_FAILED);

  const dest = d.registry;
  // 14.3 の 8: URL の origin と prefix の検査は ping より先（K-50）。
  const destOk = checkPublishTarget({ registry: dest, name });
  if (!destOk.ok) return refuse(destOk.error);
  ctx.stderr.write(
    `publish: ${ctx.label}: ${name || path.basename(t.abs)}${version ? '@' + version : ''} -> ${dest}${values.dryRun ? '（dry-run）' : ''}\n`,
  );
  const transport = transportOf(ctx);
  const ping = await transport.pingRegistry({ registry: dest, token: c.credential.token, timeoutMs: PING_FETCH_TIMEOUT_MS });
  if (!ping || ping.ok !== true) return refuse((ping && ping.error) || PING_FAILED);
  if (values.dryRun) return { exitCode: 0, result: { ok: true, ...base } };

  const put = await transport.putPackage({
    registry: dest,
    token: c.credential.token,
    manifest: pkg,
    tarball: packed.tarball,
    tag: send.tag,
    access: send.access,
    timeoutMs: PUT_TIMEOUT_MS,
  });
  if (!put || put.ok !== true) return refuse((put && put.error) || PUT_FAILED);
  return { exitCode: 0, result: { ok: true, ...base } };
}

async function publishInner(values, ctx, input) {
  if (input.state === 'present') registerTokenSecret(input.text, ctx.addSecret);
  const bound = ctx.env[PROJECT_STATE_ENV] !== undefined;
  checkOptions(values);
  const asked = values.registry === undefined ? null : normalizeUrl(values.registry, '--registry').href;
  const t = resolveTarget(values.target, ctx.cwd || process.cwd());
  // 上限を超える stdin と端末の stdin は使い方の誤り（終了 code 2。仕様 3.5・4.2・K-08）。引数の検査の後に置く。
  if (input.state === 'unreadable' && (input.reason === 'too_large' || input.reason === 'tty')) {
    throw new UsageError(INPUT_ERRORS[input.reason]);
  }
  if (!bound && input.state === 'absent') {
    const pkg = manifestObject(readManifestInProcess(t));
    return {
      exitCode: 1,
      result: {
        ok: false,
        registry: asked,
        target: t.abs,
        targetKind: t.kind,
        name: fieldString(pkg, 'name'),
        version: fieldString(pkg, 'version'),
        tag: values.tag ?? null,
        access: values.access ?? null,
        dryRun: values.dryRun,
        pingSkipped: false,
        error: DIRECT_REFUSAL,
      },
    };
  }
  return publishRegistered(values, ctx, input, asked, t);
}

async function publishPackage(values, ctx) {
  let input;
  if ('credentialInput' in ctx) {
    input = ctx.credentialInput === undefined ? { state: 'absent' } : { state: 'present', text: ctx.credentialInput };
  } else {
    input = await receiveCredentialInput();
  }
  return publishInner(values, ctx, input);
}

export { publishPackage };
