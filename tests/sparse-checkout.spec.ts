import './no-git-config';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import glob from 'fast-glob';
import { afterAll, describe, expect, it } from 'vitest';
import {
  type CheckoutOptions,
  cloneRepository,
  type Index,
  initRepository,
  openRepository,
  type Repository,
} from '../index';
import { useFixture } from './fixtures';
import { cleanGitEnv } from './http-server';
import { makeTmpDir } from './tmp';

const SKIP_WORKTREE = 1 << 14;
const signature = { name: 'Sparse Tester', email: 'sparse@example.com' };
const FILES: Record<string, string> = {
  'README.md': 'readme\n',
  'docs/d.md': 'docs\n',
  'pkgs/root.txt': 'root\n',
  'pkgs/a/a.txt': 'a\n',
  'pkgs/a/deep/x.txt': 'x\n',
  'pkgs/b/b.txt': 'b\n',
};
const ALL_FILES = Object.keys(FILES).sort();
const PKGS_A_FILES = ['README.md', 'pkgs/a/a.txt', 'pkgs/a/deep/x.txt', 'pkgs/root.txt'];
const NOT_SUPPORTED = /is not supported in a sparse checkout; call sparseCheckoutDisable\(\) first/;

const GIT_CONFIG_DIR = mkdtempSync(path.join(os.tmpdir(), 'es-git-sparse-'));
const EMPTY_GIT_CONFIG = path.join(GIT_CONFIG_DIR, 'gitconfig');
writeFileSync(EMPTY_GIT_CONFIG, '');
afterAll(() => rmSync(GIT_CONFIG_DIR, { recursive: true, force: true }));
// libgit2 reads the machine's system config (core.autocrlf=true on GitHub's Windows runners) but the
// git oracle does not, so every fixture sets core.autocrlf in its own config.
const GIT_ENV = {
  ...cleanGitEnv(GIT_CONFIG_DIR),
  GIT_CONFIG_GLOBAL: EMPTY_GIT_CONFIG,
  GIT_AUTHOR_NAME: signature.name,
  GIT_AUTHOR_EMAIL: signature.email,
  GIT_COMMITTER_NAME: signature.name,
  GIT_COMMITTER_EMAIL: signature.email,
};

