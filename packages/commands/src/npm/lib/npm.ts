// npm publish: tarball か dir を registry に publish する（npm publish を引数の配列で起動）。
// registry は呼ぶ時の --registry で受ける。無ければ npm 自身の設定のまま（宛先を持たない）。
// 認証は host の npm の設定（npm login）をそのまま使う。token は読まない。

import fs from 'node:fs';
import path from 'node:path';

import { normalizeUrl } from '../../lib/common.ts';
import { EnvError, FailError, UsageError } from '../../lib/errors.ts';
import { which, run, firstLines } from '../../lib/proc.ts';
import { PROJECT_STATE_ENV } from '../../lib/credentials.ts';
// 内部の口（ctx.credentialInput）がある時だけ使う。無い時の動きは上の説明のまま（host の npm の設定）。
import { NPMJS_REGISTRY, checkCredential, makeIsolation, readCredentialInput, registerTokenSecret } from './credential.ts';

const ACCESS = new Set(['public', 'restricted']);
const TAG_RE = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
// publish の前に registry へ届くかを確かめる上限。届かない時に npm の retry（3 回・約 70 秒）を待たせない。
const PING_FETCH_TIMEOUT_MS = 10_000;
const PING_PROCESS_TIMEOUT_MS = PING_FETCH_TIMEOUT_MS + 5_000;

function checkOptions(values) {
  if (values.tag !== undefined && !TAG_RE.test(values.tag)) throw new UsageError(`tag の形が不正: ${values.tag}`);
  if (values.access !== undefined && !ACCESS.has(values.access)) throw new UsageError('access は public か restricted');
}

/** target を絶対 path にして、tarball（file）か dir かを決める。 */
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

async function readManifest(t, env) {
  try {
    if (t.kind === 'dir') return JSON.parse(fs.readFileSync(path.join(t.abs, 'package.json'), 'utf8'));
    const tar = which('tar', env);
    if (!tar) return null;
    const r = await run(tar, ['-xzOf', t.abs, 'package/package.json'], { env, timeout: 30_000 });
    return r.status === 0 ? JSON.parse(r.stdout) : null;
  } catch {
    return null;
  }
}

function sameRegistry(a, b) {
  const norm = (u) => String(u).replace(/\/+$/, '');
  return norm(a) === norm(b);
}

function parseJson(text) {
  const s = String(text);
  const i = s.indexOf('{');
  if (i < 0) return null;
  try {
    return JSON.parse(s.slice(i));
  } catch {
    return null;
  }
}

/**
 * registry に短い上限（retry 無し）で届くかを確かめる（npm ping）。届けば null、届かなければ理由の文字列。
 * registry が null の時は --registry を付けず、npm 自身の設定の既定の registry に対して確かめる
 * （呼ぶ側は、scope 付きか publishConfig.registry を持つ package では呼ばない）。
 * launchd 常駐の process は macOS のローカルネットワーク制限で社内の registry に届かない事があり、
 * その時 npm publish は retry で長く待つうえ、dry-run では失敗を握りつぶして終了 0 を返す。
 */
async function checkReachable(npm, registry, { env, cwd, redact, extraArgs = [] }) {
  const r = await run(
    npm,
    ['ping', ...(registry ? ['--registry', registry] : []), '--fetch-retries=0', `--fetch-timeout=${PING_FETCH_TIMEOUT_MS}`, ...extraArgs],
    { env, cwd, timeout: PING_PROCESS_TIMEOUT_MS },
  );
  if (!r.error && r.status === 0 && !r.timedOut) return null;
  const why = r.timedOut ? '時間切れ' : r.error ? r.error.code || r.error.message : `npm ping が終了 code ${r.status}`;
  const detail = firstLines(redact(r.stderr || r.stdout));
  return redact(
    `registry に届かない（${why}）${registry ? ': ' + registry : '（npm 自身の設定の registry）'}。publish は走らせていない。` +
      'launchd 常駐の process では macOS のローカルネットワーク制限で届かない可能性がある。' +
      (detail ? '\n' + detail : ''),
  );
}

/**
 * @param {object} values 引数
 * @param {{ label: string, env, stderr, redact, cwd? }} ctx
 */
