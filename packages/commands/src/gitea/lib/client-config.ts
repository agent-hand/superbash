// gitea の OAuth client の設定の resolver（#45。docs/specs/gitea-credential-registration.md 5.5）。
// - 置き場は仕様で未確定。ここでは env が指す JSON file（絶対 path）から読む。値を code・manifest に持たない。
//   env の名前と file の形は、#102 の独立試験の仮置き（helper の JUNCTION）と同じにしてある。
//   この env は合成の fixture のための仮の口であり、本番の公開 I/F として承認されていない（Board の指示 bb-9v3txg）。
//   本番の client の設定の置き場は未決（仕様 5.5・Q1）。決まるまで、この口の機能を広げない。
// - file の形: [{ instance, client_id, redirect_uri, client_secret? }] の配列。
// - instance は正規化済みの URL（registration.ts の normalizeInstanceUrl の結果と同じ文字列）で、完全一致で引く。
// - 無い・読めない・形が違う・同じ instance が 2 件以上の時は「無し」を返す。他の取得方法へ fallback しない。

import fs from 'node:fs';
import path from 'node:path';

import { normalizeInstanceUrl, type ClientConfig, type ClientConfigResolver } from './registration.ts';

/** client の設定の file を指す env（絶対 path）。 */
export const CLIENT_CONFIG_ENV = 'SUPERBASH_GITEA_OAUTH_CLIENTS_FILE';
const MAX_BYTES = 1024 * 1024;

type Env = Record<string, string | undefined>;
const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';

/** file の 1 件を型に合わせる。合わなければ undefined。 */
function entryOf(v: unknown): ClientConfig | undefined {
  if (!isObject(v)) return undefined;
  if (!isText(v.instance) || normalizeInstanceUrl(v.instance) !== v.instance) return undefined;
  if (!isText(v.client_id) || !isText(v.redirect_uri)) return undefined;
  if (v.client_secret !== undefined && !isText(v.client_secret)) return undefined;
  const out: ClientConfig = { instance: v.instance, client_id: v.client_id, redirect_uri: v.redirect_uri };
  if (isText(v.client_secret)) out.client_secret = v.client_secret;
  return out;
}

function readClients(env: Env): unknown[] | undefined {
  const file = env[CLIENT_CONFIG_ENV];
  if (!isText(file) || !path.isAbsolute(file)) return undefined;
  let text: string;
  try {
    if (fs.statSync(file).size > MAX_BYTES) return undefined;
    text = fs.readFileSync(file, 'utf8');
  } catch {
    return undefined;
  }
  try {
    const v = JSON.parse(text);
    return Array.isArray(v) ? v : undefined;
  } catch {
    return undefined;
  }
}

/** env から resolver を作る。file は引く度に読む（1 process で 1 回の要求）。 */
export function clientConfigResolver(env: Env): ClientConfigResolver {
  return (instance: string) => {
    const clients = readClients(env);
    if (!clients) return undefined;
    const hits = clients.filter((c) => isObject(c) && c.instance === instance);
    if (hits.length !== 1) return undefined;
    return entryOf(hits[0]);
  };
}
