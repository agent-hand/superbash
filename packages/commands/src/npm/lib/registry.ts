// npm の登録（#49）の接続先。正規の registry の 1 つに固定する（docs/specs/npm-credential-registration.md 4 章・5.2）。
// - 接続先の文字列の定数を置くのは、この file だけ（tests/static.test.js が、この file と npm の dist だけを明示で許す）。
// - argv・env・設定 file から接続先を変える口は置かない。試験は、関数の引数（deps）か process の中の fetch の差し替えで合成の registry へ向ける。

/** 登録の要求を送る registry（末尾は `/`）。 */
export const NPM_REGISTRY = 'https://registry.npmjs.org/';

/** loginUrl・doneUrl・authUrl として受ける公式の host（port の無い形だけ）。認証の値は、この他へ送らない。 */
export const OFFICIAL_HOSTS: readonly string[] = ['registry.npmjs.org', 'www.npmjs.com'];

/** https で、公式の host で、userinfo の無い URL の時だけ URL を返す。合わない時は null。 */
export function officialUrl(value: unknown, hosts: readonly string[] = OFFICIAL_HOSTS): URL | null {
  if (typeof value !== 'string' || value === '') return null;
  let u: URL;
  try {
    u = new URL(value);
  } catch {
    return null;
  }
  if (u.protocol !== 'https:') return null;
  if (u.username !== '' || u.password !== '') return null;
  if (!hosts.includes(u.host)) return null;
  return u;
}
