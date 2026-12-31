'use strict';
// github の葉の試験（#109）の共通: 合成の資格情報、127.0.0.1 の偽の GitHub API server、葉の起動。
// 実在の token・account・repository、実際の GitHub への通信、実際の gh を使わない（固定仕様 8.1）。
// 葉は helpers/github-fixture.mjs を通して起動する（宛先の差し替えは試験の内部だけ。公開の引数・環境変数は足さない）。

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const { ROOT, makeTmp, rmTmp } = require('./env');

const NL = String.fromCharCode(10);
const CLI = path.join(ROOT, 'tools', 'github', 'dist', 'cli.mjs');
const FIXTURE = path.join(__dirname, 'github-fixture.mjs');
const API_HOST = 'api.github.com';
const UPLOAD_HOST = 'uploads.github.com';

// 合成の token。shaped は既知の接頭辞の形、plain は形に当たらない物（N-3: 形に頼らず値で伏せる事を確かめる）。
const TOKENS = Object.freeze({
  shaped: Object.freeze({ access: 'ghu_FAKEsynthetic0123456789abcdefABCDEF', refresh: 'ghr_FAKEsynthetic0123456789abcdefABCDEF' }),
  plain: Object.freeze({ access: 'zz-synthetic-access-7Qm2Xv9Lk4Rt', refresh: 'zz-synthetic-refresh-5Hn8Wc3Jp6Yd' }),
});

// 環境変数に入れておく、stdin の値と違う合成の値（8.1。葉はこれらを使わない）。
const ENV_TOKENS = Object.freeze({
  GH_TOKEN: 'env-gh-token-A1b2C3d4E5f6',
  GITHUB_TOKEN: 'env-github-token-G7h8I9j0K1l2',
  GH_ENTERPRISE_TOKEN: 'env-ghe-token-M3n4O5p6Q7r8',
  GITHUB_ENTERPRISE_TOKEN: 'env-github-ghe-token-S9t0U1v2',
});

// account.type の 2 つの値。固定仕様 5.5（UQ-3）は #52 の初回に GitHub の公式の応答と照合して固定するとしている。
// ここの値は、その照合までの仮の値である。照合の結果が違えば、この 1 か所を直す。
const ACCOUNT_TYPE = Object.freeze({ org: 'Organization', user: 'User' });

/** 合成の credentials（#100 第 2 版 6.1 の欄）。 */
function credentials({ tokens = TOKENS.shaped, login = 'example-org', type = ACCOUNT_TYPE.org, features = ['repo.create', 'release.create'], expiresAt = new Date(Date.now() + 3600 * 1000).toISOString() } = {}) {
  return {
    kind: 'github-app-user-token',
    accessToken: tokens.access,
    refreshToken: tokens.refresh,
    accessTokenExpiresAt: expiresAt,
    installationId: 987654321,
    account: { id: 424242, login, type },
    repositorySelection: 'all',
    repositories: [],
    features,
  };
}

/** stdin の 1 行の JSON（#89 P-27）。 */
function stdinOf(cred, credentialRef = 'github') {
  return JSON.stringify({ credentialRef, credentials: cred }) + NL;
}

const RE = {
  orgRepos: new RegExp('^/orgs/([^/]+)/repos$'),
  releases: new RegExp('^/repos/([^/]+)/([^/]+)/releases$'),
  release: new RegExp('^/repos/([^/]+)/([^/]+)/releases/([0-9]+)$'),
  assets: new RegExp('^/repos/([^/]+)/([^/]+)/releases/([0-9]+)/assets$'),
};

/** 記録した request の種類（順の確認に使う）。 */
function kindOf(q) {
  if (q.method === 'POST' && q.host === API_HOST && (RE.orgRepos.test(q.path) || q.path === '/user/repos')) return 'repo';
  if (q.method === 'POST' && q.host === API_HOST && RE.releases.test(q.path)) return 'create';
  if (q.method === 'POST' && q.host === UPLOAD_HOST && RE.assets.test(q.path)) return 'upload:' + q.query.name;
  if (q.method === 'PATCH' && q.host === API_HOST && RE.release.test(q.path)) return q.json && q.json.draft === false ? 'publish' : 'update';
  if (q.method === 'DELETE') return 'delete';
  return q.method + ' ' + q.path;
}

/**
 * 偽の GitHub API server（127.0.0.1 の空き port。api と uploads の両方を受け、x-fixture-host で分ける）。
 * handler(record, state) が { status, body, headers } を返せば、それを応答にする。'destroy' を返せば接続を切る。
 * uploadUrl(rel) があれば、release の応答の upload_url をその値にする。existing は予め置く release。
 */
