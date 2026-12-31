// npm の Private Registry の登録（#49。仕様 docs/specs/npm-credential-registration.md の 12 章。12.13 の技術候補）の、宛先と公開設定の読取り。
// - 接続先の origin は持たない。registry の URL は登録の入力（begin の input の registry）で受ける。argv・env・host の設定からは読まない。
// - 製品に固有の文字列（公開設定の接頭辞、Web login の path）を置くのは、この file だけ（tests/static.test.js が、この file と npm の dist だけを、文字列の完全一致で許す）。
// - 要求の宛先は、どれも <base> に相対の path を繋いで作る（12.4.1）。応答の本文の値は宛先に使わない。

/** 初期の入力の registryType の値。 */
export const NPMJS_TYPE = 'npmjs';
export const PRIVATE_TYPE = 'private-registry';

/** <base> に相対の path（先頭に `/` を付けない。12.4.1）。 */
export const UI_OPTIONS_PATH = '-/static/ui-options.js';
export const WEB_LOGIN_PATH = '-/verdaccio/sec/login';
export const TOKENS_PATH = '-/npm/v1/tokens';
export const WHOAMI_PATH = '-/whoami';

/** 公開設定の本文の形（この接頭辞で始まり `;` で終わる時だけ、間を JSON として読む。12.4）。 */
export const UI_OPTIONS_PREFIX = 'window.__VERDACCIO_BASENAME_UI_OPTIONS=';

/** 読取りで確かめた版（12.9）。これ以外は、版が不明として失敗にする（未決の版へ処理を広げない）。 */
export const SUPPORTED_VERSIONS: readonly string[] = ['6.11.6', '7.0.0', '7.2.1'];

/** http を受ける host（合成の試験の loopback だけ。loopback で無い http は未合意なので受けない。12.13）。 */
const LOOPBACK_HOSTS: readonly string[] = ['127.0.0.1', 'localhost', '[::1]'];
const MAX_URL_LENGTH = 2048;

export const isSupportedVersion = (v: unknown): v is string => typeof v === 'string' && SUPPORTED_VERSIONS.includes(v);

/** 版の系（6 か 7）。 */
export const seriesOf = (version: string): number => Number(version.split('.')[0]);

/**
 * 入力の registry の URL を <base> にする（12.4.1）: query と fragment を除き、path の末尾に `/` を補う。
 * https（loopback だけ http も）で、userinfo の無い URL の時だけ返す。合わない時は null。
 */
export function privateBase(value: unknown): string | null {
  if (typeof value !== 'string' || value === '' || value.length > MAX_URL_LENGTH) return null;
  let u: URL;
  try {
    u = new URL(value);
  } catch {
    return null;
  }
  if (u.protocol !== 'https:' && !(u.protocol === 'http:' && LOOPBACK_HOSTS.includes(u.hostname))) return null;
  if (u.username !== '' || u.password !== '') return null;
  u.search = '';
  u.hash = '';
  if (!u.pathname.endsWith('/')) u.pathname += '/';
  return u.href;
}

/** <base> に相対の path を繋いだ URL。origin が変わる・<base> の外へ出る時は null。 */
export function privateUrl(base: string, rel: string): string | null {
  let b: URL;
  let u: URL;
  try {
    b = new URL(base);
    u = new URL(rel, b);
  } catch {
    return null;
  }
  if (u.origin !== b.origin || !u.href.startsWith(b.href)) return null;
  if (u.username !== '' || u.password !== '' || u.search !== '' || u.hash !== '') return null;
  return u.href;
}

/** 公開設定の本文から版を読む（文字列として読むだけで、script として評価しない）。読めない・確かめた版で無い時は null。 */
export function publicVersion(text: string): string | null {
  if (!text.startsWith(UI_OPTIONS_PREFIX) || !text.endsWith(';')) return null;
  let v: unknown;
  try {
    v = JSON.parse(text.slice(UI_OPTIONS_PREFIX.length, -1));
  } catch {
    return null;
  }
  if (v === null || typeof v !== 'object' || Array.isArray(v)) return null;
  const version = (v as Record<string, unknown>).version;
  return isSupportedVersion(version) ? version : null;
}
