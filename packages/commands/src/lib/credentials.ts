// 資格情報の登録と参照の共通契約（#43。親の区分の最小実装）。
// - scope は Core だけが発行する不透明な値。command は中身を解釈・合成しない。
// - scope の論理識別は、利用側が HTTP 接続設定の追加 header（X-Superbash-Project）で指定する project 名。
//   同じ project 名は明示の共有、異なる project 名は分離。project 名の詐称は防がない（信頼できる環境が前提）。
//   header が無い時は scope_unbound、値が型に合わない・複数ある時は scope_invalid で拒否する。他の scope へ fallback しない。
//   ProjectScopeResolver がこの規則を持つ。header を接続から読んで渡す配線（Rust 側）はまだ無い。
//   既定の resolver（UnboundScopeResolver）は必ず scope_unbound で拒否する。
//   FixtureScopeResolver は test 用の固定の対応だけを返す（実接続には使わない）。
// - 保存先は scope × command ごとに別の directory（0700）。scope や command をまたぐ読み書きの API は持たない。
// - 未登録の時は not_registered で拒否する。host の既存認証（npm login・git credential helper・gh・環境変数）は読まない。
// - 型 file の入力は受けない（安全な運び方が未確定のため）。
// - status・error の文字列は redactor を通す。resolve の結果（env）だけは伏せずに、呼んだ command へ返す。

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { makeRedactor } from './secrets.ts';

export type CredentialScope = string & { readonly __brand: 'CredentialScope' };

export interface ConnectionContext {
  readonly id: string;
  /** 接続の request にあった X-Superbash-Project の値を全部（無ければ省くか空の配列）。Core 側が入れる。 */
  readonly projectHeader?: readonly string[];
}

export interface ScopeResolver {
  resolve(conn: ConnectionContext): Promise<CredentialScope>;
}

export type CredentialErrorCode = 'scope_unbound' | 'scope_invalid' | 'target_not_allowed' | 'invalid_input' | 'expired' | 'not_registered' | 'handler_failed';

export class CredentialError extends Error {
  code: CredentialErrorCode;
  constructor(code: CredentialErrorCode, message: string) {
    super(message);
    this.name = 'CredentialError';
    this.code = code;
  }
}

export type FieldType = 'text' | 'password' | 'file';

export interface CredentialField {
  name: string;
  type: FieldType;
  required?: boolean; // 既定は true
  maxLength?: number; // 既定は DEFAULT_MAX_LENGTH
}

/** 宣言だけ。HTML・画面部品は持たない。 */
export interface CredentialManifest {
  command: string;
  version: 1;
  form?: { fields: CredentialField[] };
}

export interface CredentialStatus {
  state: 'unset' | 'ready' | 'invalid' | 'expired';
  source: 'registered' | 'none';
  fields?: Record<string, 'set' | 'unset'>; // 値は返さない
  detail?: string; // 秘密を含めない
}

export interface CredentialUse {
  env?: Record<string, string>; // 当該 command の子 process にだけ渡す
  cleanup?(): Promise<void>;
}

export interface CredentialContext {
  scope: CredentialScope;
  scopeDir: string; // Core が scope × command ごとに作る directory（0700）
  addSecret(value: string): void; // 伏字化の対象に登録する
  now(): number; // 期限の判定に使う時刻（ms）
}

export interface CredentialProvider<I = Record<string, string>> {
  manifest: CredentialManifest;
  status(ctx: CredentialContext): Promise<CredentialStatus>;
  register(ctx: CredentialContext, input: I): Promise<CredentialStatus>;
  resolve(ctx: CredentialContext): Promise<CredentialUse>;
}

export const DEFAULT_MAX_LENGTH = 4096;
const COMMAND_RE = /^[a-z][a-z0-9-]{0,63}$/;

/** 実接続用の既定。binding が決まるまで、全ての接続を拒否する。 */
export class UnboundScopeResolver implements ScopeResolver {
  async resolve(): Promise<CredentialScope> {
    throw new CredentialError('scope_unbound', '接続の scope が未確定のため、資格情報を扱えない');
  }
}

/** project 名を運ぶ header の名前（HTTP の header 名は大文字小文字を区別しない）。 */
export const PROJECT_HEADER = 'x-superbash-project';
/** project 名の型。1〜64 文字。先頭は英数字、以降は英数字と . _ - だけ。大文字小文字を区別する。 */
export const PROJECT_NAME_RE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;

/**
 * 利用側が header で指定した project 名から scope を決める。
 * 無い時は scope_unbound、複数ある・型に合わない時は scope_invalid。他の scope へ fallback しない。
 * project 名の詐称は防がない（信頼できる環境が前提）。error の文面に header の値は入れない。
 */