function git(cwd: string, ...args: string[]): string {
  return execFileSync('git', args, { cwd, env: GIT_ENV, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

// Cone mode is the default of `git sparse-checkout set` since git 2.37.
function hasConeModeGit(): boolean {
  try {
    const match = /(\d+)\.(\d+)/.exec(execFileSync('git', ['--version'], { encoding: 'utf8' }));
    if (match == null) {
      return false;
    }
    const [major, minor] = [Number(match[1]), Number(match[2])];
    return major > 2 || (major === 2 && minor >= 37);
  } catch {
    return false;
  }
}

async function writeFiles(dir: string, files: Record<string, string>) {
  for (const [file, content] of Object.entries(files)) {
    await fs.mkdir(path.join(dir, path.dirname(file)), { recursive: true });
    await fs.writeFile(path.join(dir, file), content);
  }
}

function commitAll(repo: Repository, message: string): string {
  const index = repo.index();
  index.addAll(['*']);
  index.write();
  const head = repo.isEmpty() ? [] : [repo.head().target()!];
  return repo.commit(repo.getTree(index.writeTree()), message, {
    updateRef: 'HEAD',
    author: signature,
    committer: signature,
    parents: head,
  });
}

async function createRepository(): Promise<{ dir: string; repo: Repository }> {
  const dir = await makeTmpDir('sparse-checkout');
  const repo = await initRepository(dir);
  repo.config().setBool('core.autocrlf', false);
  await writeFiles(dir, FILES);
  commitAll(repo, 'initial');
  return { dir, repo };
}

async function listWorkdir(dir: string): Promise<string[]> {
  const files = await glob('**/*', { cwd: dir, dot: true, onlyFiles: true, ignore: ['.git/**'] });
  return files.filter(file => file !== '.git').sort();
}

function skipWorktreePaths(index: Index): string[] {
  return [...index.entries()]
    .filter(entry => (entry.flagsExtended & SKIP_WORKTREE) !== 0)
    .map(entry => entry.path)
    .sort();
}

function indexPaths(index: Index): string[] {
  return [...index.entries()].map(entry => entry.path).sort();
}

/** Rewrites the body of the index file. The checksum is what git writes with `index.skipHash`, or a correct one. */
async function rewriteIndex(repo: Repository, checksum: 'zero' | 'sha1', change: (body: Buffer) => void = () => {}) {
  const file = path.join(repo.path(), 'index');
  const body = (await fs.readFile(file)).subarray(0, -20);
  change(body);
  const end = checksum === 'zero' ? Buffer.alloc(20) : createHash('sha1').update(body).digest();
  await fs.writeFile(file, Buffer.concat([body, end]));
}

/** A sparse checkout of `pkgs/a`, and a commit on top of its HEAD that adds `file`. */
async function createSparseWithCommit(file: string, ignoreCase: boolean) {
  const { dir, repo: writer } = await createRepository();
  const head = writer.getCommit(writer.head().target()!);
  await writeFiles(dir, { [file]: 'new\n' });
  const next = commitAll(writer, 'next');
  writer.checkoutTree(head.asObject(), { force: true });
  writer.setHeadDetached(head);
  writer.config().setBool('core.ignoreCase', ignoreCase);
  const repo = await openRepository(dir);
  repo.sparseCheckoutSet(['pkgs/a']);
  return { dir, repo, next: repo.getCommit(next) };
}

function lsFiles(dir: string): string {
  return git(dir, 'ls-files', '-t');
}

function readPatternFile(gitDir: string): Promise<string> {
  return fs.readFile(path.join(gitDir, 'info', 'sparse-checkout'), 'utf8');
}

describe('sparse checkout', () => {
  it('set, add, list and disable update the working directory and skip-worktree bits', async () => {
    const { dir, repo } = await createRepository();
    const readmeMtime = repo.index().getByPath('README.md')!.mtime;

    expect(repo.isSparseCheckout()).toBe(false);
    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: [] });
    expect(repo.isSparseCheckout()).toBe(true);
    expect(repo.sparseCheckoutList()).toEqual(['pkgs/a']);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(await fs.readdir(path.join(dir, 'pkgs'))).not.toContain('b');
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);

    expect(repo.sparseCheckoutAdd(['docs'])).toEqual({ keptPaths: [] });
    expect(repo.sparseCheckoutList()).toEqual(['docs', 'pkgs/a']);
    expect(await listWorkdir(dir)).toEqual([...PKGS_A_FILES, 'docs/d.md'].sort());
    expect(await fs.readFile(path.join(dir, 'docs/d.md'), 'utf8')).toBe(FILES['docs/d.md']);
    expect(skipWorktreePaths(repo.index())).toEqual(['pkgs/b/b.txt']);
    // The index is updated entry by entry, so cached stat data of untouched files survives.
    expect(repo.index().getByPath('README.md')!.mtime).toEqual(readmeMtime);

    repo.sparseCheckoutDisable();
    expect(repo.isSparseCheckout()).toBe(false);
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual([]);
    expect(repo.statuses().isEmpty()).toBe(true);
    expect(() => repo.sparseCheckoutList()).toThrow(/sparse checkout is not enabled/);
    expect(() => repo.sparseCheckoutReapply()).toThrow(/sparse checkout is not enabled/);
  });

  it('normalizes directories and rejects invalid ones', async () => {
    const { dir, repo } = await createRepository();
    const invalid = [
      '',
      '/',
      '/pkgs/a',
      '../pkgs',
      'pkgs/../docs',
      'pkgs//a',
      './pkgs',
      '.',
      'pkgs\\a',
      'pkgs/\na',
      'C:/pkgs/a',
      'c:',
    ];
    for (const directory of invalid) {
      expect(() => repo.sparseCheckoutSet([directory]), JSON.stringify(directory)).toThrow(
        /invalid sparse checkout directory/
      );
    }
    expect(repo.isSparseCheckout()).toBe(false);
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);

    repo.sparseCheckoutSet(['pkgs/a/', 'pkgs/a', 'pkgs/a/deep', 'docs', 'pkgs']);
    expect(repo.sparseCheckoutList()).toEqual(['docs', 'pkgs']);
    expect(await readPatternFile(repo.path())).toBe('/*\n!/*/\n/docs/\n/pkgs/\n');
  });

  it('keeps and reports modified files that leave the cone until they are clean', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs']);
    await fs.writeFile(path.join(dir, 'pkgs/b/b.txt'), 'local change\n');

    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: ['pkgs/b/b.txt'] });
    expect(await fs.readFile(path.join(dir, 'pkgs/b/b.txt'), 'utf8')).toBe('local change\n');
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md']);
    expect(repo.getStatusFile('pkgs/b/b.txt').wtModified).toBe(true);

    await fs.writeFile(path.join(dir, 'pkgs/b/b.txt'), FILES['pkgs/b/b.txt']!);
    expect(repo.sparseCheckoutReapply()).toEqual({ keptPaths: [] });
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([
    ['edited', 'local change\n', ['docs/d.md']],
    ['unedited', FILES['docs/d.md']!, []],
  ])('notices an excluded file that is back in the working directory: %s', async (_, content, kept) => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { 'docs/d.md': content });

    expect([...repo.statuses()].map(entry => entry.path())).toEqual(kept);
    expect(repo.getStatusFile('docs/d.md').wtModified).toBe(kept.length > 0);
    expect(repo.sparseCheckoutReapply()).toEqual({ keptPaths: kept });
    expect(await listWorkdir(dir)).toEqual([...kept, ...PKGS_A_FILES].sort());
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt'].filter(x => !kept.includes(x)));
  });

  it('keeps an excluded file that is back when its blob is missing, as in a partial clone', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    const { id } = repo.index().getByPath('docs/d.md')!;
    await fs.rm(path.join(repo.path(), 'objects', id.slice(0, 2), id.slice(2)), { force: true });
    await writeFiles(dir, { 'docs/d.md': 'local change\n' });

    expect(() => repo.statuses()).not.toThrow();
    expect(repo.sparseCheckoutSet(['pkgs'])).toEqual({ keptPaths: ['docs/d.md'] });
    expect(await listWorkdir(dir)).toContain('docs/d.md');
  });

  it('follows core.ignoreCase', async () => {
    const { dir, repo } = await createRepository();
    repo.config().setBool('core.ignoreCase', true);

    repo.sparseCheckoutSet(['PKGS/A']);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);

    repo.sparseCheckoutAdd(['pkgs/a']);
    // git turns cone mode off if a directory is in the file twice.
    expect(await readPatternFile(repo.path())).toBe('/*\n!/*/\n/PKGS/\n!/PKGS/*/\n/PKGS/A/\n');
  });

  it.each([
    ['the config', 'config.lock'],
    ['the patterns', 'info/sparse-checkout.lock'],
  ])('removes no file if it cannot write %s, and works when called again', async (_, lock) => {
    const { dir, repo } = await createRepository();
    const lockPath = path.join(repo.path(), lock);
    await fs.mkdir(path.dirname(lockPath), { recursive: true });
    await fs.writeFile(lockPath, '');

    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow();
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual([]);

    await fs.rm(lockPath);
    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: [] });
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
  });

  it('stays enabled and keeps unsaved index changes if it cannot write the index', async () => {
    const { dir, repo } = await createRepository();
    const lockPath = path.join(repo.path(), 'index.lock');
    await fs.writeFile(path.join(dir, 'README.md'), 'staged\n');
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;
    await fs.writeFile(lockPath, '');

    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow();
    expect(repo.isSparseCheckout()).toBe(true);
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);

    await fs.rm(lockPath);
    expect(repo.sparseCheckoutReapply()).toEqual({ keptPaths: [] });
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
  });

  it('`checkoutIndex()` does not write a staged new file outside the sparse checkout', async () => {
    const { dir, repo } = await createRepository();
    await writeFiles(dir, { 'docs/new.md': 'new\n' });
    repo.index().addPath('docs/new.md');
    repo.index().write();
    repo.sparseCheckoutSet(['pkgs/a']);

    expect(() => repo.checkoutIndex()).toThrow(NOT_SUPPORTED);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(() => repo.checkoutIndex(null, { path: 'pkgs/a' })).not.toThrow();
  });

  it.each([
    ['a staged new file', '', 'docs/new.md'],
    ['a staged new file that is ignored', 'docs/new.md\n', 'docs/new.md'],
  ])('never overwrites a file when the cone grows: %s', async (_, ignore, file) => {
    const { dir, repo } = await createRepository();
    await writeFiles(dir, { '.gitignore': ignore, 'docs/new.md': 'staged\n' });
    repo.index().addPath('docs/new.md');
    repo.index().write();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { [file]: 'local change\n' });

    expect(repo.sparseCheckoutAdd(['docs'])).toEqual({ keptPaths: [] });
    repo.sparseCheckoutDisable();

    expect(await fs.readFile(path.join(dir, file), 'utf8')).toBe('local change\n');
    expect(skipWorktreePaths(repo.index())).toEqual([]);
  });

  it('checks out a directory only after a file in its place is moved away', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { docs: 'local change\n' });

    expect(() => repo.sparseCheckoutDisable()).toThrow(/"docs" is in the way/);
    expect(repo.sparseCheckoutAdd(['docs'])).toEqual({ keptPaths: ['docs'] });
    expect(await fs.readFile(path.join(dir, 'docs'), 'utf8')).toBe('local change\n');

    await fs.rm(path.join(dir, 'docs'));
    expect(repo.sparseCheckoutReapply()).toEqual({ keptPaths: [] });
    expect(await listWorkdir(dir)).toEqual([...PKGS_A_FILES, 'docs/d.md'].sort());
  });

  it('keeps a directory in place of a tracked file that leaves the cone', async () => {
    const { dir, repo } = await createRepository();
    await fs.rm(path.join(dir, 'docs/d.md'));
    await writeFiles(dir, { 'docs/d.md/x': 'local change\n' });

    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: ['docs/d.md'] });
    expect(await fs.readFile(path.join(dir, 'docs/d.md/x'), 'utf8')).toBe('local change\n');
  });

  it.each([
    ['a file in place of the excluded directory', 'docs'],
    ['a directory in place of the excluded file', 'docs/d.md/x'],
  ])('`addAll()` keeps the excluded entries: %s', async (_, file) => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { [file]: 'new\n', 'new.md': 'new\n' });

    repo.index().addAll(['*']);

    expect([...repo.index().entries()].map(entry => entry.path).sort()).toEqual([...ALL_FILES, 'new.md'].sort());
  });

  it('`statuses({ updateIndex: true })` keeps the skip-worktree bits in the index file', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { 'docs/d.md': FILES['docs/d.md']! });

    expect(repo.statuses({ updateIndex: true }).isEmpty()).toBe(true);

    expect(skipWorktreePaths((await openRepository(dir)).index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([
    ['WorkDir', 'docs/new.md'],
    ['Index', 'docs/d.md'],
    ['Both', 'docs/new.md'],
  ] as const)('`apply()` to %s refuses a diff that touches %s', async (location, file) => {
    const { dir, repo } = await createRepository();
    const before = repo.head().peelToTree();
    await writeFiles(dir, { [file]: 'new\n' });
    const index = repo.index();
    index.addAll(['*']);
    const diff = repo.diffTreeToTree(before, repo.getTree(index.writeTree()));
    index.read(true);
    await fs.rm(path.join(dir, file));
    await writeFiles(dir, FILES);
    repo.sparseCheckoutSet(['pkgs/a']);

    expect(() => repo.apply(diff, location)).toThrow(NOT_SUPPORTED);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it('refuses to exclude files during a rebase', async () => {
    const { dir, repo } = await createRepository();
    const head = repo.getAnnotatedCommit(repo.getCommit(repo.head().target()!));
    const rebase = repo.rebase(head, head);

    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow(/during a rebase/);
    expect(repo.isSparseCheckout()).toBe(false);
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);

    rebase.abort();
    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).not.toThrow();
  });

  it('refuses to update while the index has conflicts', async () => {
    const { dir, repo } = await createRepository();
    const mainRef = repo.head().name();
    const base = repo.getCommit(repo.head().target()!);
    repo.createBranch('other', base);
    await fs.writeFile(path.join(dir, 'README.md'), 'ours\n');
    commitAll(repo, 'ours');
    repo.setHead('refs/heads/other');
    repo.checkoutHead({ force: true });
    await fs.writeFile(path.join(dir, 'README.md'), 'theirs\n');
    const theirs = commitAll(repo, 'theirs');
    repo.setHead(mainRef);
    repo.checkoutHead({ force: true });
    repo.merge([repo.getAnnotatedCommit(repo.getCommit(theirs))]);
    expect(repo.index().hasConflicts()).toBe(true);

    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow(/unresolved conflicts/);
    expect(repo.isSparseCheckout()).toBe(false);
    expect(skipWorktreePaths(repo.index())).toEqual([]);
  });

  it('clones with only the given directories checked out', async () => {
    const { dir: source } = await createRepository();
    const dest = await makeTmpDir('sparse-clone');

    const repo = await cloneRepository(source, dest, { sparseCheckout: ['pkgs/a'] });

    expect(await listWorkdir(dest)).toEqual(PKGS_A_FILES);
    expect(repo.sparseCheckoutList()).toEqual(['pkgs/a']);
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
    expect(repo.statuses().isEmpty()).toBe(true);
    await expect(
      cloneRepository(source, await makeTmpDir('sparse-clone-bare'), { sparseCheckout: ['pkgs/a'], bare: true })
    ).rejects.toThrow(/cannot be combined with bare or recursive/);
  });

  it('clones nothing if a directory is invalid', async () => {
    const { dir: source } = await createRepository();
    const dest = path.join(await makeTmpDir('sparse-clone'), 'repo');
    await expect(cloneRepository(source, dest, { sparseCheckout: ['pkgs/a', '../docs'] })).rejects.toThrow(
      /invalid sparse checkout directory/
    );
    await expect(fs.access(dest)).rejects.toMatchObject({ code: 'ENOENT' });
  });

  it('does not report files outside the sparse checkout as deleted, even with the config off', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await fs.writeFile(path.join(dir, 'pkgs/a/a.txt'), 'changed\n');
    await fs.rm(path.join(dir, 'pkgs/a/deep/x.txt'));

    const statuses = [...repo.statuses().iter()].map(entry => [
      entry.path(),
      entry.status().wtModified,
      entry.status().wtDeleted,
    ]);
    expect(statuses).toEqual([
      ['pkgs/a/a.txt', true, false],
      ['pkgs/a/deep/x.txt', false, true],
    ]);
    expect(repo.statuses().len()).toBe(2);
    expect(repo.getStatusFile(path.join('pkgs', 'b', 'b.txt'))).toMatchObject({ current: true, wtDeleted: false });
    expect(repo.getStatusFile('pkgs/a/deep/x.txt')).toMatchObject({ wtDeleted: true });
    const unmodified = [...repo.statuses({ includeUnmodified: true })].find(entry => entry.path() === 'pkgs/b/b.txt')!;
    expect(unmodified.status()).toMatchObject({ current: true, wtDeleted: false });
    expect(unmodified.indexToWorkdir()).toBeNull();

    repo.config().setBool('core.sparseCheckout', false);
    expect(repo.statuses().len()).toBe(2);
    expect(repo.findStatusFile('docs/d.md')).toMatchObject({ current: true, wtDeleted: false });
  });

  it.skipIf(process.platform === 'win32')(
    'does not delete files through a symlink that replaced a tracked directory',
    async () => {
      const { dir, repo } = await createRepository();
      const outside = await makeTmpDir('sparse-outside');
      await fs.writeFile(path.join(outside, 'd.md'), FILES['docs/d.md']!);
      await fs.rm(path.join(dir, 'docs'), { recursive: true });
      await fs.symlink(outside, path.join(dir, 'docs'));

      repo.sparseCheckoutSet(['pkgs/a']);

      expect(await fs.readFile(path.join(outside, 'd.md'), 'utf8')).toBe(FILES['docs/d.md']);
    }
  );

  it.each([
    [
      'addAll',
      (index: Index, onMatch: (path: string) => number) => index.addAll(['*'], { onMatch: x => onMatch(x.path) }),
    ],
    [
      'updateAll',
      (index: Index, onMatch: (path: string) => number) => index.updateAll(['*'], { onMatch: x => onMatch(x.path) }),
    ],
  ])('%s does not stage deletions of files outside the sparse checkout', async (_, stage) => {
    const { dir, repo } = await createRepository();
    const parent = repo.getCommit(repo.head().target()!).tree();
    repo.sparseCheckoutSet(['pkgs/a']);
    await fs.writeFile(path.join(dir, 'pkgs/a/a.txt'), 'changed\n');

    const index = repo.index();
    const matched: string[] = [];
    stage(index, matchedPath => {
      matched.push(matchedPath);
      return 0;
    });
    index.write();
    const tree = repo.getTree(index.writeTree());
    repo.commit(tree, 'change a', {
      updateRef: 'HEAD',
      author: signature,
      committer: signature,
      parents: [repo.head().target()!],
    });

    expect(matched).toContain('pkgs/a/a.txt');
    expect(matched).not.toContain('pkgs/b/b.txt');
    expect(tree.getPath('pkgs/b/b.txt')?.id()).toBe(parent.getPath('pkgs/b/b.txt')!.id());
    expect(tree.getPath('docs/d.md')?.id()).toBe(parent.getPath('docs/d.md')!.id());
    expect(tree.getPath('pkgs/a/a.txt')?.id()).not.toBe(parent.getPath('pkgs/a/a.txt')!.id());
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([[['*']], [[]]])('removeAll(%j) keeps entries outside the sparse checkout', async pathspecs => {
    const { repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);

    const index = repo.index();
    index.removeAll(pathspecs);

    expect([...index.entries()].map(entry => entry.path).sort()).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([
    ['a file in place of an excluded directory', false, 'DOCS', true],
    ['a file in place of an excluded directory', true, 'DOCS', false],
    ['a file below an excluded file', true, 'docs/D.MD/x', false],
  ])('addAll compares paths like the index: %s, core.ignoreCase=%s', async (_, ignoreCase, file, isAdded) => {
    const { dir, repo: writer } = await createRepository();
    writer.config().setBool('core.ignoreCase', ignoreCase);
    const repo = await openRepository(dir);
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { [file]: 'new\n' });

    repo.index().addAll(['*']);

    expect(indexPaths(repo.index())).toEqual([...ALL_FILES, ...(isAdded ? [file] : [])].sort());
  });

  it.each<[string, (index: Index, repo: Repository) => void]>([
    ['addAll', index => index.addAll(['*'])],
    ['updateAll', index => index.updateAll(['*'])],
    ['removeAll', index => index.removeAll(['docs/*'])],
    ['write', index => index.write()],
    ['apply', (_, repo) => repo.apply(repo.diffTreeToTree(), 'Index')],
    ['checkoutHead', (_, repo) => repo.checkoutHead({ refresh: false })],
    ['checkoutTree', (_, repo) => repo.checkoutTree(repo.getObject(repo.head().target()!), { refresh: false })],
    ['checkoutIndex', (_, repo) => repo.checkoutIndex()],
    ['diffIndexToWorkdir', (index, repo) => repo.diffIndexToWorkdir(index, { updateIndex: true })],
  ])('%s refuses if the sparse checkout changed after the index was read', async (_, stage) => {
    const { dir, repo } = await createRepository();
    const other = await openRepository(dir);
    const index = repo.index();
    const refused = expect.objectContaining({ code: 'SparseCheckout' });

    other.sparseCheckoutSet(['pkgs/a']);
    expect(() => stage(index, repo)).toThrow(refused);
    expect(indexPaths(index)).toEqual(ALL_FILES);

    index.read(true);
    stage(index, repo);
    expect(indexPaths(index)).toEqual(ALL_FILES);

    other.sparseCheckoutDisable();
    expect(() => stage(index, repo)).toThrow(refused);
  });

  it.each([
    'stashApply',
    'stashPop',
  ] as const)('%s refuses if another process disabled the sparse checkout', async run => {
    const { dir, repo } = await createRepository();
    await writeFiles(dir, { 'pkgs/a/a.txt': 'stashed\n' });
    repo.stashSave({ stasher: signature });
    repo.sparseCheckoutSet(['pkgs/a']);
    (await openRepository(dir)).sparseCheckoutDisable();

    expect(() => repo[run](0)).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));

    repo.index().read(true);
    repo[run](0);
    expect(skipWorktreePaths(repo.index())).toEqual([]);
  });

  it.each<[string, (repo: Repository, tree: string) => unknown]>([
    ['checkoutTree() of a refused tree', (repo, tree) => repo.checkoutTree(repo.getObject(tree))],
    ['checkoutHead()', repo => repo.checkoutHead()],
    ['statuses()', repo => repo.statuses()],
    ['diffIndexToWorkdir()', repo => repo.diffIndexToWorkdir()],
    ['sparseCheckoutAdd()', repo => repo.sparseCheckoutAdd(['docs'])],
    ['pull()', repo => repo.pull()],
  ])('%s keeps unsaved index changes if another process changed the index', async (_, run) => {
    const { dir, repo: writer } = await createRepository();
    const head = writer.getCommit(writer.head().target()!);
    await writeFiles(dir, { 'docs/new.md': 'new\n' });
    const tree = commitAll(writer, 'next');
    writer.checkoutTree(head.asObject(), { force: true });
    writer.setHeadDetached(head);
    const repo = await openRepository(dir);
    await writeFiles(dir, { 'README.md': 'staged\n' });
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;
    await writeFiles(dir, { 'README.md': 'edited after that\n' });

    (await openRepository(dir)).sparseCheckoutSet(['pkgs/a']);

    await expect((async () => run(repo, tree))()).rejects.toThrow();
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
  });

  it('`statuses()` keeps unsaved index changes if another process disabled the sparse checkout', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { 'README.md': 'staged\n' });
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;

    (await openRepository(dir)).sparseCheckoutDisable();

    expect(() => repo.statuses()).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
  });

  it('`write()` keeps the exclusion of a submodule by another process', async () => {
    const { dir, repo } = await createRepository();
    const submodule = await initRepository(path.join(dir, 'modules/sub'));
    await writeFiles(path.join(dir, 'modules/sub'), { 'file.txt': 'file\n' });
    commitAll(submodule, 'initial');
    repo.index().addPath('modules/sub');
    commitAll(repo, 'add submodule');

    (await openRepository(dir)).sparseCheckoutSet(['docs', 'pkgs']);

    expect(() => repo.index().write()).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));
  });

  it('addAll refuses a file that another process excluded and then built again', async () => {
    const { dir, repo } = await createRepository();
    const index = repo.index();
    (await openRepository(dir)).sparseCheckoutSet(['pkgs']);
    await writeFiles(dir, { 'docs/d.md': 'built again\n' });

    expect(() => index.addAll(['*'])).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));
  });

  it.each(['changed\n', 'docs\n'])('addAll works after an excluded file was staged: %j', async content => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    await writeFiles(dir, { 'docs/d.md': content });

    repo.index().addPath('docs/d.md');
    repo.index().addAll(['*']);

    expect(indexPaths(repo.index())).toEqual(ALL_FILES);
  });

  it('keeps unsaved index changes if the index file has no checksum', async () => {
    const { dir, repo: writer } = await createRepository();
    await rewriteIndex(writer, 'zero');
    const repo = await openRepository(dir);
    await writeFiles(dir, { 'README.md': 'staged\n' });
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;

    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
    expect(repo.isSparseCheckout()).toBe(false);

    repo.index().write();
    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: [] });
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
  });

  it.each<[string, (repo: Repository) => void]>([
    ['checkoutHead()', repo => repo.checkoutHead()],
    ['checkoutHead({ dryRun: true })', repo => repo.checkoutHead({ dryRun: true })],
    ['checkoutTree()', repo => repo.checkoutTree(repo.getObject(repo.head().target()!))],
    [
      'checkoutIndex() of another index',
      repo => {
        const tree = repo.getCommit(repo.head().target()!).tree();
        repo.checkoutIndex(repo.mergeTrees(tree, tree, tree));
      },
    ],
    ['statuses()', repo => repo.statuses()],
    ['getStatusFile()', repo => repo.getStatusFile('README.md')],
    ['findStatusFile()', repo => repo.findStatusFile('README.md')],
    ['diffIndexToWorkdir()', repo => repo.diffIndexToWorkdir()],
    ['diffTreeToWorkdirWithIndex()', repo => repo.diffTreeToWorkdirWithIndex()],
  ])('%s refuses to drop unsaved index changes if the index file has no checksum', async (_, run) => {
    const { dir, repo: writer } = await createRepository();
    writer.sparseCheckoutSet(['pkgs/a']);
    await rewriteIndex(writer, 'zero');
    const repo = await openRepository(dir);
    await writeFiles(dir, { 'README.md': 'staged\n' });
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;

    expect(() => run(repo)).toThrow(expect.objectContaining({ code: 'SparseCheckout' }));
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);

    repo.index().write();
    run(repo);
    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
  });

  it('`checkoutIndex()` keeps unsaved index changes if the index file has no checksum', async () => {
    const { dir, repo: writer } = await createRepository();
    writer.sparseCheckoutSet(['pkgs/a']);
    await rewriteIndex(writer, 'zero');
    const repo = await openRepository(dir);
    await writeFiles(dir, { 'README.md': 'staged\n' });
    repo.index().addPath('README.md');
    const staged = repo.index().getByPath('README.md')!.id;

    repo.checkoutIndex(null, { path: 'pkgs/a' });

    expect(repo.index().getByPath('README.md')!.id).toBe(staged);
  });

  it.each<[string, Record<string, string>, string, string | null]>([
    ['deletes an excluded file with staged changes', {}, 'staged\n', 'SparseCheckout'],
    ['deletes an excluded file without staged changes', {}, 'docs\n', null],
    ['has a file in place of an excluded directory', { docs: 'a file\n' }, 'docs\n', 'SparseCheckout'],
  ])('`checkoutTree()` never drops staged work: a tree that %s', async (_, added, content, code) => {
    const { dir, repo: writer } = await createRepository();
    const initial = writer.getCommit(writer.head().target()!);
    await fs.rm(path.join(dir, 'docs'), { recursive: true });
    await writeFiles(dir, added);
    const target = commitAll(writer, 'without docs');
    writer.checkoutTree(initial.asObject(), { force: true });
    writer.setHeadDetached(initial);
    await writeFiles(dir, { 'docs/d.md': content });
    writer.index().addPath('docs/d.md');
    writer.index().write();
    const repo = await openRepository(dir);
    repo.sparseCheckoutSet(['pkgs']);
    const before = indexPaths(repo.index());
    let outcome: string | null = null;

    try {
      repo.checkoutTree(repo.getObject(target));
    } catch (e) {
      outcome = (e as { code: string }).code;
    }

    expect(before).toEqual(ALL_FILES);
    expect(outcome).toBe(code);
    expect(indexPaths(repo.index())).toEqual(code == null ? before.filter(x => x !== 'docs/d.md') : before);
  });

  it('keeps submodules in the index, whose directories follow the cone as in git', async () => {
    const { dir: source, repo: sourceRepo } = await createRepository();
    const submodules = ['docs/sub', 'pkgs/a/sub', 'sub'];
    for (const submodule of submodules) {
      const repo = await initRepository(path.join(source, submodule));
      await writeFiles(path.join(source, submodule), { 'file.txt': 'file\n' });
      commitAll(repo, 'initial');
      sourceRepo.index().addPath(submodule);
    }
    commitAll(sourceRepo, 'add submodules');
    const dest = path.join(await makeTmpDir('sparse-clone'), 'repo');
    const repo = await cloneRepository(source, dest, { sparseCheckout: ['pkgs/a'] });
    const expectSubmodules = async (expected: string[]) => {
      const dirs = await glob(submodules, { cwd: dest, onlyDirectories: true });
      expect(dirs.sort()).toEqual(expected);
      repo.index().addAll(['*']);
      repo.index().updateAll(['*']);
      expect(indexPaths(repo.index())).toEqual([...ALL_FILES, ...submodules].sort());
    };

    await expectSubmodules(['pkgs/a/sub', 'sub']);
    repo.sparseCheckoutAdd(['docs']);
    await expectSubmodules(submodules);
    repo.sparseCheckoutSet(['pkgs/a']);
    await expectSubmodules(['pkgs/a/sub', 'sub']);
    repo.sparseCheckoutDisable();
    await expectSubmodules(submodules);
  });

  it('notices an excluded file that is back if the index file has no checksum', async () => {
    const { dir, repo: writer } = await createRepository();
    writer.sparseCheckoutSet(['pkgs/a']);
    await rewriteIndex(writer, 'zero');
    await fs.writeFile(path.join(writer.path(), 'info', 'exclude'), '*.log\n');
    await writeFiles(dir, { 'docs/d.md': 'local change\n', 'pkgs/a/ignored.log': '', 'pkgs/new/untracked.txt': '' });
    const repo = await openRepository(dir);

    const listed = ['docs/d.md', 'pkgs/a/ignored.log', 'pkgs/new/untracked.txt'];
    expect([...repo.statuses()].map(entry => entry.path())).toEqual(listed);
    expect([...repo.statuses({ includeUntracked: false, includeIgnored: false })].map(entry => entry.path())).toEqual([
      'docs/d.md',
    ]);
    expect(repo.getStatusFile('docs/d.md').wtModified).toBe(true);
    expect(() => repo.getStatusFile('docs')).toThrow(expect.objectContaining({ code: 'Ambiguous' }));
  });

  it('does not report an excluded file as deleted if its name is not UTF-8', async () => {
    const { dir, repo: writer } = await createRepository();
    writer.sparseCheckoutSet(['pkgs/a']);
    await rewriteIndex(writer, 'sha1', body => {
      body[body.indexOf('docs/d.md') + 'docs/'.length] = 0xff;
    });
    const repo = await openRepository(dir);

    const statuses = [...repo.statuses()].map(entry => entry.status());

    expect(statuses.filter(status => status.wtDeleted)).toEqual([]);
    expect(statuses.filter(status => status.indexNew)).toHaveLength(1);
  });

  it.each<[string, boolean, CheckoutOptions, boolean]>([
    ['a pattern in another case', true, { path: 'DOCS' }, true],
    ['a literal path in another case', true, { path: 'DOCS', disablePathspecMatch: true }, true],
    ['a pattern in another case', false, { path: 'DOCS' }, false],
    ['a literal path in another case', false, { path: 'DOCS', disablePathspecMatch: true }, false],
    [
      'a literal path with native separators',
      true,
      { path: path.join('docs', 'new.md'), disablePathspecMatch: true },
      true,
    ],
    ['a literal path that starts with ./', false, { path: './docs/new.md', disablePathspecMatch: true }, true],
    ['a literal path of another directory', true, { path: 'doc', disablePathspecMatch: true }, false],
    ['a pattern that starts with #', false, { path: '#a' }, false],
    ['an empty literal path', false, { path: '', disablePathspecMatch: true }, false],
  ])('checkouts of %s, core.ignoreCase=%s, never write excluded files', async (_, ignoreCase, options, isRefused) => {
    const { dir, repo, next } = await createSparseWithCommit('docs/new.md', ignoreCase);
    const index = repo.mergeTrees(next.tree(), next.tree(), next.tree());

    for (const checkout of [
      () => repo.checkoutTree(next.asObject(), options),
      () => repo.checkoutIndex(index, options),
    ]) {
      if (isRefused) {
        expect(checkout).toThrow(NOT_SUPPORTED);
      } else {
        expect(checkout).not.toThrow();
      }
      expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    }
  });

  it.each([
    ['docs', false],
    ['DOCS', true],
  ])('`apply()` does not replace an excluded directory: %s, core.ignoreCase=%s', async (file, ignoreCase) => {
    const { dir, repo: writer } = await createRepository();
    writer.config().setBool('core.ignoreCase', ignoreCase);
    const repo = await openRepository(dir);
    repo.sparseCheckoutSet(['pkgs/a']);
    const other = await createRepository();
    await fs.rm(path.join(other.dir, 'docs'), { recursive: true });
    const base = other.repo.getCommit(commitAll(other.repo, 'without docs')).tree();
    await writeFiles(other.dir, { [file]: 'new\n' });
    const target = other.repo.getCommit(commitAll(other.repo, 'with a file')).tree();

    expect(() => repo.apply(other.repo.diffTreeToTree(base, target), 'Index')).toThrow(NOT_SUPPORTED);

    expect(indexPaths(repo.index())).toEqual(ALL_FILES);
  });

  it.skipIf(process.platform === 'win32' || process.getuid?.() === 0)(
    'does not check out excluded files if it cannot look for the pattern file',
    async () => {
      const { dir, repo, next } = await createSparseWithCommit('docs/new.md', false);
      const info = path.join(repo.path(), 'info');
      await fs.chmod(info, 0);
      try {
        expect(() => repo.checkoutTree(next.asObject())).toThrow(expect.objectContaining({ code: 'Io' }));
      } finally {
        await fs.chmod(info, 0o755);
      }
      expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    }
  );

  it('throws from operations that do not respect sparse checkout', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    const head = repo.getCommit(repo.head().target()!);
    const annotated = repo.getAnnotatedCommit(head);
    const operations: Array<[string, () => unknown]> = [
      ['merge', () => repo.merge([annotated])],
      ['rebase', () => repo.rebase(annotated, annotated)],
      ['rebase inMemory false', () => repo.rebase(annotated, annotated, undefined, { inMemory: false })],
      ['openRebase', () => repo.openRebase()],
      ['openRebase inMemory', () => repo.openRebase({ inMemory: true })],
      ['cherrypick', () => repo.cherrypick(head)],
      ['revert', () => repo.revert(head)],
      ['stashSave', () => repo.stashSave({ stasher: signature })],
      ['stashApply', () => repo.stashApply(0)],
      ['stashPop', () => repo.stashPop(0)],
      ['checkoutHead force', () => repo.checkoutHead({ force: true })],
      ['checkoutHead recreateMissing', () => repo.checkoutHead({ recreateMissing: true })],
      ['checkoutIndex force', () => repo.checkoutIndex(undefined, { force: true })],
      ['checkoutTree force', () => repo.checkoutTree(head.asObject(), { force: true })],
    ];
    for (const [name, operation] of operations) {
      expect(operation, name).toThrow(NOT_SUPPORTED);
    }
    await expect(repo.pull()).rejects.toMatchObject({
      code: 'SparseCheckout',
      message: expect.stringMatching(NOT_SUPPORTED),
    });

    repo.checkoutHead();
    repo.rebase(annotated, annotated, undefined, { inMemory: true });
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([
    ['cone mode off', { cone: false }, '/*\n!/*/\n/pkgs/a/\n'],
    ['non-cone patterns', { cone: undefined }, '*.md\n'],
    ['glob in a directory', { cone: true }, '/*\n!/*/\n/pkgs/*/\n'],
    ['a parent segment in a directory', { cone: true }, '/*\n!/*/\n/pkgs/../docs/\n'],
  ])('rejects a sparse checkout with %s', async (_, { cone }, patterns) => {
    const { repo } = await createRepository();
    const config = repo.config();
    config.setBool('core.sparseCheckout', true);
    if (cone !== undefined) {
      config.setBool('core.sparseCheckoutCone', cone);
    }
    await fs.mkdir(path.join(repo.path(), 'info'), { recursive: true });
    await fs.writeFile(path.join(repo.path(), 'info', 'sparse-checkout'), patterns);

    expect(() => repo.sparseCheckoutList()).toThrow('non-cone sparse checkout is not supported');
    expect(() => repo.sparseCheckoutAdd(['docs'])).toThrow('non-cone sparse checkout is not supported');
    expect(() => repo.sparseCheckoutReapply()).toThrow('non-cone sparse checkout is not supported');
  });

  it('does not refuse a checkout in a repository that never was sparse if another process changed the index', async () => {
    const dir = await useFixture('commits');
    const [repo, other] = [await openRepository(dir), await openRepository(dir)];
    for (const [handle, name] of [
      [repo, 'unsaved'],
      [other, 'saved'],
    ] as const) {
      await fs.writeFile(path.join(dir, name), name);
      handle.index().addPath(name);
    }
    other.index().write();
    expect(() => repo.checkoutTree(repo.getObject(repo.head().target()!))).not.toThrow();
  });

  it('checks out files if sparse checkout is off and stale non-cone patterns are left', async () => {
    const { dir, repo, next } = await createSparseWithCommit('docs/new.md', false);
    repo.sparseCheckoutDisable();
    await fs.writeFile(path.join(repo.path(), 'info', 'sparse-checkout'), '*.md\n');
    repo.checkoutTree(next.asObject());
    expect(await listWorkdir(dir)).toEqual([...ALL_FILES, 'docs/new.md'].sort());
  });

  it('keeps sparse checkout state per linked worktree only with extensions.worktreeConfig', async () => {
    const { dir, repo } = await createRepository();
    const worktreePath = path.join(await makeTmpDir('sparse-worktree'), 'wt');
    const worktreeRepo = await openRepository(repo.worktree('wt', worktreePath).path());

    expect(() => worktreeRepo.sparseCheckoutSet(['pkgs/a'])).toThrow(/requires extensions.worktreeConfig/);
    expect(() => repo.sparseCheckoutSet(['pkgs/a'])).toThrow(/requires extensions.worktreeConfig/);

    repo.config().setI32('core.repositoryformatversion', 1);
    repo.config().setBool('extensions.worktreeConfig', true);
    worktreeRepo.sparseCheckoutSet(['pkgs/a']);

    expect(worktreeRepo.isSparseCheckout()).toBe(true);
    expect(await listWorkdir(worktreePath)).toEqual(PKGS_A_FILES);
    expect((await openRepository(dir)).isSparseCheckout()).toBe(false);
    expect(await listWorkdir(dir)).toEqual(ALL_FILES);
    expect(await fs.readFile(path.join(worktreeRepo.path(), 'config.worktree'), 'utf8')).toMatch(
      /sparseCheckout = true/
    );
  });
});

