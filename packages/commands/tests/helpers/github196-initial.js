'use strict';
// #196 A（初回登録）専用の合成 fixture。fetch の差し替えだけで、どこへも接続しない。実 GitHub・実 App・秘密は使わない。
// 値は全て合成の目印。B の helper（github196-reauth.js）とは独立に持つ。

const crypto = require('node:crypto');

const WEB = 'http://127.0.0.1:9/web';
const API = 'http://127.0.0.1:9/api';
const CB = 'http://127.0.0.1:9/credential/callback';
const HOME = 'http://127.0.0.1:9/home';
const SLUG = 'superbash-0a1b2c3d';
const CLIENT_ID = 'Iv1.synthetic196a';
const SECRET = 'synthetic-client-secret-196a';
const PEM = 'SYNTHETIC-PEM-196a';
const HOOK = 'synthetic-webhook-secret-196a';
const ACCESS = 'synthetic-access-196a';
const REFRESH = 'synthetic-refresh-196a';
const MCODE = 'mcode_SYNTH-1';
const OCODE = 'ocode-SYNTH-2';
const MARK = 'SYNTHETIC-RESPONSE-BODY-MARK';
const NOW = 1800000000000;
const ACCESS_TTL = 28800;
const REFRESH_TTL = 15897600;
const FULL = { administration: 'write', contents: 'write', metadata: 'read' };

const KEY = {
  conv: `POST /api/app-manifests/${MCODE}/conversions`,
  token: 'POST /web/login/oauth/access_token',
  inst: 'GET /api/user/installations',
  repos: 'GET /api/user/installations/77/repositories',
};

const start = (n) => ({ registrationId: 'r196a', state: `state-${n}`, callbackUrl: CB });

const token = (over = {}) => ({
  access_token: ACCESS,
  refresh_token: REFRESH,
  expires_in: ACCESS_TTL,
  refresh_token_expires_in: REFRESH_TTL,
  token_type: 'bearer',
  ...over,
});

const conversion = (over = {}) => ({
  id: 196,
  slug: SLUG,
  client_id: CLIENT_ID,
  client_secret: SECRET,
  pem: PEM,
  webhook_secret: HOOK,
  owner: { login: 'Synth-Org' },
  permissions: { ...FULL },
  ...over,
});

/** PKCE の S256。 */
const challenge = (verifier) => crypto.createHash('sha256').update(verifier).digest('base64url');

/**
 * 合成の世界。o.type は 'User' か 'Organization'（既定）、o.selection は 'all'（既定）か 'selected'。
 * routes の値は { status, data } か { status, raw }、'network'（接続の失敗）、または (その key の何回目か) => それら。無い key は 404。
 */
function world(o = {}) {
  const org = o.type !== 'User';
  const login = org ? 'Synth-Org' : 'Synth-User';
  const account = { login, id: org ? 5 : 6, type: org ? 'Organization' : 'User' };
  const features = o.features ?? ['repo.create'];
  const app = { slug: SLUG, clientId: CLIENT_ID, clientSecret: SECRET, ownerLogin: login };
  const repos = [
    { id: 1001, full_name: `${login}/alpha` },
    { id: 1002, full_name: `${login}/beta` },
  ];
  const inst = {
    id: 77,
    app_slug: SLUG,
    suspended_at: null,
    account,
    repository_selection: o.selection ?? 'all',
    permissions: { ...FULL },
    ...(o.installation ?? {}),
  };
  const table = {
    [KEY.conv]: { status: 201, data: conversion({ owner: { login } }) },
    [KEY.token]: { status: 200, data: token() },
    [KEY.inst]: { status: 200, data: { installations: [inst] } },
    [KEY.repos]: { status: 200, data: { repositories: repos } },
    ...(o.routes ?? {}),
  };
  const calls = [];
  const hits = {};
  const fetch = async (url, init = {}) => {
    const u = new URL(String(url));
    const key = `${init.method} ${u.pathname}`;
    hits[key] = (hits[key] ?? 0) + 1;
    calls.push({ key, url: String(url), method: init.method, headers: init.headers ?? {}, body: init.body });
    const hit = table[key];
    const out = typeof hit === 'function' ? hit(hits[key]) : hit;
    if (out === 'network') throw new Error('synthetic network error');
    if (!out) return { status: 404, text: async () => JSON.stringify({ message: 'Not Found' }) };
    return { status: out.status, text: async () => (typeof out.raw === 'string' ? out.raw : JSON.stringify(out.data)) };
  };
  return {
    calls,
    table,
    app,
    account,
    inst,
    repos,
    target: login.toLowerCase(),
    values: { features, owner: org ? login : '' },
    installations(list) {
      table[KEY.inst] = { status: 200, data: { installations: list } };
    },
    repositories(list) {
      table[KEY.repos] = { status: 200, data: { repositories: list } };
    },
    deps: {
      endpoints: { web: WEB, api: API, home: HOME },
      fetch,
      now: () => NOW,
      random: () => Buffer.from('0a1b2c3d', 'hex'),
    },
  };
}

module.exports = {
  WEB, API, CB, HOME, SLUG, CLIENT_ID, SECRET, PEM, HOOK, ACCESS, REFRESH, MCODE, OCODE, MARK, NOW, ACCESS_TTL, REFRESH_TTL, FULL, KEY,
  start, token, conversion, challenge, world,
};