export class ProjectScopeResolver implements ScopeResolver {
  async resolve(conn: ConnectionContext): Promise<CredentialScope> {
    const vals: unknown = conn?.projectHeader;
    if (vals === undefined || vals === null || (Array.isArray(vals) && vals.length === 0)) {
      throw new CredentialError('scope_unbound', `接続に ${PROJECT_HEADER} が無いため、資格情報を扱えない`);
    }
    if (!Array.isArray(vals) || vals.length !== 1 || typeof vals[0] !== 'string' || !PROJECT_NAME_RE.test(vals[0])) {
      throw new CredentialError('scope_invalid', `${PROJECT_HEADER} の値が使えない（1 つだけ、1〜64 文字、英数字と . _ -、先頭は英数字）`);
    }
    return `project:${vals[0]}` as CredentialScope;
  }
}

/** Superbash の server が tool の process へ渡す env（Rust 側の `PROJECT_ENV`・`PROJECT_STATE_ENV` と同じ名前）。 */
export const PROJECT_ENV = 'SUPERBASH_PROJECT';
export const PROJECT_STATE_ENV = 'SUPERBASH_PROJECT_STATE';

/**
 * tool の process の env から接続を組む（server が request ごとに header を確かめた結果を受け取る）。
 * - 状態が valid の時だけ値を使う。値は ProjectScopeResolver がもう一度型を確かめる。
 * - 状態が missing、または状態の env 自体が無い時（Superbash の外で起動した時）は header 無しとして扱う（scope_unbound）。
 * - 状態が invalid・不明、valid なのに値が無い時は、型に合わない値として扱う（scope_invalid）。
 * 状態が valid で無い時は SUPERBASH_PROJECT の値を読まない（継いだ値を scope と誤認しない）。
 */
export function connectionFromEnv(env: Record<string, string | undefined> = process.env, id = 'env'): ConnectionContext {
  const state = env[PROJECT_STATE_ENV];
  if (state === undefined || state === 'missing') return { id };
  if (state === 'valid') return { id, projectHeader: [env[PROJECT_ENV] ?? ''] };
  return { id, projectHeader: [''] };
}

/** test 用。接続の id と scope の固定の対応だけを返す。対応に無い接続は拒否する。 */
export class FixtureScopeResolver implements ScopeResolver {
  #map: Map<string, string>;
  constructor(map: Record<string, string>) {
    this.#map = new Map(Object.entries(map));
  }
  async resolve(conn: ConnectionContext): Promise<CredentialScope> {
    const scope = this.#map.get(conn?.id);
    if (typeof scope !== 'string' || scope.length === 0) throw new CredentialError('scope_unbound', '接続の scope が未確定のため、資格情報を扱えない');
    return scope as CredentialScope;
  }
}

function ensureDir(dir: string): void {
  fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
  fs.chmodSync(dir, 0o700);
}

/** 一時 file に書いてから rename する（途中の内容を見せない）。既定の mode は 0600。 */
export function writeAtomic(file: string, body: string, mode = 0o600): void {
  ensureDir(path.dirname(file));
  const tmp = `${file}.${crypto.randomBytes(6).toString('hex')}.tmp`;
  try {
    fs.writeFileSync(tmp, body, { mode, flag: 'wx' });
    fs.renameSync(tmp, file);
  } catch (e) {
    fs.rmSync(tmp, { force: true });
    throw e;
  }
}

/** manifest の宣言で入力を検証し、宣言した項目だけの object を返す。message に値は入れない。 */
export function validateInput(manifest: CredentialManifest, input: unknown): Record<string, string> {
  const bad = (m: string) => new CredentialError('invalid_input', `${manifest.command}: ${m}`);
  const fields = manifest.form?.fields;
  if (!Array.isArray(fields)) throw bad('form での入力を受けない');
  if (input === null || typeof input !== 'object' || Array.isArray(input)) throw bad('入力は object で渡す');
  const names = new Set(fields.map((f) => f.name));
  for (const k of Object.keys(input)) if (!names.has(k)) throw bad('宣言に無い項目がある');
  const out: Record<string, string> = {};
  for (const f of fields) {
    const v = Object.hasOwn(input, f.name) ? (input as Record<string, unknown>)[f.name] : undefined;
    if (v === undefined) {
      if (f.required !== false) throw bad(`${f.name} は必須`);
      continue;
    }
    if (f.type === 'file') throw bad(`${f.name}: 型 file の入力は受けない`);
    if (f.type !== 'text' && f.type !== 'password') throw bad(`${f.name}: 型が不明`);
    if (typeof v !== 'string' || v.length === 0) throw bad(`${f.name} は空でない文字列で渡す`);
    if (v.length > (f.maxLength ?? DEFAULT_MAX_LENGTH)) throw bad(`${f.name} が長すぎる`);
    if (/[\0\r\n]/.test(v)) throw bad(`${f.name} に改行・NUL は入れられない`);
    out[f.name] = v;
  }
  return out;
}