async function publishInner(values, ctx, session) {
  const { env, redact } = ctx;
  // 内部の口: 共通側が stdin で渡した資格情報の文字列（公開の引数では無い。無ければ現行の動き）。
  const credIn = ctx.credentialInput;
  if (credIn !== undefined) registerTokenSecret(credIn, ctx.addSecret); // 他の出力より先に伏せる対象へ足す
  // Superbash の server からの起動の印。値（valid・missing・invalid）は見ず、在る事だけで判別する。
  // 印が在る時は、stdin に資格情報が無くても登録済みの経路として扱い、下で断る（host の npm の設定へ切り替えない）。
  // 印が無い直接の起動は現行のまま。
  const bound = env[PROJECT_STATE_ENV] !== undefined;
  const useCred = credIn !== undefined || bound;
  checkOptions(values);
  // --registry が無ければ null（npm 自身の設定のまま。--registry も scope の registry も渡さない）。
  const asked = values.registry === undefined ? null : normalizeUrl(values.registry, '--registry').href;
  // 登録済みの資格情報を使う実行は npmjs に固定する（他の registry へ Token を送らない）。
  const registry = useCred ? NPMJS_REGISTRY : asked;
  const t = resolveTarget(values.target, ctx.cwd || process.cwd());
  const npm = which('npm', env);
  if (!npm) throw new EnvError('npm が PATH に無い');

  const pkg = await readManifest(t, env);
  const name = pkg && typeof pkg.name === 'string' ? pkg.name : null;
  const version = pkg && typeof pkg.version === 'string' ? pkg.version : null;

  // --registry を付けた時、package が別の registry を指していたら出さない（誤って別の所に出さないため）。
  const pcReg = pkg && pkg.publishConfig && pkg.publishConfig.registry;
  if (registry && typeof pcReg === 'string' && !sameRegistry(pcReg, registry)) {
    throw new FailError('package の publishConfig.registry が指定の registry と違うので publish しない');
  }

  const args = ['publish', t.abs];
  if (registry) args.push('--registry', registry);
  args.push('--json');
  if (registry && name && name.startsWith('@')) args.push(`--${name.split('/')[0]}:registry=${registry}`); // scope の registry の設定に負けない
  if (values.tag !== undefined) args.push('--tag', values.tag);
  if (values.access !== undefined) args.push('--access', values.access);
  if (values.dryRun) args.push('--dry-run');

  ctx.stderr.write(
    `publish: ${ctx.label}: ${name || path.basename(t.abs)}${version ? '@' + version : ''} -> ${registry || 'npm の設定の registry'}${values.dryRun ? '（dry-run）' : ''}\n`,
  );
  let cwd = t.kind === 'dir' ? t.abs : path.dirname(t.abs);
  let npmEnv = env;
  let pingExtra = [];
  let publishExtra = [];
  const base = {
    registry,
    target: t.abs,
    targetKind: t.kind,
    name,
    version,
    tag: values.tag ?? null,
    access: values.access ?? null,
    dryRun: values.dryRun,
  };
  if (useCred) {
    // どれかに通らない時は npm ping も npm publish も起動しない。host の認証へは切り替えない。
    // 結果の形は既存のまま（U-8: 新しい key・識別子を公開の結果へ足さない）。
    const refuse = (error) => ({ exitCode: 1, result: { ok: false, ...base, error } });
    if (credIn === undefined) {
      return refuse('Superbash の server からの起動だが、stdin に資格情報が渡されていない。host の認証は使わない（npm は起動していない）');
    }
    if (asked !== null && !sameRegistry(asked, NPMJS_REGISTRY)) {
      return refuse(`登録済みの資格情報は ${NPMJS_REGISTRY} だけに使う。指定の registry へは送らない（npm は起動していない）`);
    }
    const c = checkCredential(credIn, { name, now: typeof ctx.now === 'function' ? ctx.now() : Date.now() });
    if (!c.ok) return refuse(c.error);
    const iso = makeIsolation({ token: c.token, env });
    session.cleanup = iso.cleanup;
    // cwd は現行のまま（package の dir）。project の .npmrc は iso の --prefix で読ませない。
    npmEnv = iso.env;
    pingExtra = iso.pingArgs; // Token の無い設定
    publishExtra = iso.publishArgs;
  }
  // publish（dry-run 含む）の前に registry へ届くかを確かめる。届かなければ publish を走らせない。
  // --registry が無く、package が scope 付きか publishConfig.registry を持つ時、npm publish は scope の registry や
  // publishConfig の registry へ出すが、npm ping はそれを見ず npm の既定の registry だけを叩く（別の所を確かめて誤判定する）。
  // その時は ping を省き、publish 自身に任せる（出力の pingSkipped で分かる）。
  base.pingSkipped = !registry && ((name !== null && name.startsWith('@')) || typeof pcReg === 'string');
  if (base.pingSkipped) {
    ctx.stderr.write('publish: npm ping を省く（scope か publishConfig.registry の registry は ping で確かめられない）。publish に任せる\n');
  } else {
    const unreachable = await checkReachable(npm, registry, { env: npmEnv, cwd, redact, extraArgs: pingExtra });
    if (unreachable) return { exitCode: 1, result: { ok: false, ...base, error: unreachable } };
  }
  const r = await run(npm, [...args, ...publishExtra], { env: npmEnv, cwd });
  if (r.error || r.status !== 0 || r.timedOut) {
    const why = r.timedOut ? '時間切れ' : r.error ? r.error.code || r.error.message : `npm が終了 code ${r.status}`;
    const detail = firstLines(redact(r.stderr || r.stdout));
    return { exitCode: 1, result: { ok: false, ...base, error: redact(`npm publish が失敗: ${why}${detail ? '\n' + detail : ''}`) } };
  }
  const out = parseJson(r.stdout);
  if (out && typeof out.name === 'string') base.name = out.name;
  if (out && typeof out.version === 'string') base.version = out.version;
  return { exitCode: 0, result: { ok: true, ...base } };
}

/** 一時の設定（登録済みの資格情報を使う時だけ作る）を、成功・失敗・時間切れ・例外のどの終わり方でも消す。 */
async function publishPackage(values, ctx) {
  const session = { cleanup: () => {} };
  try {
    // 呼ぶ側が ctx.credentialInput を渡していなければ、stdin から読む（pipe で渡された時だけ。無ければ undefined）。
    const credentialInput = 'credentialInput' in ctx ? ctx.credentialInput : await readCredentialInput();
    return await publishInner(values, credentialInput === undefined ? ctx : { ...ctx, credentialInput }, session);
  } finally {
    session.cleanup();
  }
}

export { publishPackage };