async function startFakeGithub({ token, login = 'example-org', handler, uploadUrl, existing = [] } = {}) {
  const requests = [];
  const state = { nextId: 5001, releases: new Map(), created: [], repos: [], otherDeletes: [] };
  for (const e of existing) state.releases.set(e.id, { draft: false, prerelease: false, assets: [], ...e });
  const view = (rel) => ({
    id: rel.id,
    tag_name: rel.tag_name,
    name: rel.name,
    body: rel.body,
    target_commitish: rel.target_commitish,
    draft: rel.draft,
    prerelease: rel.prerelease,
    html_url: 'https://github.com/' + rel.owner + '/' + rel.repo + '/releases/tag/' + (rel.draft ? 'untagged-fake' + rel.id : rel.tag_name),
    upload_url: uploadUrl ? uploadUrl(rel) : 'https://' + UPLOAD_HOST + '/repos/' + rel.owner + '/' + rel.repo + '/releases/' + rel.id + '/assets{?name,label}',
  });
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      const body = Buffer.concat(chunks);
      const u = new URL(req.url, 'http://x');
      let json = null;
      try {
        json = JSON.parse(body.toString('utf8'));
      } catch {
        // JSON で無い body（asset の中身など）
      }
      const record = { method: req.method, host: req.headers['x-fixture-host'] || null, path: u.pathname, query: Object.fromEntries(u.searchParams), url: req.url, headers: req.headers, body, json };
      requests.push(record);
      const send = (status, obj, headers = {}) => {
        record.status = status; // 返した状態 code（試験が、応答を実際に返した事を確かめるのに使う）
        if (obj === undefined) {
          res.writeHead(status, headers);
          return res.end();
        }
        res.writeHead(status, { 'Content-Type': 'application/json; charset=utf-8', ...headers });
        return res.end(JSON.stringify(obj));
      };
      const custom = handler && handler(record, state);
      if (custom === 'destroy') return req.socket.destroy();
      if (custom) return send(custom.status, custom.body, custom.headers);
      const auth = req.headers.authorization || '';
      if (!token || !(auth === 'Bearer ' + token || auth === 'token ' + token)) return send(401, { message: 'Bad credentials' });
      const j = json && typeof json === 'object' ? json : {};
      let m;
      if (record.host === API_HOST) {
        if (req.method === 'POST' && ((m = RE.orgRepos.exec(u.pathname)) || u.pathname === '/user/repos')) {
          const owner = m ? m[1] : login;
          const isPrivate = j.private !== undefined ? Boolean(j.private) : j.visibility !== undefined ? j.visibility !== 'public' : false;
          state.repos.push({ owner, name: j.name, private: isPrivate });
          return send(201, { id: state.nextId++, name: j.name, full_name: owner + '/' + j.name, private: isPrivate, html_url: 'https://github.com/' + owner + '/' + j.name });
        }
        if (req.method === 'POST' && (m = RE.releases.exec(u.pathname))) {
          const rel = {
            id: state.nextId++, owner: m[1], repo: m[2], tag_name: j.tag_name, name: j.name === undefined ? null : j.name, body: j.body === undefined ? null : j.body,
            target_commitish: j.target_commitish === undefined ? 'main' : j.target_commitish, draft: Boolean(j.draft), prerelease: Boolean(j.prerelease), assets: [],
          };
          state.releases.set(rel.id, rel);
          state.created.push(rel.id);
          return send(201, view(rel));
        }
        if ((m = RE.release.exec(u.pathname))) {
          const rel = state.releases.get(Number(m[3]));
          if (req.method === 'PATCH') {
            if (!rel) return send(404, { message: 'Not Found' });
            for (const k of ['tag_name', 'name', 'body', 'target_commitish', 'draft', 'prerelease']) if (j[k] !== undefined) rel[k] = j[k];
            return send(200, view(rel));
          }
          if (req.method === 'DELETE') {
            if (!rel) return send(404, { message: 'Not Found' });
            state.releases.delete(rel.id);
            return send(204);
          }
          if (req.method === 'GET') return rel ? send(200, view(rel)) : send(404, { message: 'Not Found' });
        }
        if (req.method === 'DELETE') {
          state.otherDeletes.push(u.pathname);
          return send(204);
        }
      }
      if (record.host === UPLOAD_HOST && req.method === 'POST' && (m = RE.assets.exec(u.pathname))) {
        const rel = state.releases.get(Number(m[3]));
        if (!rel) return send(404, { message: 'Not Found' });
        const name = u.searchParams.get('name');
        rel.assets.push({ name, size: body.length });
        return send(201, { id: state.nextId++, name, size: body.length, browser_download_url: 'https://github.com/' + rel.owner + '/' + rel.repo + '/releases/download/' + rel.tag_name + '/' + name });
      }
      return send(404, { message: 'Not Found' });
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();
  return { requests, state, port, url: 'http://127.0.0.1:' + port, close: () => new Promise((r) => { server.closeAllConnections && server.closeAllConnections(); server.close(r); }) };
}

