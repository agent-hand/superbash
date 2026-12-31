'use strict';
// #196 B 専用。合成の fetch 差し替えだけ。127.0.0.1 へは接続しない。実 GitHub・実 App・秘密は使わない。

const WEB = 'http://127.0.0.1:9/web';
const API = 'http://127.0.0.1:9/api';
const CB = 'http://127.0.0.1:9/credential/callback';
const HOME = 'http://127.0.0.1:9/home';
const SECRET = 'synthetic-client-secret-do-not-use';
const PEM = '-----BEGIN SYNTHETIC PEM-----';
const HOOK = 'synthetic-webhook-secret';
const APP = { slug: 'superbash-0a1b2c3d', clientId: 'Iv1.synthetic', clientSecret: SECRET, ownerLogin: 'Synth-Org' };
const NOW = 1800000000000;

const start = (n) => ({ registrationId: 'r1', state: `state-${n}`, callbackUrl: CB });

function installation(over = {}) {
  return {
    id: 77,
    app_slug: APP.slug,
    suspended_at: null,
    account: { login: 'Synth-Org', id: 5, type: 'Organization' },
    repository_selection: 'all',
    permissions: { administration: 'write', metadata: 'read', contents: 'write' },
    ...over,
  };
}

const token = (over = {}) => ({
  access_token: 'synthetic-access',
  refresh_token: 'synthetic-refresh',
  expires_in: 28800,
  refresh_token_expires_in: 15897600,
  ...over,
});

function conversion(over = {}) {
  return {
    slug: APP.slug,
    client_id: APP.clientId,
    client_secret: SECRET,
    pem: PEM,
    webhook_secret: HOOK,
    owner: { login: 'Synth-Org' },
    permissions: { administration: 'write', metadata: 'read', contents: 'write' },
    ...over,
  };
}

function routes(over = {}) {
  return {
    'POST /api/app-manifests/manifest-code_1/conversions': { status: 201, data: conversion() },
    'POST /web/login/oauth/access_token': { status: 200, data: token() },
    'GET /api/user/installations': { status: 200, data: { installations: [installation()] } },
    'GET /api/user/installations/77/repositories': { status: 200, data: { repositories: [] } },
    ...over,
  };
}

function world(table = routes()) {
  const calls = [];
  const secrets = [];
  const fetch = async (url, init = {}) => {
    calls.push({ url: String(url), init });
    const hit = table[`${init.method} ${new URL(url).pathname}`];
    const out = typeof hit === 'function' ? hit() : hit;
    if (!out) return { status: 404, text: async () => '{"message":"Not Found"}' };
    return { status: out.status, text: async () => JSON.stringify(out.data) };
  };
  return {
    calls,
    secrets,
    deps: {
      endpoints: { web: WEB, api: API, home: HOME },
      fetch,
      now: () => NOW,
      random: () => Buffer.from('0a1b2c3d', 'hex'),
      addSecret: (v) => secrets.push(v),
    },
  };
}

const creates = (calls) => calls.filter((c) => /app-manifests|settings\/apps/.test(c.url));

module.exports = {
  WEB, API, CB, HOME, SECRET, PEM, HOOK, APP, NOW,
  start, installation, token, conversion, routes, world, creates,
};
