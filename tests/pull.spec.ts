import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import fs from 'node:fs/promises';
import path from 'node:path';
import { afterAll, describe, expect, it, vi } from 'vitest';
import {
  cloneRepository,
  type Index,
  initRepository,
  isPullConflictError,
  openRepository,
  type PullOptions,
  type PullStatus,
  type PullStrategy,
  type Repository,
  type RepositoryOpenOptions,
} from '../index';
import { isTarget } from './env';
import { commitFiles, signature as sig } from './fixtures';
import { cleanGitEnv, createGitHttpServer, hasGit } from './http-server';
import { makeTmpDir } from './tmp';

// Pull behaviour depends on git config, so keep the user's global config (pull.rebase, user.*) out.
// The global config also overrides the system's `core.autocrlf=true` (set on Windows runners),
// which would check files out with CRLF.
const isolatedHome = await vi.hoisted(async () => {
  const fs = await import('node:fs');
  const os = await import('node:os');
  const path = await import('node:path');
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'es-git-pull-home-'));
  process.env.HOME = home;
  process.env.USERPROFILE = home;
  process.env.XDG_CONFIG_HOME = home;
  fs.writeFileSync(path.join(home, '.gitconfig'), '[core]\n\tautocrlf = false\n');
  return home;
});

afterAll(async () => {
  await fs.rm(isolatedHome, { recursive: true, force: true });
});

// Git for Windows ships `pull.rebase=false` in the system config and no global config can unset it,
// so pulling without any pull config is only observable where the system config leaves it unset.
const systemPullConfig = await (async () => {
  const config = (await initRepository(await makeTmpDir('pull-probe'))).config();
  return config.findString('pull.rebase') != null || config.findString('pull.ff') != null;
})();

function headOf(repo: Repository) {
  return repo.head().target()!;
}

async function forcePushCommit(author: Repository, oid: string) {
  author.createBranch('forced', author.getCommit(oid), { force: true });
  await author.getRemote('origin').push(['+refs/heads/forced:refs/heads/main']);
}

/**
 * A bare `remote`, an `author` clone that publishes to it, and a `local` clone that pulls.
 * Both start at `base`, which adds `base.txt`.
 */
async function setup() {
  const remotePath = await makeTmpDir('pull-remote');
  await initRepository(remotePath, { bare: true, initialHead: 'main' });
  const author = await initRepository(await makeTmpDir('pull-author'), { initialHead: 'main' });
  author.createRemote('origin', remotePath);
  const base = await commitFiles(author, { 'base.txt': 'base\n' }, 'base', { parents: [], updateRef: 'HEAD' });
  await author.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
  const localPath = await makeTmpDir('pull-local');
  const local = await cloneRepository(remotePath, localPath);
  const publish = async (files: Record<string, string>, message: string) => {
    const oid = await commitFiles(author, files, message);
    await author.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
    return oid;
  };
  return { remotePath, author, base, local, localPath, publish };
}

async function readFile(repo: Repository, name: string) {
  return fs.readFile(path.join(repo.workdir()!, name), 'utf8').catch(() => null);
}

/** Does what `git update-index --assume-unchanged` does, by setting the bit in the index file. */
async function assumeUnchanged(repo: Repository, name: string) {
  const CHECKSUM_LENGTH = 20;
  const ASSUME_UNCHANGED = 0x80;
  const indexPath = path.join(repo.path(), 'index');
  const content = (await fs.readFile(indexPath)).subarray(0, -CHECKSUM_LENGTH);
  const flags = content.indexOf(`${name}\0`) - 2;
  content.writeUInt8(content.readUInt8(flags) | ASSUME_UNCHANGED, flags);
  await fs.writeFile(indexPath, Buffer.concat([content, createHash('sha1').update(content).digest()]));
  repo.index().read(true);
}

