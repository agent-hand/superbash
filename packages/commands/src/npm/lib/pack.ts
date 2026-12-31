// dir の packing（#111。仕様 14.4.1・14.12 の S5・14.10.2 の C-6・C-7）。
// file の選択は npm-packlist 8.0.2 に {path, package, isProjectRoot: true} を渡すだけ。
// tarball は tar 6.2.1 で memory の中に作る。lifecycle script・子 process・一時 file・外部 CLI は使わない。
// 例外は投げず、結果の object で返す。

import { readFile } from 'node:fs/promises';
import packlist from 'npm-packlist';
import tar from 'tar';

/** packing の固定の文。関数はこの値だけを error に入れる。path・file の中身・env の値は入れない。 */
export const PACK_ERRORS = Object.freeze({
  badDir: 'pack の入力が型に合わない（dir）。tarball は作っていない',
  badPackage: 'pack の入力が型に合わない（package）。tarball は作っていない',
  packlist: 'pack の file の選択に失敗した。tarball は作っていない',
  empty: 'pack の対象の file が 0 件。tarball は作っていない',
  tar: 'pack の tarball の作成に失敗した',
  read: 'tarball を読めない',
});

// pacote の tar 作成（R-15）と同じ時刻。bytes の一致は求めない（C-6）。
const PACK_MTIME = new Date('1985-10-26T08:15:00.000Z');

function fail(error) {
  return { ok: false, error };
}

/**
 * dir を npm publish 用の gzip tarball にする。先頭の dir は package/。
 * @param {string} dirAbs 絶対 path。
 * @param {object} pkg 読んだ package.json。
 * @returns {Promise<{ ok: true, tarball: Buffer, files: string[] } | { ok: false, error: string }>}
 */
export async function packDir(dirAbs, pkg) {
  if (typeof dirAbs !== 'string' || dirAbs === '' || dirAbs.includes('\0')) return fail(PACK_ERRORS.badDir);
  if (!pkg || typeof pkg !== 'object' || Array.isArray(pkg)) return fail(PACK_ERRORS.badPackage);
  let files;
  try {
    files = await packlist({ path: dirAbs, package: pkg, isProjectRoot: true });
  } catch {
    return fail(PACK_ERRORS.packlist);
  }
  if (!Array.isArray(files)) return fail(PACK_ERRORS.packlist);
  const list = files.filter((f) => typeof f === 'string' && f !== '');
  if (list.length === 0) return fail(PACK_ERRORS.empty);
  try {
    const stream = tar.create(
      {
        cwd: dirAbs,
        prefix: 'package/',
        portable: true,
        gzip: { level: 9 },
        mtime: PACK_MTIME,
      },
      list,
    );
    const chunks = [];
    for await (const chunk of stream) chunks.push(Buffer.from(chunk));
    return { ok: true, tarball: Buffer.concat(chunks), files: list };
  } catch {
    return fail(PACK_ERRORS.tar);
  }
}

/**
 * 完成済みの .tgz を、そのままの bytes で読む。展開しない。
 * @param {string} abs 絶対 path。
 * @returns {Promise<{ ok: true, tarball: Buffer } | { ok: false, error: string }>}
 */
export async function readTarballFile(abs) {
  if (typeof abs !== 'string' || abs === '') return fail(PACK_ERRORS.read);
  try {
    const tarball = await readFile(abs);
    if (!Buffer.isBuffer(tarball) || tarball.length === 0) return fail(PACK_ERRORS.read);
    return { ok: true, tarball };
  } catch {
    return fail(PACK_ERRORS.read);
  }
}