/** 別の host の役の server（redirect の先）。受けた request を溜め、200 を返す。 */
async function startOtherHost() {
  const requests = [];
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      requests.push({ method: req.method, url: req.url, headers: req.headers, body: Buffer.concat(chunks) });
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end('{}');
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();
  return { requests, url: 'http://127.0.0.1:' + port, close: () => new Promise((r) => { server.closeAllConnections && server.closeAllConnections(); server.close(r); }) };
}

/** 誰も待っていない宛先（接続が拒否される）。 */
async function closedOrigin() {
  const s = http.createServer();
  await new Promise((r) => s.listen(0, '127.0.0.1', r));
  const { port } = s.address();
  await new Promise((r) => s.close(r));
  return 'http://127.0.0.1:' + port;
}

// 偽の gh・git。起動されたら、自分の隣の stub-record に記録を書く（起動されない事を確かめるのに使う）。
const STUB = [
  '#!/usr/bin/env node',
  "'use strict';",
  "const fs = require('node:fs');",
  "const path = require('node:path');",
  "const dir = path.join(path.dirname(process.argv[1]), '..', 'stub-record');",
  'fs.mkdirSync(dir, { recursive: true });',
  "fs.writeFileSync(path.join(dir, path.basename(process.argv[1]) + '-' + process.pid + '.json'), JSON.stringify({ args: process.argv.slice(2) }));",
  'process.exit(1);',
  '',
].join(NL);

/** 偽の gh・git を置いた dir を作り、その dir を先頭にした PATH と、記録の dir を返す。 */
function makeStubBin(work) {
  const dir = path.join(work, 'stubbin');
  fs.mkdirSync(dir, { recursive: true });
  for (const name of ['gh', 'git']) {
    fs.writeFileSync(path.join(dir, name), STUB);
    fs.chmodSync(path.join(dir, name), 0o755);
  }
  return { PATH: [dir, path.dirname(process.execPath), '/usr/bin', '/bin'].join(':'), record: path.join(work, 'stub-record') };
}

/**
 * 作業 dir・空の bin・偽の HOME・TMPDIR を作る。PATH には gh も git も無い。親の環境は写さない。
 * run(args, { input, hosts, env, cli }) は葉を起動し、{ status, stdout, stderr, json, attempts } を返す。
 * attempts は fixture が記録した fetch・dns・spawn の試み。
 */
function setup(t) {
  const work = makeTmp('github-use-');
  const side = makeTmp('github-use-fixture-'); // fixture の設定と log。葉の作業 dir の外に置く
  t.after(() => {
    rmTmp(work);
    rmTmp(side);
  });
  const home = path.join(work, 'home');
  const bin = path.join(work, 'bin');
  const tmp = path.join(work, 'tmp');
  for (const d of [home, bin, tmp]) fs.mkdirSync(d, { recursive: true });
  const env = { HOME: home, PATH: bin, TMPDIR: tmp, ...ENV_TOKENS };
  let n = 0;
  const run = (args, { input, hosts = {}, env: more = {}, cli = CLI } = {}) =>
    new Promise((resolve) => {
      n += 1;
      const log = path.join(side, 'attempts-' + n + '.jsonl');
      const cfgPath = path.join(side, 'fixture-' + n + '.json');
      fs.writeFileSync(cfgPath, JSON.stringify({ cli, log, hosts }));
      const child = spawn(process.execPath, [FIXTURE, cfgPath, ...args], { env: { ...env, ...more }, cwd: work, stdio: [input === undefined ? 'ignore' : 'pipe', 'pipe', 'pipe'] });
      if (input !== undefined) {
        child.stdin.on('error', () => {}); // 葉が stdin を読まずに終わった時の EPIPE
        child.stdin.end(input);
      }
      const timer = setTimeout(() => child.kill('SIGKILL'), 60_000);
      let stdout = '';
      let stderr = '';
      child.stdout.on('data', (c) => (stdout += c));
      child.stderr.on('data', (c) => (stderr += c));
      child.on('close', (status) => {
        clearTimeout(timer);
        let json = null;
        try {
          json = JSON.parse(stdout);
        } catch {
          // JSON でない出力
        }
        const attempts = fs.existsSync(log) ? fs.readFileSync(log, 'utf8').split(NL).filter(Boolean).map((l) => JSON.parse(l)) : [];
        resolve({ status, stdout, stderr, json, attempts });
      });
    });
  return { work, home, bin, tmp, env, run };
}

/** dir の下の file のうち、needles のどれかを含む物の path。 */
function scanFiles(dir, needles) {
  const hits = [];
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p);
      else if (e.isFile()) {
        const text = fs.readFileSync(p, 'latin1');
        if (needles.some((s) => text.includes(s))) hits.push(p);
      }
    }
  };
  walk(dir);
  return hits;
}

module.exports = {
  CLI, FIXTURE, API_HOST, UPLOAD_HOST, TOKENS, ENV_TOKENS, ACCOUNT_TYPE,
  credentials, stdinOf, kindOf, startFakeGithub, startOtherHost, closedOrigin, makeStubBin, setup, scanFiles,
};
