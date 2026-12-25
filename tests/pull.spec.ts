import fs from 'node:fs/promises';
import path from 'node:path';
import { afterAll, describe, expect, it, vi } from 'vitest';
import {
  cloneRepository,
  initRepository,
  type PullOptions,
  type PullStatus,
  type PullStrategy,
  type Repository,
} from '../index';
import { createGitHttpServer, hasGitHttpBackend } from './http-server';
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

const sig = { name: 'es-git', email: 'es-git@example.com' };

// Git for Windows ships `pull.rebase=false` in the system config and no global config can unset it,
// so pulling without any pull config is only observable where the system config leaves it unset.
const systemPullConfig = await (async () => {
  const config = (await initRepository(await makeTmpDir('pull-probe'))).config();
  return config.findString('pull.rebase') != null || config.findString('pull.ff') != null;
})();

async function commitFiles(
  repo: Repository,
  files: Record<string, string>,
  message: string,
  options: { parents: string[]; updateRef?: string }
) {
  const workdir = repo.workdir()!;
  const index = repo.index();
  for (const [name, content] of Object.entries(files)) {
    await fs.writeFile(path.join(workdir, name), content);
    index.addPath(name);
  }
  index.write();
  const tree = repo.getTree(index.writeTree());
  return repo.commit(tree, message, { ...options, author: sig, committer: sig });
}

function headOf(repo: Repository) {
  return repo.head().target()!;
}

async function commitOnHead(repo: Repository, files: Record<string, string>, message: string) {
  return commitFiles(repo, files, message, { parents: [headOf(repo)], updateRef: 'HEAD' });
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
    const oid = await commitOnHead(author, files, message);
    await author.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
    return oid;
  };
  return { remotePath, author, base, local, localPath, publish };
}

async function readFile(repo: Repository, name: string) {
  return fs.readFile(path.join(repo.workdir()!, name), 'utf8').catch(() => null);
}