export interface CredentialCoreOptions {
  root: string; // 保存の根。この下に scope × command の directory を作る
  providers: Record<string, CredentialProvider<any>>;
  resolver?: ScopeResolver; // 省くと UnboundScopeResolver（全て拒否）
  now?: () => number;
}

/** scope の解決、対象 command の許可確認、入力の検証、provider の固定 method への dispatch を行う。 */
export class CredentialCore {
  #root: string;
  #providers: Map<string, CredentialProvider<any>>;
  #resolver: ScopeResolver;
  #now: () => number;
  #redactor = makeRedactor();

  constructor(opts: CredentialCoreOptions) {
    this.#root = path.resolve(opts.root);
    this.#providers = new Map();
    for (const [name, p] of Object.entries(opts.providers)) {
      if (!COMMAND_RE.test(name) || p?.manifest?.command !== name) throw new TypeError('provider の名前が manifest の command と合わない、または使えない名前');
      this.#providers.set(name, p);
    }
    this.#resolver = opts.resolver ?? new UnboundScopeResolver();
    this.#now = opts.now ?? Date.now;
  }

  /** 出力に通す伏字化（Core が知っている秘密を伏せる）。 */
  redact(text: unknown): string {
    return this.#redactor.redact(text);
  }

  async #open(conn: ConnectionContext, command: string): Promise<{ provider: CredentialProvider<any>; ctx: CredentialContext }> {
    const provider = typeof command === 'string' ? this.#providers.get(command) : undefined;
    if (!provider) throw new CredentialError('target_not_allowed', '許可されていない command');
    const scope = await this.#resolver.resolve(conn);
    const key = crypto.createHash('sha256').update(scope).digest('hex').slice(0, 32);
    ensureDir(this.#root);
    ensureDir(path.join(this.#root, key));
    const scopeDir = path.join(this.#root, key, command);
    ensureDir(scopeDir);
    const ctx: CredentialContext = { scope, scopeDir, addSecret: (v) => this.#redactor.add(v), now: this.#now };
    return { provider, ctx };
  }

  /** 自前の error は message を伏せて投げ直し、それ以外は handler_failed にする（元の error は付けない）。 */
  async #guard<T>(work: () => Promise<T>): Promise<T> {
    try {
      return await work();
    } catch (e: any) {
      if (e instanceof CredentialError) throw new CredentialError(e.code, this.#redactor.redact(e.message));
      throw new CredentialError('handler_failed', this.#redactor.redact(String(e?.message ?? e)));
    }
  }

  async status(conn: ConnectionContext, command: string): Promise<CredentialStatus> {
    return this.#guard(async () => {
      const { provider, ctx } = await this.#open(conn, command);
      return this.#redactor.redactDeep(await provider.status(ctx)) as CredentialStatus;
    });
  }

  async register(conn: ConnectionContext, command: string, input: unknown): Promise<CredentialStatus> {
    return this.#guard(async () => {
      const { provider, ctx } = await this.#open(conn, command);
      const clean = validateInput(provider.manifest, input);
      for (const f of provider.manifest.form?.fields ?? []) if (f.type === 'password' && clean[f.name] !== undefined) ctx.addSecret(clean[f.name]);
      return this.#redactor.redactDeep(await provider.register(ctx, clean)) as CredentialStatus;
    });
  }

  /** 実行時の参照。caller（呼んでいる command）と対象が同じ時だけ返す。未登録・期限切れは拒否する。 */
  async resolve(conn: ConnectionContext, command: string, caller: string): Promise<CredentialUse> {
    return this.#guard(async () => {
      if (caller !== command) throw new CredentialError('target_not_allowed', '他の command の資格情報は参照できない');
      const { provider, ctx } = await this.#open(conn, command);
      const st = await provider.status(ctx);
      if (st.state === 'unset') throw new CredentialError('not_registered', `${command}: 資格情報が登録されていない`);
      if (st.state === 'expired') throw new CredentialError('expired', `${command}: 資格情報の期限が切れている`);
      if (st.state !== 'ready') throw new CredentialError('handler_failed', `${command}: 登録が使える状態でない`);
      const use = await provider.resolve(ctx);
      for (const v of Object.values(use.env ?? {})) ctx.addSecret(v);
      return use;
    });
  }
}