describe.skipIf(!hasConeModeGit())('sparse checkout interoperability with git', () => {
  async function gitClone(source: string, autocrlf = false): Promise<string> {
    const dest = path.join(await makeTmpDir('sparse-git-clone'), 'repo');
    git(source, 'clone', '--quiet', '--config', `core.autocrlf=${autocrlf}`, source, dest);
    return dest;
  }

  function gitSparseSet(dir: string, ...directories: string[]) {
    git(dir, 'sparse-checkout', 'set', '--cone', '--no-sparse-index', ...directories);
  }

  it('writes the same state as git sparse-checkout set', async () => {
    const { dir: source } = await createRepository();
    const esGitDir = await gitClone(source);
    const gitDir = await gitClone(source);
    const repo = await openRepository(esGitDir);

    repo.sparseCheckoutSet(['pkgs/a', 'docs']);
    gitSparseSet(gitDir, 'pkgs/a', 'docs');

    expect(await readPatternFile(path.join(esGitDir, '.git'))).toBe(await readPatternFile(path.join(gitDir, '.git')));
    expect(lsFiles(esGitDir)).toBe(lsFiles(gitDir));
    expect(await listWorkdir(esGitDir)).toEqual(await listWorkdir(gitDir));
    expect(git(esGitDir, 'status', '--porcelain')).toBe('');
    expect(git(esGitDir, 'sparse-checkout', 'list')).toBe('docs\npkgs/a\n');
    git(esGitDir, 'sparse-checkout', 'reapply');
    expect(lsFiles(esGitDir)).toBe(lsFiles(gitDir));

    repo.sparseCheckoutDisable();
    expect(
      git(esGitDir, 'ls-files', '-t')
        .split('\n')
        .filter(line => line.startsWith('S '))
    ).toEqual([]);
    expect(git(esGitDir, 'status', '--porcelain')).toBe('');
  });

  it('checks out a directory with glob characters in its name like git', async () => {
    const { dir: source, repo: sourceRepo } = await createRepository();
    await writeFiles(source, { '[a]/file.txt': 'brackets\n', 'a/file.txt': 'a\n' });
    commitAll(sourceRepo, 'add directories');
    const esGitDir = await gitClone(source);
    const gitDir = await gitClone(source);
    const repo = await openRepository(esGitDir);

    repo.sparseCheckoutSet(['[a]']);
    git(gitDir, 'sparse-checkout', 'set', '--cone', '--no-sparse-index', '--skip-checks', '[a]');

    expect(await readPatternFile(path.join(esGitDir, '.git'))).toBe(await readPatternFile(path.join(gitDir, '.git')));
    expect(await listWorkdir(esGitDir)).toEqual(['README.md', '[a]/file.txt']);
    expect(repo.sparseCheckoutList()).toEqual(['[a]']);

    repo.sparseCheckoutAdd(['a']);
    expect(git(esGitDir, 'sparse-checkout', 'list')).toBe('[a]\na\n');
    expect(await listWorkdir(esGitDir)).toEqual(['README.md', '[a]/file.txt', 'a/file.txt']);
  });

  it('clones into the same state as git', async () => {
    const { dir: source } = await createRepository();
    const dest = path.join(await makeTmpDir('sparse-clone'), 'repo');
    const gitDir = await gitClone(source);

    const repo = await cloneRepository(source, dest, { sparseCheckout: ['pkgs/a'] });
    gitSparseSet(gitDir, 'pkgs/a');
    // The clone has no config of its own before checkout, so git must see the value libgit2 used.
    git(dest, 'config', 'core.autocrlf', repo.config().findString('core.autocrlf') ?? 'false');

    expect(lsFiles(dest)).toBe(lsFiles(gitDir));
    expect(git(dest, 'status', '--porcelain')).toBe('');
    expect(git(dest, 'sparse-checkout', 'list')).toBe('pkgs/a\n');
  });

  it('reads and updates a sparse checkout set up by git', async () => {
    const { dir: source } = await createRepository();
    const gitDir = await gitClone(source);
    gitSparseSet(gitDir, 'pkgs/a');
    const repo = await openRepository(gitDir);

    expect(repo.isSparseCheckout()).toBe(true);
    expect(repo.sparseCheckoutList()).toEqual(['pkgs/a']);
    expect(repo.statuses().isEmpty()).toBe(true);
    expect(() => repo.merge([repo.getAnnotatedCommit(repo.getCommit(repo.head().target()!))])).toThrow(NOT_SUPPORTED);

    repo.sparseCheckoutAdd(['pkgs/b']);
    expect(git(gitDir, 'sparse-checkout', 'list')).toBe('pkgs/a\npkgs/b\n');
    expect(git(gitDir, 'status', '--porcelain')).toBe('');
    expect(await listWorkdir(gitDir)).toEqual([...PKGS_A_FILES, 'pkgs/b/b.txt'].sort());
    expect(git(gitDir, 'config', '--worktree', 'core.sparseCheckout')).toBe('true\n');
  });

  it('notices that git enabled sparse checkout after the repository was opened', async () => {
    const { dir, repo } = await createRepository();
    expect(repo.isSparseCheckout()).toBe(false);

    gitSparseSet(dir, 'pkgs/a');

    expect(repo.isSparseCheckout()).toBe(true);
    expect(() => repo.checkoutHead({ force: true })).toThrow(NOT_SUPPORTED);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
  });

  it('rejects a non-cone sparse checkout set up by git', async () => {
    const { dir: source } = await createRepository();
    const gitDir = await gitClone(source);
    git(gitDir, 'sparse-checkout', 'set', '--no-cone', '/*.md');
    const repo = await openRepository(gitDir);

    expect(repo.isSparseCheckout()).toBe(true);
    expect(() => repo.sparseCheckoutList()).toThrow('non-cone sparse checkout is not supported');
  });

  it('keeps a modified file marked assume-unchanged when it leaves the cone', async () => {
    const { dir, repo } = await createRepository();
    git(dir, 'update-index', '--assume-unchanged', 'docs/d.md', 'pkgs/b/b.txt');
    await fs.writeFile(path.join(dir, 'docs/d.md'), 'local change\n');

    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: ['docs/d.md'] });
    expect(await fs.readFile(path.join(dir, 'docs/d.md'), 'utf8')).toBe('local change\n');
    expect(await listWorkdir(dir)).not.toContain('pkgs/b/b.txt');
  });

  it('applies the same checkout filters as git with core.autocrlf=true', async () => {
    const { dir: source } = await createRepository();
    const esGitDir = await gitClone(source, true);
    const gitDir = await gitClone(source, true);
    git(esGitDir, 'update-index', '--assume-unchanged', 'docs/d.md');
    const repo = await openRepository(esGitDir);

    expect(repo.sparseCheckoutSet(['pkgs/a'])).toEqual({ keptPaths: [] });
    expect(repo.sparseCheckoutAdd(['pkgs/b'])).toEqual({ keptPaths: [] });
    gitSparseSet(gitDir, 'pkgs/a', 'pkgs/b');

    const files = await listWorkdir(esGitDir);
    expect(files).toEqual(await listWorkdir(gitDir));
    for (const file of files) {
      expect(await fs.readFile(path.join(esGitDir, file)), file).toEqual(await fs.readFile(path.join(gitDir, file)));
    }
    expect(git(esGitDir, 'status', '--porcelain')).toBe('');
  });

  it('keeps the skip-worktree bits of submodule entries in step with the cone', async () => {
    const { dir: source, repo: sourceRepo } = await createRepository();
    const head = sourceRepo.head().target()!;
    git(source, 'update-index', '--add', '--cacheinfo', `160000,${head},pkgs/a/sub`);
    git(source, 'update-index', '--add', '--cacheinfo', `160000,${head},pkgs/b/sub`);
    git(source, 'commit', '--quiet', '-m', 'add submodules');
    const dest = path.join(await makeTmpDir('sparse-clone'), 'repo');

    const repo = await cloneRepository(source, dest, { sparseCheckout: ['pkgs/a'] });
    const gitDir = await gitClone(source);
    gitSparseSet(gitDir, 'pkgs/a');

    expect(lsFiles(dest)).toBe(lsFiles(gitDir));
    repo.sparseCheckoutDisable();
    expect(skipWorktreePaths(repo.index())).toEqual([]);
  });

  it.each([
    ['a changed included file', { 'pkgs/a/a.txt': 'new\n' }, {}, null],
    ['an added excluded file', { 'docs/new.md': 'new\n' }, {}, 'SparseCheckout'],
    ['a changed excluded file', { 'docs/d.md': 'new\n' }, {}, 'SparseCheckout'],
    ['`force`', { 'pkgs/a/a.txt': 'new\n' }, { force: true }, 'SparseCheckout'],
    ['`recreateMissing`', { 'pkgs/a/a.txt': 'new\n' }, { recreateMissing: true }, 'SparseCheckout'],
  ])('never writes excluded files of a sparse submodule: %s', async (_, changes, checkout, code) => {
    const { dir: source, repo: sourceRepo } = await createRepository();
    const parent = await makeTmpDir('sparse-parent');
    git(parent, 'init', '--quiet');
    git(parent, '-c', 'protocol.file.allow=always', 'submodule', '--quiet', 'add', source, 'sub');
    const sub = path.join(parent, 'sub');
    git(sub, 'config', 'core.autocrlf', 'false');
    gitSparseSet(sub, 'pkgs/a');
    const before = git(sub, 'rev-parse', 'HEAD').trim();
    await writeFiles(source, changes);
    const target = commitAll(sourceRepo, 'change');
    git(parent, 'update-index', '--cacheinfo', `160000,${target},sub`);

    const submodule = (await openRepository(parent)).getSubmodule('sub');
    const outcome = await submodule.update({ checkout }).then(
      () => null,
      e => e.code
    );

    expect(outcome).toBe(code);
    expect(await listWorkdir(sub)).toEqual(PKGS_A_FILES);
    expect(git(sub, 'rev-parse', 'HEAD').trim()).toBe(code == null ? target : before);
    expect(git(sub, 'status', '--porcelain')).toBe('');
  });

  it.each<[string, Record<string, string>, CheckoutOptions, string | null]>([
    ['a changed included file', { 'pkgs/a/a.txt': 'new\n' }, {}, null],
    ['an added excluded file', { 'docs/new.md': 'new\n' }, {}, 'SparseCheckout'],
    ['a changed excluded file', { 'docs/d.md': 'new\n' }, {}, 'SparseCheckout'],
    ['an added excluded file outside `path`', { 'docs/new.md': 'new\n' }, { path: 'pkgs/a' }, null],
    ['a changed excluded file with `updateOnly`', { 'docs/d.md': 'new\n' }, { updateOnly: true }, 'SparseCheckout'],
    [
      'a changed excluded file with `allowConflicts`',
      { 'docs/d.md': 'new\n' },
      { allowConflicts: true },
      'SparseCheckout',
    ],
  ])('`checkoutTree()` never writes excluded files: %s', async (_, changes, options, code) => {
    const { dir, repo } = await createRepository();
    const initial = repo.head().target()!;
    await writeFiles(dir, changes);
    const target = commitAll(repo, 'change');
    git(dir, 'checkout', '--quiet', '--detach', initial);
    gitSparseSet(dir, 'pkgs/a');
    const sparse = await openRepository(dir);
    let outcome: unknown = null;

    try {
      sparse.checkoutTree(sparse.getObject(target), options);
    } catch (e) {
      outcome = (e as { code: string }).code;
    }

    expect(outcome).toBe(code);
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(await fs.readFile(path.join(dir, 'pkgs/a/a.txt'), 'utf8')).toBe(changes['pkgs/a/a.txt'] ?? 'a\n');
  });

  it('keeps a linked worktree sparse checkout readable by git', async () => {
    const { dir: source } = await createRepository();
    const mainDir = await gitClone(source);
    const worktreePath = path.join(await makeTmpDir('sparse-git-worktree'), 'wt');
    git(mainDir, 'worktree', 'add', '--quiet', worktreePath);
    git(mainDir, 'config', 'extensions.worktreeConfig', 'true');
    const repo = await openRepository(worktreePath);

    repo.sparseCheckoutSet(['pkgs/a']);

    expect(git(worktreePath, 'sparse-checkout', 'list')).toBe('pkgs/a\n');
    expect(git(worktreePath, 'status', '--porcelain')).toBe('');
    expect(git(mainDir, 'status', '--porcelain')).toBe('');
    expect(await listWorkdir(mainDir)).toEqual(ALL_FILES);
  });
});