describe('pull', () => {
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
        expect(local.openRebase().len()).toBe(1n);
      },
    },
  ])('$name', async ({ remote, localCommit, strategy, status, head, state, verify }, { skip }) => {
    skip(strategy == null && systemPullConfig, 'the system git config sets pull.*');
    const ctx = await setup();
    const fetched = remote ? await ctx.publish(remote, 'remote') : ctx.base;
    if (localCommit) {
      await commitOnHead(ctx.local, localCommit, 'local');
    }
    const localHead = headOf(ctx.local);
    ctx.local.index();

    const result = await ctx.local.pull({ strategy, signature: sig });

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

  it.each<{ name: string; options: PullOptions; diverged: boolean; error: RegExp }>([
    { name: 'ffOnly on diverged branches', options: { strategy: 'FfOnly' }, diverged: true, error: /have diverged/ },
    {
      name: 'fast-forward over local changes',
      options: {},
      diverged: false,
      error: /local changes would be overwritten/,
    },
    {
      name: 'rebase with local changes',
      options: { strategy: 'Rebase' },
      diverged: true,
      error: /uncommitted changes/,
    },
  ])('throws without touching the branch: $name', async ({ options, diverged, error }) => {
    const { local, publish } = await setup();
    await publish({ 'base.txt': 'remote\n' }, 'remote');
    if (diverged) {
      await commitOnHead(local, { 'l.txt': 'l\n' }, 'local');
    }
    await fs.writeFile(path.join(local.workdir()!, 'base.txt'), 'uncommitted\n');
    const before = headOf(local);

    await expect(local.pull({ ...options, signature: sig })).rejects.toThrow(error);

    expect(headOf(local)).toBe(before);
    expect(local.state()).toBe('Clean');
    expect(await readFile(local, 'base.txt')).toBe('uncommitted\n');
  });

  it.each<{ name: string; prepare?: (local: Repository) => void; options?: PullOptions; error: RegExp }>([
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
    { name: 'branch with a refspec', options: { remote: 'origin', branch: 'main:other' }, error: /not a valid branch/ },
    { name: 'branch with a glob', options: { remote: 'origin', branch: 'refs/heads/*' }, error: /not a valid branch/ },
    { name: 'branch with a NUL byte', options: { remote: 'origin', branch: 'main\0' }, error: /not a valid branch/ },
    { name: 'remote with a NUL byte', options: { remote: 'origin\0', branch: 'main' }, error: /not a valid remote/ },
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
      error: /failOnConflict/,
    },
  ])('rejects before fetching: $name', async ({ prepare, options, error }) => {
    const { local, publish } = await setup();
    await publish({ 'a.txt': 'a\n' }, 'remote');
    const tracking = local.getReference('refs/remotes/origin/main').target();
    prepare?.(local);

    await expect(local.pull(options)).rejects.toThrow(error);

    expect(local.getReference('refs/remotes/origin/main').target()).toBe(tracking);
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
    await commitOnHead(local, { 'l.txt': 'l\n' }, 'local');
    const cfg = local.config();
    for (const [key, value] of Object.entries(config)) {
      cfg.setString(key, value);
    }

    const pulling = local.pull({ strategy, signature: sig });

    if (expected instanceof Error) {
      await expect(pulling).rejects.toThrow(expected.message);
      return;
    }
    await expect(pulling).resolves.toMatchObject({ strategy: expected, status: expected });
  });

  it.skipIf(!hasGitHttpBackend)('leaves the credentials of the remote URL out of the merge message', async () => {
    const { remotePath, local, publish } = await setup();
    const server = await createGitHttpServer(path.dirname(remotePath), { username: 'alice', password: 'secret' });
    const url = `${server.url}/${path.basename(remotePath)}`;
    local.config().setString('remote.origin.url', url.replace('http://', 'http://alice:secret@'));
    await publish({ 'a.txt': 'a\n' }, 'remote');
    await commitOnHead(local, { 'l.txt': 'l\n' }, 'local');

    const { status, head } = await local.pull({ strategy: 'Merge', signature: sig });

    expect(status).toBe('Merge');
    expect(local.getCommit(head).message()).toBe(`Merge branch 'main' of ${url}\n`);
  });

  it('creates a merge commit for a fast-forward when pull.ff=false', async () => {
    const { local, publish } = await setup();
    const fetched = await publish({ 'a.txt': 'a\n' }, 'remote');
    const before = headOf(local);
    local.config().setString('pull.ff', 'false');

    const result = await local.pull({ signature: sig });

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
    await commitOnHead(ctx.local, { 'l.txt': 'l\n' }, 'local');
    const newUpstream = await rewrite(ctx);

    const result = await ctx.local.pull({ strategy: 'Rebase', signature: sig });

    expect(result).toMatchObject({ status: 'Rebase', fetchHead: newUpstream });
    expect(ctx.local.revparseSingle(`${result.head}^`)).toBe(newUpstream);
    for (const [name, content] of Object.entries(files)) {
      expect(await readFile(ctx.local, name)).toBe(content);
    }
  });

  it('does not replay local commits the upstream already has', async () => {
    const { author, local, remotePath } = await setup();
    // Publish a local commit without moving `refs/remotes/origin/main`, so the fork point stays behind it.
    const shared = await commitOnHead(local, { 'a.txt': 'a\n' }, 'shared');
    local.createRemote('mirror', remotePath);
    await local.getRemote('mirror').push(['refs/heads/main:refs/heads/main']);
    await author.pull({ remote: 'origin', branch: 'main' });
    const fetched = await commitOnHead(author, { 'a.txt': 'changed\n' }, 'change shared');
    await author.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
    await commitOnHead(local, { 'l.txt': 'l\n' }, 'local');

    const result = await local.pull({ strategy: 'Rebase', signature: sig });

    expect(result).toMatchObject({ status: 'Rebase', fetchHead: fetched });
    expect(local.revparseSingle(`${result.head}^`)).toBe(fetched);
    expect(local.revparseSingle(`${fetched}^`)).toBe(shared);
    expect(await readFile(local, 'a.txt')).toBe('changed\n');
  });
});