/** What a pull may change: HEAD, the index and the files in the working tree. */
function contents(repo: Repository) {
  const workdir = repo.workdir()!;
  const files = readdirSync(workdir, { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile())
    .map(entry => path.relative(workdir, path.join(entry.parentPath, entry.name)))
    .filter(name => !name.startsWith('.git'))
    .sort();
  return {
    head: [repo.head().name(), headOf(repo), repo.getReference('refs/heads/main').target()],
    index: [...repo.index().entries()].map(entry => [entry.path.toString(), entry.id, entry.mode]),
    files: files.map(name => [name, readFileSync(path.join(workdir, name), 'utf8')]),
  };
}

/** Pulls with git in a copy of `repo`, and returns the copy. */
async function pullWithGit(repo: Repository, option: '--ff-only' | '--rebase') {
  const copy = await makeTmpDir('pull-git');
  await fs.cp(repo.workdir()!, copy, { recursive: true });
  const identity = ['-c', `user.name=${sig.name}`, '-c', `user.email=${sig.email}`];
  execFileSync('git', [...identity, 'pull', '--quiet', option], { cwd: copy, env: cleanGitEnv(copy), stdio: 'pipe' });
  return openRepository(copy);
}

describe('pull', () => {
  const lines = 'a\nb\nc\nd\ne\nf\ng\n';
  type Ctx = Awaited<ReturnType<typeof setup>> & { localHead: string; fetched: string };

  it.for<{
    name: string;
    remote: Record<string, string> | null;
    localCommit: Record<string, string> | null;
    strategy?: PullStrategy;
    status: PullStatus;
    head: (ctx: Ctx) => string | 'new';
    state: string;
    verify?: (ctx: Ctx) => Promise<void>;
  }>([
    {
      name: 'nothing new upstream',
      remote: null,
      localCommit: null,
      status: 'UpToDate',
      head: ctx => ctx.localHead,
      state: 'Clean',
    },
    {
      name: 'rebase with only local commits',
      remote: null,
      localCommit: { 'l.txt': 'l\n' },
      strategy: 'Rebase',
      status: 'UpToDate',
      head: ctx => ctx.localHead,
      state: 'Clean',
    },
    {
      name: 'fast-forward',
      remote: { 'a.txt': 'a\n' },
      localCommit: null,
      status: 'FastForward',
      head: ctx => ctx.fetched,
      state: 'Clean',
      verify: async ({ local }) => {
        expect(await readFile(local, 'a.txt')).toBe('a\n');
        expect(local.index().getByPath('a.txt')).not.toBeNull();
        expect(local.reflog('refs/heads/main').get(0)?.message()).toBe('pull: Fast-forward');
      },
    },
    {
      name: 'merge',
      remote: { 'a.txt': 'a\n' },
      localCommit: { 'l.txt': 'l\n' },
      strategy: 'Merge',
      status: 'Merge',
      head: () => 'new',
      state: 'Clean',
      verify: async ({ local, localHead, fetched, remotePath }) => {
        const head = headOf(local);
        expect(local.revparseSingle(`${head}^1`)).toBe(localHead);
        expect(local.revparseSingle(`${head}^2`)).toBe(fetched);
        expect(local.getCommit(head).message()).toBe(`Merge branch 'main' of ${remotePath}\n`);
        expect(await readFile(local, 'a.txt')).toBe('a\n');
        expect(await readFile(local, 'l.txt')).toBe('l\n');
      },
    },
    {
      name: 'merge with conflict',
      remote: { 'base.txt': 'remote\n' },
      localCommit: { 'base.txt': 'local\n' },
      strategy: 'Merge',
      status: 'Conflict',
      head: ctx => ctx.localHead,
      state: 'Merge',
      verify: async ({ local, fetched }) => {
        expect(local.index().hasConflicts()).toBe(true);
        expect(local.revparseSingle('MERGE_HEAD')).toBe(fetched);
      },
    },
    {
      name: 'rebase',
      remote: { 'a.txt': 'a\n' },
      localCommit: { 'l.txt': 'l\n' },
      strategy: 'Rebase',
      status: 'Rebase',
      head: () => 'new',
      state: 'Clean',
      verify: async ({ local, fetched }) => {
        const head = headOf(local);
        expect(local.head().name()).toBe('refs/heads/main');
        expect(local.revparseSingle(`${head}^`)).toBe(fetched);
        expect(local.getCommit(head).message()).toBe('local');
        expect(await readFile(local, 'a.txt')).toBe('a\n');
      },
    },
    {
      name: 'rebase with conflict',
      remote: { 'base.txt': 'remote\n' },
      localCommit: { 'base.txt': 'local\n' },
      strategy: 'Rebase',
      status: 'Conflict',
      head: ctx => ctx.fetched,
      state: 'RebaseMerge',
      verify: async ({ local }) => {
        expect(local.index().hasConflicts()).toBe(true);
        expect(local.openRebase().len()).toBe(1);
      },
    },
  ])('$name', async ({ remote, localCommit, strategy, status, head, state, verify }, { skip }) => {
    skip(strategy == null && systemPullConfig, 'the system git config sets pull.*');
    const ctx = await setup();
    const fetched = remote ? await ctx.publish(remote, 'remote') : ctx.base;
    if (localCommit) {
      await commitFiles(ctx.local, localCommit, 'local');
    }
    const localHead = headOf(ctx.local);
    ctx.local.index();

    const result = await ctx.local.pull({ strategy, committer: sig });

    const full = { ...ctx, localHead, fetched };
    const expectedHead = head(full);
    expect(result).toEqual({
      status,
      head:
        expectedHead === 'new' ? expect.not.stringMatching(new RegExp(`^(${localHead}|${fetched})$`)) : expectedHead,
      previousHead: localHead,
      fetchHead: fetched,
      strategy: strategy ?? 'FfOnly',
    });
    expect(headOf(ctx.local)).toBe(result.head);
    expect(ctx.local.state()).toBe(state);
    await verify?.(full);
  });

  it.each<{ name: string; options: PullOptions; diverged: boolean; error: RegExp; conflicts?: string[] }>([
    { name: 'ffOnly on diverged branches', options: { strategy: 'FfOnly' }, diverged: true, error: /have diverged/ },
    {
      name: 'fast-forward over local changes',
      options: {},
      diverged: false,
      error: /local files would be overwritten/,
      conflicts: ['base.txt', 'new.txt'],
    },
    {
      name: 'merge over local changes',
      options: { strategy: 'Merge' },
      diverged: true,
      error: /cannot merge with staged changes/,
      conflicts: ['base.txt', 'new.txt', 'staged.txt'],
    },
    {
      name: 'rebase with local changes',
      options: { strategy: 'Rebase' },
      diverged: true,
      error: /uncommitted changes/,
      conflicts: ['base.txt', 'staged.txt'],
    },
  ])('throws without touching the branch: $name', async ({ options, diverged, error, conflicts }) => {
    const { local, publish } = await setup();
    await publish({ 'base.txt': 'remote\n', 'new.txt': 'remote\n' }, 'remote');
    if (diverged) {
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    }
    for (const name of ['base.txt', 'new.txt', 'staged.txt', 'untouched.txt']) {
      await fs.writeFile(path.join(local.workdir()!, name), 'uncommitted\n');
    }
    const index = local.index();
    index.addPath('staged.txt');
    index.write();
    const before = headOf(local);

    const failure = await local.pull({ ...options, committer: sig }).catch((e: unknown) => e);

    expect(failure).toMatchObject({
      message: expect.stringMatching(error),
      code: conflicts ? 'LocalChangesConflict' : 'GenericFailure',
    });
    expect(isPullConflictError(failure) ? failure.conflicts : undefined).toEqual(conflicts);

    expect(headOf(local)).toBe(before);
    expect(local.state()).toBe('Clean');
    expect(await readFile(local, 'base.txt')).toBe('uncommitted\n');
  });

  it('rejects an invalid committer even when no commit is needed', async () => {
    const { local, publish } = await setup();
    await publish({ 'base.txt': 'remote\n' }, 'remote');
    const before = headOf(local);
    const committer = { ...sig, offset: 900 };

    await expect(local.pull({ committer })).rejects.toThrow(/offset must be an integer/);

    expect(headOf(local)).toBe(before);
  });

  it.each<{
    name: string;
    stage: (local: Repository, file: (name: string) => string) => Promise<void>;
    staged: string[];
    strategies?: PullStrategy[];
  }>([
    {
      name: 'an edit whose working file was restored',
      stage: async (local, file) => {
        await fs.writeFile(file('base.txt'), 'staged\n');
        local.index().addPath('base.txt');
        await fs.writeFile(file('base.txt'), 'base\n');
      },
      staged: ['base.txt'],
    },
    {
      name: 'an edit whose working file already has the upstream content',
      stage: async (local, file) => {
        await fs.writeFile(file('base.txt'), 'staged\n');
        local.index().addPath('base.txt');
        await fs.writeFile(file('base.txt'), 'remote\n');
      },
      staged: ['base.txt'],
    },
    {
      name: 'a new file that is gone from the working tree',
      stage: async (local, file) => {
        await fs.writeFile(file('new.txt'), 'staged\n');
        local.index().addPath('new.txt');
        await fs.rm(file('new.txt'));
      },
      staged: ['new.txt'],
    },
    {
      name: 'a new file where upstream adds a directory',
      stage: async (local, file) => {
        await fs.writeFile(file('dir'), 'staged\n');
        local.index().addPath('dir');
        await fs.rm(file('dir'));
      },
      staged: ['dir'],
    },
    {
      name: 'a new file in a directory where upstream adds a file',
      stage: async (local, file) => {
        await fs.mkdir(file('new.txt'));
        await fs.writeFile(file('new.txt/staged.txt'), 'staged\n');
        local.index().addPath('new.txt/staged.txt');
        await fs.rm(file('new.txt/staged.txt'));
        await fs.rmdir(file('new.txt'));
      },
      staged: ['new.txt/staged.txt'],
    },
    {
      name: 'a deletion that keeps the working file',
      stage: async local => local.index().removePath('base.txt'),
      staged: ['base.txt'],
    },
    {
      name: 'a deletion upstream made too, of a file that is now ignored',
      stage: async (local, file) => {
        local.index().removePath('gone.txt');
        await fs.writeFile(file('.git/info/exclude'), 'gone.txt\n');
      },
      staged: ['gone.txt'],
    },
    {
      name: 'an edit upstream made too',
      stage: async (local, file) => {
        await fs.writeFile(file('base.txt'), 'remote\n');
        local.index().addPath('base.txt');
      },
      staged: ['base.txt'],
      strategies: ['Merge'],
    },
    {
      name: 'a new file marked as assume-unchanged that is gone from the working tree',
      stage: async (local, file) => {
        await fs.writeFile(file('new.txt'), 'staged\n');
        const index = local.index();
        index.addPath('new.txt');
        index.write();
        await assumeUnchanged(local, 'new.txt');
        await fs.rm(file('new.txt'));
      },
      staged: ['new.txt'],
      strategies: ['FfOnly', 'Merge', 'Rebase'],
    },
  ])('refuses to drop a staged change: $name', async ({ stage, staged, strategies = ['FfOnly', 'Merge'] }) => {
    for (const strategy of strategies) {
      const { author, local, publish } = await setup();
      await publish({ 'gone.txt': 'gone\n' }, 'add gone.txt');
      await local.pull({ strategy: 'FfOnly' });
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      await fs.mkdir(path.join(author.workdir()!, 'dir'));
      author.index().removePath('gone.txt');
      await publish({ 'base.txt': 'remote\n', 'new.txt': 'remote\n', 'dir/file.txt': 'remote\n' }, 'remote');
      await stage(local, name => path.join(local.workdir()!, name));
      local.index().write();
      const before = contents(local);

      await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(
        strategy === 'Rebase' ? /index has uncommitted changes/ : new RegExp(`staged .*: ${staged.join(', ')}$`)
      );

      expect(contents(local)).toEqual(before);
    }
  });

  it('fast-forwards over staged changes that are unrelated or already equal to upstream', async () => {
    const { local, publish } = await setup();
    const fetched = await publish({ 'base.txt': 'remote\n' }, 'remote');
    await fs.writeFile(path.join(local.workdir()!, 'base.txt'), 'remote\n');
    await fs.writeFile(path.join(local.workdir()!, 'other.txt'), 'staged\n');
    local.index().addPath('base.txt');
    local.index().addPath('other.txt');
    local.index().write();

    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });

    expect(local.index().getByPath('other.txt')).not.toBeNull();
    expect(await readFile(local, 'other.txt')).toBe('staged\n');
  });

  it.each<{ name: string; change: (index: Index) => void; isKept: (index: Index) => boolean }>([
    {
      name: 'an entry',
      change: index => index.addPath('unsaved.txt'),
      isKept: index => index.getByPath('unsaved.txt') !== null,
    },
    { name: 'the version', change: index => index.setVersion(4), isKept: index => index.version() === 4 },
  ])('refuses to start when a change of $name in the index was not written', async ({ change, isKept }) => {
    const { local, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    const tracking = local.getReference('refs/remotes/origin/main').target();
    await fs.writeFile(path.join(local.workdir()!, 'unsaved.txt'), 'unsaved\n');
    change(local.index());

    await expect(local.pull({ strategy: 'FfOnly' })).rejects.toThrow(/index has unsaved changes/);

    expect(local.getReference('refs/remotes/origin/main').target()).toBe(tracking);
    expect(isKept(local.index())).toBe(true);
    local.index().write();
    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });
    expect(isKept(local.index())).toBe(true);
  });

  it.each<PullStrategy>([
    'FfOnly',
    'Merge',
    'Rebase',
  ])('changes nothing with %s while the index is locked', async strategy => {
    const { local, localPath, publish } = await setup();
    if (strategy !== 'FfOnly') {
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    }
    await publish({ 'base.txt': 'remote\n' }, 'remote');
    const before = contents(local);
    const lock = path.join(localPath, '.git', 'index.lock');
    await fs.writeFile(lock, '');

    await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(/the index is locked/);

    expect(contents(local)).toEqual(before);
    await fs.rm(lock);
    await local.pull({ strategy, committer: sig });
    expect(await readFile(local, 'base.txt')).toBe('remote\n');
  });

  it.each<[string, (repo: Repository) => void]>([
    ['addPath() failed', repo => expect(() => repo.index().addPath('missing.txt')).toThrow()],
    ['addAll() changed nothing', repo => repo.index().addAll(['base.txt'])],
    ['Submodule.addToIndex(true) wrote the index', repo => repo.getSubmodule('sub').addToIndex(true)],
  ])('pulls over index changes of another process after %s', async (_, run) => {
    const { local, localPath, publish } = await setup();
    const submodule = await initRepository(path.join(localPath, 'sub'));
    await commitFiles(submodule, { 's.txt': 's\n' }, 'sub', { parents: [], updateRef: 'HEAD' });
    await fs.writeFile(path.join(localPath, '.gitmodules'), '[submodule "sub"]\n\tpath = sub\n\turl = ../sub\n');
    local.index().addPath('.gitmodules');
    local.index().addPath('sub');
    local.index().write();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    run(local);

    const other = (await openRepository(localPath)).index();
    await fs.writeFile(path.join(localPath, 'other.txt'), 'other\n');
    other.addPath('other.txt');
    other.write();

    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });
    expect(local.index().getByPath('other.txt')).not.toBeNull();
  });

  it('never discards unsaved index changes when the index file has no checksum', async () => {
    const { localPath, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    const indexPath = path.join(localPath, '.git', 'index');
    const written = await fs.readFile(indexPath);
    await fs.writeFile(indexPath, written.fill(0, written.length - 20));
    const local = await openRepository(localPath);
    await fs.writeFile(path.join(localPath, 'unsaved.txt'), 'unsaved\n');
    local.index().addPath('unsaved.txt');

    await expect(local.pull({ strategy: 'FfOnly' })).rejects.toThrow(/index has unsaved changes/);

    expect(local.index().getByPath('unsaved.txt')).not.toBeNull();
    local.index().read(true);
    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });
  });

  it.each([true, false])('pulls names that sort differently by case with core.ignorecase=%s', async ignorecase => {
    const { author, local, localPath, publish } = await setup();
    await publish({ 'README.md': 'r\n', 'app.ts': 'a\n' }, 'mixed case');
    await local.pull({ strategy: 'FfOnly' });
    author.index().removePath('README.md');
    const fetched = await publish({ 'Zoo.ts': 'z\n', 'app.ts': 'b\n' }, 'remote');
    local.config().setBool('core.ignorecase', ignorecase);
    const reopened = await openRepository(localPath);

    await expect(reopened.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });
  });

  it.each<{
    name: string;
    publishRemote: (ctx: Awaited<ReturnType<typeof setup>>) => Promise<unknown>;
    stage: (index: Index, file: (name: string) => string) => Promise<void>;
    staged: string;
  }>([
    {
      name: 'a new file that upstream adds too',
      publishRemote: ({ publish }) => publish({ 'Draft.txt': 'remote\n' }, 'remote'),
      stage: async (index, file) => {
        await fs.writeFile(file('draft.txt'), 'staged\n');
        index.addPath('draft.txt');
        await fs.rm(file('draft.txt'));
      },
      staged: 'draft.txt',
    },
    {
      name: 'a deletion upstream made too, of a file that was kept',
      publishRemote: async ({ author, local, publish }) => {
        await publish({ 'Config.txt': 'config\n' }, 'add Config.txt');
        await local.pull({ strategy: 'FfOnly' });
        author.index().removePath('Config.txt');
        await publish({}, 'remove Config.txt');
      },
      stage: async (index, file) => {
        index.removePath('Config.txt');
        await fs.rename(file('Config.txt'), file('config.txt'));
      },
      staged: 'Config.txt',
    },
    {
      name: 'a deletion upstream made too, of a file that was kept in a nested repository',
      publishRemote: async ({ author, local, publish }) => {
        await fs.mkdir(path.join(author.workdir()!, 'vendor'));
        await publish({ 'vendor/config': 'config\n' }, 'add vendor/config');
        await local.pull({ strategy: 'FfOnly' });
        author.index().removePath('vendor/config');
        await publish({}, 'remove vendor/config');
      },
      stage: async (index, file) => {
        index.removePath('vendor/config');
        await initRepository(file('vendor'));
      },
      staged: 'vendor/config',
    },
  ])('refuses to drop a staged change with core.ignorecase: $name', async ({ publishRemote, stage, staged }) => {
    const ctx = await setup();
    await publishRemote(ctx);
    ctx.local.config().setBool('core.ignorecase', true);
    const reopened = await openRepository(ctx.localPath);
    await stage(reopened.index(), name => path.join(ctx.localPath, name));
    reopened.index().write();
    const before = contents(reopened);

    await expect(reopened.pull({ strategy: 'FfOnly' })).rejects.toThrow(new RegExp(`staged .*: ${staged}$`));

    expect(contents(reopened)).toEqual(before);
  });

  it.each<{
    name: string;
    tracked: string;
    remove: string[];
    add: Record<string, string>;
    change: (file: (name: string) => string) => Promise<void>;
    kept: string;
    strategies: PullStrategy[];
  }>([
    {
      name: 'an untracked file in a directory that replaced a file',
      tracked: 'entry',
      remove: ['entry'],
      add: { 'entry/remote.txt': 'remote\n' },
      change: async file => {
        await fs.rm(file('entry'));
        await fs.mkdir(file('entry'));
        await fs.writeFile(file('entry/local.txt'), 'local\n');
      },
      kept: 'entry/local.txt',
      strategies: ['FfOnly', 'Merge'],
    },
    {
      name: 'an untracked file in a directory that upstream replaces with a file',
      tracked: 'entry/tracked.txt',
      remove: ['entry/tracked.txt'],
      add: { entry: 'remote\n' },
      change: file => fs.writeFile(file('entry/local.txt'), 'local\n'),
      kept: 'entry/local.txt',
      strategies: ['FfOnly', 'Merge', 'Rebase'],
    },
    {
      name: 'an ignored file in a directory that upstream replaces with a file',
      tracked: 'entry/tracked.txt',
      remove: ['entry/tracked.txt'],
      add: { entry: 'remote\n' },
      change: async file => {
        await fs.writeFile(file('.git/info/exclude'), 'local.txt\n');
        await fs.writeFile(file('entry/local.txt'), 'local\n');
      },
      kept: 'entry/local.txt',
      strategies: ['FfOnly', 'Merge', 'Rebase'],
    },
    {
      name: 'a file that replaced a directory',
      tracked: 'entry/tracked.txt',
      remove: [],
      add: { 'entry/remote.txt': 'remote\n' },
      change: async file => {
        await fs.rm(file('entry'), { recursive: true });
        await fs.writeFile(file('entry'), 'local\n');
      },
      kept: 'entry',
      strategies: ['FfOnly', 'Merge'],
    },
    {
      name: 'a separate repository in a directory that upstream replaces with a file',
      tracked: 'entry/tracked.txt',
      remove: ['entry/tracked.txt'],
      add: { entry: 'remote\n' },
      change: async file => {
        await initRepository(file('entry'));
      },
      kept: 'entry/.git',
      strategies: ['FfOnly', 'Merge', 'Rebase'],
    },
    {
      name: 'an empty directory in a directory that upstream replaces with a file',
      tracked: 'entry/tracked.txt',
      remove: ['entry/tracked.txt'],
      add: { entry: 'remote\n' },
      change: file => fs.mkdir(file('entry/cache')),
      kept: 'entry/cache',
      strategies: ['FfOnly', 'Merge', 'Rebase'],
    },
  ])('refuses to delete $name', async ({ tracked, remove, add, change, kept, strategies }) => {
    for (const strategy of strategies) {
      const { author, local, publish } = await setup();
      const authorFile = (name: string) => path.join(author.workdir()!, name);
      await fs.mkdir(path.dirname(authorFile(tracked)), { recursive: true });
      await publish({ [tracked]: 'tracked\n' }, 'tracked');
      await local.pull({ strategy: 'FfOnly' });
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      for (const name of remove) {
        author.index().removePath(name);
        await fs.rm(authorFile('entry'), { recursive: true });
      }
      for (const name of Object.keys(add)) {
        await fs.mkdir(path.dirname(authorFile(name)), { recursive: true });
      }
      await publish(add, 'remote');
      await change(name => path.join(local.workdir()!, name));
      const before = contents(local);

      await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(
        new RegExp(`local files would be overwritten.*: ${kept}$`)
      );

      expect(contents(local)).toEqual(before);
    }
  });

  it.each<PullStrategy>([
    'Merge',
    'Rebase',
  ])('refuses to overwrite the edited copy of a file that a local commit stopped tracking with %s', async strategy => {
    const { author, local, localPath, publish } = await setup();
    await fs.mkdir(path.join(author.workdir()!, 'config'));
    await publish({ 'config/local.json': 'base\n' }, 'config');
    await local.pull({ strategy: 'FfOnly' });
    local.index().removePath('config/local.json');
    await commitFiles(local, {}, 'stop tracking');
    await fs.writeFile(path.join(localPath, 'config/local.json'), 'local\n');
    await publish({ 'config/local.json': 'remote\n' }, 'remote');
    const before = contents(local);

    await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(
      /local files would be overwritten.*: config\/local\.json$/
    );

    expect(contents(local)).toEqual(before);
    expect(local.state()).toBe('Clean');
  });

  it.each<PullStrategy>([
    'FfOnly',
    'Merge',
    'Rebase',
  ])('replaces an ignored file that upstream adds with %s, as git does', async strategy => {
    const { author, local, localPath, publish } = await setup();
    if (strategy !== 'FfOnly') {
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    }
    await fs.mkdir(path.join(author.workdir()!, 'config'));
    await publish({ 'config/local.json': 'remote\n' }, 'remote');
    await fs.writeFile(path.join(localPath, '.git/info/exclude'), 'config/\n');
    await fs.mkdir(path.join(localPath, 'config'));
    await fs.writeFile(path.join(localPath, 'config/local.json'), 'local\n');

    await local.pull({ strategy, committer: sig });

    expect(await readFile(local, 'config/local.json')).toBe('remote\n');
  });

  // Creating a symbolic link needs extra rights on Windows.
  it.skipIf(process.platform === 'win32')('does not write through an ignored symbolic link', async () => {
    const { local, localPath, publish } = await setup();
    local.config().setBool('core.ignorecase', false);
    await publish({ 'local.json': 'remote\n' }, 'remote');
    const linked = path.join(await makeTmpDir('linked'), 'personal.json');
    await fs.writeFile(linked, 'personal\n');
    await fs.writeFile(path.join(localPath, '.git/info/exclude'), 'local.json\n');
    await fs.symlink(linked, path.join(localPath, 'local.json'));

    await expect(local.pull({ strategy: 'FfOnly' })).rejects.toThrow(
      /local files would be overwritten.*: local\.json$/
    );

    expect(await fs.readFile(linked, 'utf8')).toBe('personal\n');
  });

  it('replaces a directory that has directories with a file', async () => {
    const { author, local, publish } = await setup();
    const entry = path.join(author.workdir()!, 'entry');
    await fs.mkdir(path.join(entry, 'nested'), { recursive: true });
    await publish({ 'entry/nested/tracked.txt': 'tracked\n' }, 'tracked');
    await local.pull({ strategy: 'FfOnly' });
    author.index().removePath('entry/nested/tracked.txt');
    await fs.rm(entry, { recursive: true });
    await publish({ entry: 'remote\n' }, 'remote');

    await local.pull({ strategy: 'FfOnly' });

    expect(await readFile(local, 'entry')).toBe('remote\n');
  });

  it('removes a tracked file from a directory and keeps an empty directory next to it', async () => {
    const { author, local, localPath, publish } = await setup();
    await fs.mkdir(path.join(author.workdir()!, 'entry'));
    await publish({ 'entry/tracked.txt': 'tracked\n' }, 'tracked');
    await local.pull({ strategy: 'FfOnly' });
    author.index().removePath('entry/tracked.txt');
    const fetched = await publish({}, 'remove');
    await fs.mkdir(path.join(localPath, 'entry/cache'));

    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });

    expect(await fs.readdir(path.join(localPath, 'entry'))).toEqual(['cache']);
    expect(local.index().getByPath('entry/tracked.txt')).toBeNull();
  });

  it.each<{
    name: string;
    localFiles: Record<string, string>;
    remoteFiles: Record<string, string>;
    untracked?: boolean;
    renamed?: boolean;
    refused: boolean;
  }>([
    {
      name: 'Gemfile is the new name of the file with the conflict',
      localFiles: { Gemfile: `${lines}local\n` },
      remoteFiles: { 'old.txt': `${lines}remote\n` },
      renamed: true,
      refused: true,
    },
    {
      name: 'the lock file did not change',
      localFiles: { Gemfile: 'local\n' },
      remoteFiles: { Gemfile: 'remote\n' },
      refused: true,
    },
    {
      name: 'the lock file is untracked',
      localFiles: { Gemfile: 'local\n' },
      remoteFiles: { Gemfile: 'remote\n' },
      untracked: true,
      refused: true,
    },
    {
      name: 'the lock file changed upstream',
      localFiles: { Gemfile: 'local\n' },
      remoteFiles: { Gemfile: 'remote\n', 'Gemfile.lock': 'remote lock\n' },
      refused: true,
    },
    {
      name: 'the lock file has a conflict too',
      localFiles: { Gemfile: 'local\n', 'Gemfile.lock': 'local lock\n' },
      remoteFiles: { Gemfile: 'remote\n', 'Gemfile.lock': 'remote lock\n' },
      refused: false,
    },
    {
      name: 'only another file has a conflict',
      localFiles: { 'base.txt': 'local\n' },
      remoteFiles: { Gemfile: 'remote\n', 'base.txt': 'remote\n' },
      refused: false,
    },
  ])('does not stop halfway at a conflict in Gemfile next to Gemfile.lock: $name', async testCase => {
    const { localFiles, remoteFiles, untracked, renamed, refused } = testCase;
    for (const strategy of ['Merge', 'Rebase'] as const) {
      const { local, localPath, publish } = await setup();
      const baseFiles: Record<string, string> = renamed ? { 'old.txt': `${lines}base\n` } : { Gemfile: 'base\n' };
      await publish({ ...baseFiles, ...(untracked ? {} : { 'Gemfile.lock': 'base lock\n' }) }, 'Gemfile');
      await local.pull({ strategy: 'FfOnly' });
      await publish({ 'a.txt': 'a\n', ...remoteFiles }, 'remote');
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      if (renamed) {
        local.index().removePath('old.txt');
        await fs.rm(path.join(localPath, 'old.txt'));
      }
      await commitFiles(local, localFiles, 'local Gemfile');
      if (untracked) {
        await fs.writeFile(path.join(localPath, 'Gemfile.lock'), 'untracked lock\n');
      }
      const before = contents(local);

      const pulled = local.pull({ strategy, committer: sig });

      if (refused) {
        await expect(pulled).rejects.toThrow(/cannot write the conflicts in these files: Gemfile;.*: Gemfile\.lock;/);
        expect(contents(local)).toEqual(before);
        expect(local.state()).toBe('Clean');
      } else {
        await expect(pulled).resolves.toMatchObject({ status: 'Conflict' });
        expect(local.index().hasConflicts()).toBe(true);
      }
    }
  });

  it('deletes a read-only file that upstream deleted, as git does', { skip: !hasGit }, async () => {
    const { author, local: cloned, localPath, publish } = await setup();
    cloned.config().setBool('core.ignorecase', false);
    const local = await openRepository(localPath);
    author.index().removePath('base.txt');
    await publish({ 'a.txt': 'a\n' }, 'remote');
    await fs.chmod(path.join(localPath, 'base.txt'), 0o444);
    const expected = contents(await pullWithGit(local, '--ff-only'));

    await local.pull({ strategy: 'FfOnly' });

    expect(contents(local)).toEqual(expected);
    expect(await readFile(local, 'base.txt')).toBeNull();
  });

  // File modes do not stop root, and Windows has no such modes.
  describe.skipIf(isTarget('win32') || process.getuid?.() === 0)('with files that cannot be written', () => {
    it.each<PullStrategy>([
      'FfOnly',
      'Merge',
      'Rebase',
    ])('refuses to update a read-only file in place with %s', async strategy => {
      const { local: cloned, localPath, publish } = await setup();
      cloned.config().setBool('core.ignorecase', false);
      const local = await openRepository(localPath);
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      await publish({ 'a.txt': 'a\n', 'base.txt': 'remote\n' }, 'remote');
      await fs.chmod(path.join(localPath, 'base.txt'), 0o444);
      const before = contents(local);

      await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(/read-only.*: base\.txt$/);

      expect(contents(local)).toEqual(before);
    });

    it.each<PullStrategy>([
      'FfOnly',
      'Merge',
      'Rebase',
    ])('updates a read-only file whose executable bit changes with %s', async strategy => {
      const { author, local: cloned, localPath, publish } = await setup();
      cloned.config().setBool('core.ignorecase', false);
      const local = await openRepository(localPath);
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      await fs.chmod(path.join(author.workdir()!, 'base.txt'), 0o755);
      await publish({ 'base.txt': 'remote\n' }, 'remote');
      await fs.chmod(path.join(localPath, 'base.txt'), 0o444);

      await local.pull({ strategy, committer: sig });

      expect(await readFile(local, 'base.txt')).toBe('remote\n');
    });

    it.each<PullStrategy>([
      'FfOnly',
      'Merge',
      'Rebase',
    ])('names the files that a failed checkout has changed with %s', async strategy => {
      const { author, local, localPath, publish } = await setup();
      await fs.mkdir(path.join(author.workdir()!, 'dir'));
      await publish({ 'dir/tracked.txt': 'tracked\n' }, 'dir');
      await local.pull({ strategy: 'FfOnly' });
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      await publish({ 'base.txt': 'remote\n', 'dir/new.txt': 'new\n', 'z.txt': 'z\n' }, 'remote');
      const dir = path.join(localPath, 'dir');
      await fs.chmod(dir, 0o555);

      const pulled = local.pull({ strategy, committer: sig });

      await expect(pulled.finally(() => fs.chmod(dir, 0o755))).rejects.toThrow(
        /HEAD was not moved, but the index and these files may have been changed: base\.txt/
      );
      expect(await readFile(local, 'base.txt')).toBe('remote\n');
    });
  });

  // File modes do not stop root, and Windows has no mode that stops the owner from reading.
  it.skipIf(isTarget('win32') || process.getuid?.() === 0)(
    'refuses to delete a changed file that it cannot read',
    async () => {
      const { author, local, localPath, publish } = await setup();
      author.index().removePath('base.txt');
      await publish({ 'a.txt': 'a\n' }, 'remote');
      const file = path.join(localPath, 'base.txt');
      await fs.writeFile(file, 'local\n');
      const before = contents(local);
      await fs.chmod(file, 0o000);

      await expect(local.pull({ strategy: 'FfOnly' })).rejects.toThrow(/cannot be read.*: base\.txt$/);

      await fs.chmod(file, 0o644);
      expect(contents(local)).toEqual(before);
    }
  );

  it.each<{ name: string; add: Record<string, string>; ignorecase?: boolean }>([
    { name: 'removes it', add: { 'a.txt': 'a\n' } },
    { name: 'replaces it with a file', add: { sub: 'remote\n' } },
    { name: 'replaces it with a directory', add: { 'sub/remote.txt': 'remote\n' } },
    {
      name: 'replaces it with a directory whose name differs in case',
      add: { 'SUB/remote.txt': 'remote\n' },
      ignorecase: true,
    },
  ])('refuses to delete a submodule that is checked out when upstream $name', async ({ add, ignorecase }) => {
    for (const strategy of ['FfOnly', 'Merge', 'Rebase'] as const) {
      const { author, local: cloned, localPath, publish } = await setup();
      if (ignorecase) {
        cloned.config().setBool('core.ignorecase', true);
      }
      const local = await openRepository(localPath);
      const authorSubmodule = path.join(author.workdir()!, 'sub');
      const submodule = await initRepository(authorSubmodule, { initialHead: 'main' });
      await commitFiles(submodule, { 's.txt': 's\n' }, 'submodule', { parents: [], updateRef: 'HEAD' });
      author.index().addPath('sub');
      await publish({}, 'add submodule');
      await local.pull({ strategy: 'FfOnly' });
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      await cloneRepository(authorSubmodule, path.join(local.workdir()!, 'sub'));
      author.index().removePath('sub');
      await fs.rm(authorSubmodule, { recursive: true, force: true });
      for (const name of Object.keys(add)) {
        await fs.mkdir(path.dirname(path.join(author.workdir()!, name)), { recursive: true });
      }
      await publish(add, 'remote');
      const before = contents(local);

      await expect(local.pull({ strategy, committer: sig })).rejects.toThrow(
        /local files would be overwritten.*: sub$/
      );

      expect(contents(local)).toEqual(before);
    }
  });

  it('pulls when another handle has written the index', async () => {
    const { local, localPath, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    local.index();
    await fs.writeFile(path.join(localPath, 'other.txt'), 'staged\n');
    const index = (await openRepository(localPath)).index();
    index.addPath('other.txt');
    index.write();

    await expect(local.pull({ strategy: 'FfOnly' })).resolves.toMatchObject({ head: fetched });

    expect(local.index().getByPath('other.txt')).not.toBeNull();
  });

  it.each<{
    name: string;
    change: (other: Repository) => void;
    strategies: PullStrategy[];
    upToDate?: boolean;
    error: RegExp;
  }>([
    {
      name: 'another branch is checked out',
      change: other => other.setHead('refs/heads/other'),
      strategies: ['FfOnly', 'Merge', 'Rebase'],
      error: /HEAD or 'refs\/heads\/main' was changed while fetching/,
    },
    {
      name: 'HEAD is detached',
      change: other => other.setHeadDetached(other.getCommit(headOf(other))),
      strategies: ['FfOnly', 'Merge', 'Rebase'],
      error: /HEAD or 'refs\/heads\/main' was changed while fetching/,
    },
    {
      name: 'the branch gets a commit',
      change: other => {
        const head = other.getCommit(headOf(other));
        other.commit(head.tree(), 'during fetch', {
          updateRef: 'HEAD',
          parents: [head.id()],
          author: sig,
          committer: sig,
        });
      },
      strategies: ['FfOnly', 'Merge', 'Rebase'],
      error: /HEAD or 'refs\/heads\/main' was changed while fetching/,
    },
    {
      name: 'a merge is started',
      change: other => writeFileSync(path.join(other.path(), 'MERGE_HEAD'), `${headOf(other)}\n`),
      strategies: ['FfOnly', 'Merge', 'Rebase'],
      error: /another operation is in progress/,
    },
    {
      name: 'sparse checkout is set',
      change: other => other.sparseCheckoutSet([]),
      strategies: ['FfOnly', 'Merge', 'Rebase'],
      error: /pull is not supported in a sparse checkout/,
    },
    {
      name: 'a change is staged',
      change: other => {
        const index = other.index();
        index.removePath('base.txt');
        index.write();
      },
      strategies: ['FfOnly', 'Merge'],
      error: /staged .*: base\.txt$/,
    },
    {
      name: 'a file is edited',
      change: other => writeFileSync(path.join(other.workdir()!, 'base.txt'), 'edited\n'),
      strategies: ['Rebase'],
      error: /uncommitted changes/,
    },
    {
      name: 'another branch is checked out and there is nothing to integrate',
      change: other => other.setHead('refs/heads/other'),
      strategies: ['Merge'],
      upToDate: true,
      error: /HEAD or 'refs\/heads\/main' was changed while fetching/,
    },
  ])('integrates nothing if this happens during the fetch: $name', async ({ change, strategies, upToDate, error }) => {
    for (const strategy of strategies) {
      const { local, localPath, publish } = await setup();
      await publish({ 'base.txt': 'remote\n' }, 'remote');
      const base = headOf(local);
      local.createBranch('other', local.getCommit(base));
      if (upToDate) {
        await local.pull({ strategy: 'FfOnly' });
        await fs.writeFile(path.join(local.path(), 'refs/remotes/origin/main'), `${base}\n`);
      }
      if (strategy !== 'FfOnly') {
        await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      }
      const other = await openRepository(localPath);
      let changed: ReturnType<typeof contents> | undefined;
      const updateTips = vi.fn(() => {
        change(other);
        changed = contents(other);
      });

      await expect(local.pull({ strategy, committer: sig, fetch: { callbacks: { updateTips } } })).rejects.toThrow(
        error
      );

      expect(updateTips).toHaveBeenCalledOnce();
      expect(contents(await openRepository(localPath))).toEqual(changed);
    }
  });

  it.for<{ name: string; skip?: boolean; prepare: () => Promise<Repository>; error: RegExp }>([
    {
      name: 'unrelated histories',
      prepare: async () => {
        const { local, publish } = await setup();
        await publish({ 'a.txt': 'a\n' }, 'remote');
        const root = local.commit(local.getCommit(headOf(local)).tree(), 'root', { author: sig, committer: sig });
        local.setHeadDetached(local.getCommit(root));
        local.createBranch('main', local.getCommit(root), { force: true });
        local.setHead('refs/heads/main');
        return local;
      },
      error: /refusing to merge unrelated histories/,
    },
    {
      name: 'a common ancestor hidden by a shallow history',
      skip: !hasGit,
      prepare: async () => {
        const ctx = await setup();
        await ctx.publish({ 'a.txt': 'a\n' }, 'tip');
        const server = await createGitHttpServer(path.dirname(ctx.remotePath), {
          username: 'alice',
          password: 'secret',
        });
        const url = `${server.url.replace('//', '//alice:secret@')}/${path.basename(ctx.remotePath)}`;
        const shallow = await cloneRepository(url, await makeTmpDir('pull-shallow'), { fetch: { depth: 1 } });
        const rewritten = await commitFiles(ctx.author, { 'b.txt': 'b\n' }, 'rewritten', { parents: [ctx.base] });
        await forcePushCommit(ctx.author, rewritten);
        return shallow;
      },
      error: /the repository is shallow/,
    },
  ])('refuses to merge $name', async ({ skip, prepare, error }, ctx) => {
    ctx.skip(skip === true, 'needs git http-backend');
    const local = await prepare();
    const before = contents(local);

    await expect(local.pull({ strategy: 'Merge', committer: sig })).rejects.toThrow(error);

    expect(local.state()).toBe('Clean');
    expect(contents(local)).toEqual(before);
  });

  it.each<{ name: string; options: RepositoryOpenOptions; error: RegExp }>([
    { name: '`bare`', options: { bare: true }, error: /cannot pull into a bare repository/ },
    { name: '`fromEnv`', options: { fromEnv: true }, error: /opened with `fromEnv` is not supported/ },
  ])('refuses a handle opened with $name before fetching', async ({ options, error }) => {
    const { local, localPath, publish } = await setup();
    await publish({ 'base.txt': 'remote\n' }, 'remote');
    const tracking = local.getReference('refs/remotes/origin/main').target();
    const repo = await openRepository(path.join(localPath, '.git'), options);

    await expect(repo.pull({ strategy: 'FfOnly' })).rejects.toThrow(error);

    expect(local.getReference('refs/remotes/origin/main').target()).toBe(tracking);
    expect(await readFile(local, 'base.txt')).toBe('base\n');
  });

  it.each<{ name: string; prepare?: (local: Repository) => void; options?: PullOptions; code?: string; error: RegExp }>(
    [
      {
        name: 'no upstream',
        prepare: local => {
          local.createBranch('feature', local.getCommit(headOf(local)));
          local.setHead('refs/heads/feature');
        },
        error: /no tracking information for the current branch 'feature'/,
      },
      {
        name: 'detached HEAD without remote and branch',
        prepare: local => local.setHeadDetached(local.getCommit(headOf(local))),
        options: { remote: 'origin' },
        error: /HEAD is detached/,
      },
      {
        name: 'branch with a refspec',
        options: { remote: 'origin', branch: 'main:other' },
        code: 'InvalidArg',
        error: /not a valid branch/,
      },
      {
        name: 'branch with a glob',
        options: { remote: 'origin', branch: 'refs/heads/*' },
        code: 'InvalidArg',
        error: /not a valid branch/,
      },
      {
        name: 'branch with a NUL byte',
        options: { remote: 'origin', branch: 'main\0' },
        code: 'InvalidArg',
        error: /not a valid branch/,
      },
      { name: 'invalid remote', options: { remote: 'bad name' }, code: 'InvalidArg', error: /not a valid remote/ },
      {
        name: 'remote with a NUL byte',
        options: { remote: 'origin\0', branch: 'main' },
        code: 'InvalidArg',
        error: /not a valid remote/,
      },
      {
        name: 'a remote that is not the configured one, without branch',
        prepare: local => local.createRemote('mirror', local.getRemote('origin').url()),
        options: { remote: 'mirror' },
        error: /'mirror' is not the configured remote of 'main'; pass `branch`/,
      },
      {
        name: 'HEAD on something that is not a branch',
        prepare: local => writeFileSync(path.join(local.path(), 'HEAD'), 'ref: refs/remotes/origin/main\n'),
        options: { remote: 'origin', branch: 'main' },
        error: /'refs\/remotes\/origin\/main', which is not a branch/,
      },
      {
        name: 'pull.ff=sometimes',
        prepare: local => local.config().setString('pull.ff', 'sometimes'),
        error: /invalid value for `pull.ff`: 'sometimes'/,
      },
      {
        name: 'pull.rebase=sometimes',
        prepare: local => local.config().setString('pull.rebase', 'sometimes'),
        error: /invalid value for `pull.rebase`: 'sometimes'/,
      },
      {
        name: 'pull.rebase=merges',
        prepare: local => local.config().setString('pull.rebase', 'merges'),
        error: /`pull.rebase=merges` is not supported/,
      },
      {
        name: 'branch.main.rebase=interactive',
        prepare: local => local.config().setString('branch.main.rebase', 'interactive'),
        error: /`branch.main.rebase=interactive` is not supported/,
      },
      {
        name: 'failOnConflict',
        options: { strategy: 'Merge', mergeOptions: { failOnConflict: true } },
        code: 'InvalidArg',
        error: /failOnConflict/,
      },
    ]
  )('rejects before fetching: $name', async ({ prepare, options, code = 'GenericFailure', error }) => {
    const { local, publish } = await setup();
    await publish({ 'a.txt': 'a\n' }, 'remote');
    const tracking = local.getReference('refs/remotes/origin/main').target();
    prepare?.(local);

    await expect(local.pull(options)).rejects.toMatchObject({ code, message: expect.stringMatching(error) });

    expect(local.getReference('refs/remotes/origin/main').target()).toBe(tracking);
  });

  it.each([
    { name: 'as upstream', staged: { 'new.txt': 'same\n' } },
    { name: 'as upstream and others not', staged: { 'new.txt': 'same\n', 'other.txt': 'local\n' } },
  ])('names the staged new files that a fast-forward cannot check out over: some $name', async ({ staged }) => {
    const { local, publish } = await setup();
    await publish({ 'new.txt': 'same\n', 'other.txt': 'remote\n' }, 'remote');
    const index = local.index();
    for (const [file, content] of Object.entries(staged)) {
      await fs.writeFile(path.join(local.workdir()!, file), content);
      index.addPath(file);
    }
    index.write();

    await expect(local.pull()).rejects.toMatchObject({
      code: 'LocalChangesConflict',
      conflicts: Object.keys(staged),
    });
  });

  it.each(['Merge', 'Rebase'] as const)('names the files still in conflict after a pull with %s', async strategy => {
    const { local, publish } = await setup();
    await publish({ 'base.txt': 'remote\n', 'new.txt': 'remote\n' }, 'remote');
    await commitFiles(local, { 'base.txt': 'local\n', 'new.txt': 'local\n' }, 'local');
    await local.pull({ strategy, committer: sig });

    await expect(local.pull()).rejects.toSatisfy(
      e => isPullConflictError(e) && e.code === 'IndexConflict' && e.conflicts.join() === 'base.txt,new.txt'
    );
  });

  it.for<{ name: string; config: Record<string, string>; strategy?: PullStrategy; expected: PullStrategy | Error }>([
    { name: 'no config', config: {}, expected: new Error('have diverged') },
    { name: 'pull.rebase=true', config: { 'pull.rebase': 'true' }, expected: 'Rebase' },
    { name: 'pull.rebase=false', config: { 'pull.rebase': 'false' }, expected: 'Merge' },
    { name: 'pull.ff=true', config: { 'pull.ff': 'true' }, expected: 'Merge' },
    {
      name: 'pull.ff=only wins over pull.rebase',
      config: { 'pull.ff': 'only', 'pull.rebase': 'true' },
      expected: new Error('have diverged'),
    },
    {
      name: 'branch.main.rebase wins over pull.rebase (false)',
      config: { 'pull.rebase': 'true', 'branch.main.rebase': 'false' },
      expected: 'Merge',
    },
    {
      name: 'branch.main.rebase wins over pull.rebase (true)',
      config: { 'pull.rebase': 'false', 'branch.main.rebase': 'true' },
      expected: 'Rebase',
    },
    {
      name: 'explicit strategy wins over config',
      config: { 'pull.ff': 'only', 'pull.rebase': 'true' },
      strategy: 'Merge',
      expected: 'Merge',
    },
  ])('picks the strategy from config: $name', async ({ config, strategy, expected }, { skip }) => {
    skip(Object.keys(config).length === 0 && systemPullConfig, 'the system git config sets pull.*');
    const { local, publish } = await setup();
    await publish({ 'a.txt': 'a\n' }, 'remote');
    await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    const cfg = local.config();
    for (const [key, value] of Object.entries(config)) {
      cfg.setString(key, value);
    }

    const pulling = local.pull({ strategy, committer: sig });

    if (expected instanceof Error) {
      await expect(pulling).rejects.toThrow(expected.message);
      return;
    }
    await expect(pulling).resolves.toMatchObject({ strategy: expected, status: expected });
  });

  it.skipIf(!hasGit)('leaves the credentials of the remote URL out of the merge message', async () => {
    const { remotePath, local, publish } = await setup();
    const server = await createGitHttpServer(path.dirname(remotePath), { username: 'alice', password: 'secret' });
    const url = `${server.url}/${path.basename(remotePath)}`;
    local.config().setString('remote.origin.url', url.replace('http://', 'http://alice:secret@'));
    await publish({ 'a.txt': 'a\n' }, 'remote');
    await commitFiles(local, { 'l.txt': 'l\n' }, 'local');

    const { status, head } = await local.pull({ strategy: 'Merge', committer: sig });

    expect(status).toBe('Merge');
    expect(local.getCommit(head).message()).toBe(`Merge branch 'main' of ${url}\n`);
  });

  it('creates a merge commit for a fast-forward when pull.ff=false', async () => {
    const { local, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    const before = headOf(local);
    local.config().setString('pull.ff', 'false');

    const result = await local.pull({ committer: sig });

    expect(result).toMatchObject({ status: 'Merge', strategy: 'Merge', previousHead: before, fetchHead: fetched });
    expect(local.revparseSingle(`${result.head}^1`)).toBe(before);
    expect(local.revparseSingle(`${result.head}^2`)).toBe(fetched);
  });

  it.skipIf(systemPullConfig)('creates an unborn branch', async () => {
    const { remotePath, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    const local = await initRepository(await makeTmpDir('pull-unborn'), { initialHead: 'main' });
    local.createRemote('origin', remotePath);

    const result = await local.pull({ remote: 'origin', branch: 'main' });

    expect(result).toEqual({
      status: 'FastForward',
      head: fetched,
      previousHead: undefined,
      fetchHead: fetched,
      strategy: 'FfOnly',
    });
    expect(local.head().name()).toBe('refs/heads/main');
    expect(await readFile(local, 'a.txt')).toBe('a\n');
  });

  it.skipIf(systemPullConfig)('leaves an unborn branch and its files alone if one is in the way', async () => {
    const { remotePath, publish } = await setup();
    await publish({ 'staged.txt': 'same\n', 'untracked.txt': 'theirs\n' }, 'remote');
    const local = await initRepository(await makeTmpDir('pull-unborn'), { initialHead: 'main' });
    local.createRemote('origin', remotePath);
    await fs.writeFile(path.join(local.workdir()!, 'staged.txt'), 'same\n');
    await fs.writeFile(path.join(local.workdir()!, 'untracked.txt'), 'mine\n');
    local.index().addPath('staged.txt');
    local.index().write();

    await expect(local.pull({ remote: 'origin', branch: 'main' })).rejects.toMatchObject({
      code: 'LocalChangesConflict',
      conflicts: ['staged.txt', 'untracked.txt'],
    });

    expect(() => local.head()).toThrow(expect.objectContaining({ code: 'UnbornBranch' }));
    expect(await readFile(local, 'untracked.txt')).toBe('mine\n');
    expect(local.index().getByPath('staged.txt')).not.toBeNull();
    expect(local.index().getByPath('untracked.txt')).toBeNull();
  });

  it.each([
    {
      name: 'rewritten upstream',
      // Upstream replaces `upstream` with a commit that adds the same file with other content;
      // replaying the old commit would conflict.
      rewrite: async (ctx: Awaited<ReturnType<typeof setup>>) => {
        const rewritten = await commitFiles(ctx.author, { 'u.txt': 'rewritten\n' }, 'rewritten', {
          parents: [ctx.base],
        });
        await forcePushCommit(ctx.author, rewritten);
        return rewritten;
      },
      files: { 'u.txt': 'rewritten\n', 'l.txt': 'l\n' },
    },
    {
      name: 'rewound upstream',
      // Upstream drops `upstream`; replaying it would bring `u.txt` back.
      rewrite: async (ctx: Awaited<ReturnType<typeof setup>>) => {
        await forcePushCommit(ctx.author, ctx.base);
        return ctx.base;
      },
      files: { 'u.txt': null, 'l.txt': 'l\n' },
    },
  ])('replays only local commits from the fork point: $name', async ({ rewrite, files }) => {
    const ctx = await setup();
    await ctx.publish({ 'u.txt': 'upstream\n' }, 'upstream');
    await ctx.local.pull();
    await commitFiles(ctx.local, { 'l.txt': 'l\n' }, 'local');
    const newUpstream = await rewrite(ctx);

    const result = await ctx.local.pull({ strategy: 'Rebase', committer: sig });

    expect(result).toMatchObject({ status: 'Rebase', fetchHead: newUpstream });
    expect(ctx.local.revparseSingle(`${result.head}^`)).toBe(newUpstream);
    for (const [name, content] of Object.entries(files)) {
      expect(await readFile(ctx.local, name)).toBe(content);
    }
  });

  it('replays a commit that upstream dropped if the tracking branch never pointed to it, as git does', {
    skip: !hasGit,
  }, async () => {
    const { author, base, local, publish } = await setup();
    const dropped = await commitFiles(author, { 'dropped.txt': 'dropped\n' }, 'dropped');
    await publish({ 'tip.txt': 'tip\n' }, 'tip');
    await local.getRemote('origin').fetch([]);
    local.setHeadDetached(local.getCommit(dropped));
    local.createBranch('main', local.getCommit(dropped), { force: true });
    local.setHead('refs/heads/main');
    local.checkoutHead({ force: true });
    await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    author.index().removePath('dropped.txt');
    const rewritten = await commitFiles(author, { 'r.txt': 'r\n' }, 'rewritten', { parents: [base] });
    await forcePushCommit(author, rewritten);

    const expected = contents(await pullWithGit(local, '--rebase'));

    const { head } = await local.pull({ strategy: 'Rebase', committer: sig });

    expect(local.revparseSingle(`${head}~2`)).toBe(rewritten);
    expect(contents(local)).toEqual({ ...expected, head: expect.anything() });
    expect(await readFile(local, 'dropped.txt')).toBe('dropped\n');
  });

  it('does not replay local commits the upstream already has', async () => {
    const { author, local, remotePath } = await setup();
    // Publish a local commit without moving `refs/remotes/origin/main`, so the fork point stays behind it.
    const shared = await commitFiles(local, { 'a.txt': 'a\n' }, 'shared');
    local.createRemote('mirror', remotePath);
    await local.getRemote('mirror').push(['refs/heads/main:refs/heads/main']);
    await author.pull({ remote: 'origin', branch: 'main' });
    const fetched = await commitFiles(author, { 'a.txt': 'changed\n' }, 'change shared');
    await author.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
    await commitFiles(local, { 'l.txt': 'l\n' }, 'local');

    const result = await local.pull({ strategy: 'Rebase', committer: sig });

    expect(result).toMatchObject({ status: 'Rebase', fetchHead: fetched });
    expect(local.revparseSingle(`${result.head}^`)).toBe(fetched);
    expect(local.revparseSingle(`${fetched}^`)).toBe(shared);
    expect(await readFile(local, 'a.txt')).toBe('changed\n');
  });

  it.each<{ name: string; files: Record<string, string> }>([
    { name: 'a file', files: {} },
    { name: 'a file that has a lock file next to it', files: { 'a.txt.lock': 'lock\n' } },
  ])('leaves out local commits whose change of $name the upstream has in another commit', async ({ files }) => {
    const { local, publish } = await setup();
    await commitFiles(local, { 'a.txt': 'a\n', ...files }, 'local a');
    await commitFiles(local, { 'l.txt': 'l\n' }, 'local l');
    const fetched = await publish({ 'a.txt': 'a\n', ...files }, 'upstream a');

    const result = await local.pull({ strategy: 'Rebase', committer: sig });

    expect(result).toMatchObject({ status: 'Rebase', fetchHead: fetched });
    expect(local.getCommit(result.head).message()).toBe('local l');
    expect(local.revparseSingle(`${result.head}^`)).toBe(fetched);
  });

  it.each<{ strategy: PullStrategy; diverged: boolean }>([
    { strategy: 'FfOnly', diverged: false },
    { strategy: 'Merge', diverged: true },
    { strategy: 'Rebase', diverged: true },
  ])('pulls into a detached HEAD with $strategy and leaves every branch where it is', async ({
    strategy,
    diverged,
  }) => {
    const { base, local, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    local.setHeadDetached(local.getCommit(base));
    if (diverged) {
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    }

    const result = await local.pull({ remote: 'origin', branch: 'main', strategy, committer: sig });

    expect(result).toMatchObject({ status: diverged ? strategy : 'FastForward', fetchHead: fetched });
    expect(local.isHeadDetached()).toBe(true);
    expect(headOf(local)).toBe(result.head);
    expect(local.getReference('refs/heads/main').target()).toBe(base);
    expect(await readFile(local, 'a.txt')).toBe('a\n');
    expect(await readFile(local, 'l.txt')).toBe(diverged ? 'l\n' : null);
  });

  // In a rebase, "ours" is the upstream that the local commits are replayed on.
  it.each([
    { strategy: 'Merge', fileFavor: 'Ours', content: 'local\n' },
    { strategy: 'Merge', fileFavor: 'Theirs', content: 'remote\n' },
    { strategy: 'Rebase', fileFavor: 'Ours', content: 'remote\n' },
    { strategy: 'Rebase', fileFavor: 'Theirs', content: 'local\n' },
  ] as const)('resolves conflicts with mergeOptions.fileFavor: $strategy, $fileFavor', async testCase => {
    const { strategy, fileFavor, content } = testCase;
    const { local, publish } = await setup();
    await publish({ 'base.txt': 'remote\n' }, 'remote');
    // A commit without a change of its own is left out of a rebase, so this one has another file too.
    await commitFiles(local, { 'base.txt': 'local\n', 'l.txt': 'l\n' }, 'local');

    const { status } = await local.pull({ strategy, committer: sig, mergeOptions: { fileFavor } });

    expect(status).toBe(strategy);
    expect(await readFile(local, 'base.txt')).toBe(content);
  });

  describe('signs what it creates', () => {
    const configured = { name: 'Configured', email: 'configured@example.com' };
    const given = { name: 'Given', email: 'given@example.com', timestamp: 1_700_000_000, offset: 540 };

    async function pullDiverged(strategy: PullStrategy, prepare: (local: Repository) => void, options?: PullOptions) {
      const { local, publish } = await setup();
      await publish({ 'a.txt': 'a\n' }, 'remote');
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
      prepare(local);
      const before = contents(local);
      return { local, before, pulled: local.pull({ strategy, ...options }) };
    }

    const configure = (local: Repository) => {
      local.config().setString('user.name', configured.name);
      local.config().setString('user.email', configured.email);
    };

    it.each([
      { strategy: 'Merge', options: { committer: given }, author: given, committer: given },
      { strategy: 'Merge', options: {}, author: configured, committer: configured },
      { strategy: 'Rebase', options: { committer: given }, author: sig, committer: given },
      { strategy: 'Rebase', options: {}, author: sig, committer: configured },
    ] as const)('$strategy with $options as $committer.name', async ({ strategy, options, author, committer }) => {
      const { local, pulled } = await pullDiverged(strategy, configure, options);

      const commit = local.getCommit((await pulled).head);

      expect(commit.author()).toMatchObject(author);
      expect(commit.committer()).toMatchObject(committer);
    });

    it.each(['Merge', 'Rebase'] as const)('%s only if there is a signature', async strategy => {
      const { local, before, pulled } = await pullDiverged(strategy, () => {});

      await expect(pulled).rejects.toThrow(/no `committer` given and no default signature/);

      expect(local.state()).toBe('Clean');
      expect(contents(local)).toEqual(before);
    });
  });

  it.each<{ name: string; options?: PullOptions; merge?: string; branch: 'main' | 'other' }>([
    { name: 'the configured branch of the configured remote', options: { remote: 'origin' }, branch: 'main' },
    { name: 'a branch configured with another name', merge: 'refs/heads/other', branch: 'other' },
    { name: 'a given branch of the configured remote', options: { branch: 'other' }, branch: 'other' },
    { name: 'a branch given as a reference', options: { branch: 'refs/heads/other' }, branch: 'other' },
  ])('fetches $name', async ({ options, merge, branch }) => {
    const { author, base, local, publish } = await setup();
    const tips = { main: await publish({ 'a.txt': 'main\n' }, 'main'), other: '' };
    tips.other = await commitFiles(author, { 'a.txt': 'other\n' }, 'other', { parents: [base] });
    author.createBranch('other', author.getCommit(tips.other));
    await author.getRemote('origin').push(['refs/heads/other:refs/heads/other']);
    if (merge) {
      local.config().setString('branch.main.merge', merge);
    }

    const result = await local.pull({ strategy: 'FfOnly', ...options });

    expect(result).toMatchObject({ status: 'FastForward', head: tips[branch], fetchHead: tips[branch] });
  });

  it('throws if the remote does not have the branch', async () => {
    const { local } = await setup();
    const before = contents(local);

    await expect(local.pull({ remote: 'origin', branch: 'missing' })).rejects.toThrow(
      "couldn't find remote ref 'refs/heads/missing' on 'origin'"
    );

    expect(contents(local)).toEqual(before);
  });

  it.each<PullStrategy>([
    'FfOnly',
    'Merge',
    'Rebase',
  ])('integrates nothing with %s if it is aborted at the end of the fetch', async strategy => {
    const { local, publish } = await setup();
    const fetched = await publish({ 'base.txt': 'remote\n' }, 'remote');
    if (strategy !== 'FfOnly') {
      await commitFiles(local, { 'l.txt': 'l\n' }, 'local');
    }
    const before = contents(local);
    const controller = new AbortController();
    const reason = new Error('no longer needed');
    const callbacks = { updateTips: () => controller.abort(reason) };

    await expect(local.pull({ strategy, committer: sig, fetch: { callbacks } }, controller.signal)).rejects.toBe(
      reason
    );

    expect(local.getReference('refs/remotes/origin/main').target()).toBe(fetched);
    expect(local.state()).toBe('Clean');
    expect(contents(local)).toEqual(before);
  });
});
