import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import glob from 'fast-glob';
import { afterAll, describe, expect, it } from 'vitest';
import { cloneRepository, type Index, initRepository, openRepository, type Repository } from '../index';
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
  ...process.env,
  GIT_CONFIG_NOSYSTEM: '1',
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
    .map(entry => entry.path.toString())
    .sort();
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
    const invalid = ['', '/', '/pkgs/a', '../pkgs', 'pkgs/../docs', 'pkgs//a', './pkgs', '.', 'pkgs\\a', 'pkgs/\na'];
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
    expect(repo.statuses().len()).toBe(2n);
    expect(repo.getStatusFile('pkgs/b/b.txt')).toMatchObject({ current: true, wtDeleted: false });
    expect(repo.getStatusFile('pkgs/a/deep/x.txt')).toMatchObject({ wtDeleted: true });
    const unmodified = [...repo.statuses({ includeUnmodified: true })].find(entry => entry.path() === 'pkgs/b/b.txt')!;
    expect(unmodified.status()).toMatchObject({ current: true, wtDeleted: false });
    expect(unmodified.indexToWorkdir()).toBeNull();

    repo.config().setBool('core.sparseCheckout', false);
    expect(repo.statuses().len()).toBe(2n);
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

  it('removeAll keeps entries outside the sparse checkout', async () => {
    const { repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);

    const index = repo.index();
    index.removeAll(['*']);

    expect([...index.entries()].map(entry => entry.path.toString()).sort()).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it('throws from operations that do not respect sparse checkout', async () => {
    const { dir, repo } = await createRepository();
    repo.sparseCheckoutSet(['pkgs/a']);
    const head = repo.getCommit(repo.head().target()!);
    const annotated = repo.getAnnotatedCommit(head);
    const operations: Array<[string, () => unknown]> = [
      ['merge', () => repo.merge([annotated])],
      ['rebase', () => repo.rebase(annotated, annotated)],
      ['openRebase', () => repo.openRebase()],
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

    repo.checkoutHead();
    repo.rebase(annotated, annotated, undefined, { inmemory: true });
    expect(await listWorkdir(dir)).toEqual(PKGS_A_FILES);
    expect(skipWorktreePaths(repo.index())).toEqual(['docs/d.md', 'pkgs/b/b.txt']);
  });

  it.each([
    ['cone mode off', { cone: false }, '/*\n!/*/\n/pkgs/a/\n'],
    ['non-cone patterns', { cone: undefined }, '*.md\n'],
    ['glob in a directory', { cone: true }, '/*\n!/*/\n/pkgs/*/\n'],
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
