import { pathToFileURL } from 'node:url';
import { describe, expect, it, vi } from 'vitest';
import { cloneRepository, initRepository, openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { hasGit, serveGitRepositories } from './git-server';
import { makeTmpDir } from './tmp';

describe('remote', () => {
  it('get remote names', { skip: isTarget('linux', undefined, 'gnu') }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    expect(repo.remoteNames()).toContain('origin');
  });

  it('get remote', { skip: isTarget('linux', undefined, 'gnu') }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    const remote = repo.getRemote('origin');
    expect(remote.name()).toEqual('origin');
    expect(remote.url()).toEqual('https://github.com/seokju-na/dummy-repo');
    expect(() => repo.getRemote('not_exists')).toThrowError(/libgit2 error: remote 'not_exists' does not exist/);
  });

  it('create remote', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const remote = repo.createRemote('origin', 'git@github.com:toss/empty.git');
    expect(remote.name()).toEqual('origin');
  });

  it('create remote with fetch refspec', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const remote = repo.createRemote('origin', 'git@github.com:toss/empty.git', {
      fetchRefspec: '+refs/*:refs/*',
    });
    expect(remote.name()).toEqual('origin');
  });

  it('fetch remote', { skip: isTarget('linux', undefined, 'gnu') }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    const remote = repo.getRemote('origin');
    await remote.fetch(['main']);
  });

  it('unshallow shallow repository', { skip: !hasGit }, async () => {
    const root = await useFixture('commits');
    const server = await serveGitRepositories(root);
    try {
      const p = await makeTmpDir('clone');
      const repo = await cloneRepository(`${server.url}/.git`, p, { fetch: { depth: 1 } });
      expect(repo.isShallow()).toBe(true);

      await repo.getRemote('origin').fetch([], { fetch: { unshallow: true } });
      expect(repo.isShallow()).toBe(false);
      const revwalk = repo.revwalk();
      revwalk.pushHead();
      expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
      expect(revwalk.next()).toEqual('b33e0101b828225f77eeff4dfa31259dcf379002');
      expect(revwalk.next()).toBeNull();
    } finally {
      await server.close();
    }
  });

  it('get remote default branch', { skip: isTarget('linux', undefined, 'gnu') }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    const remote = repo.getRemote('origin');
    const branch = await remote.defaultBranch();
    expect(branch).toEqual('refs/heads/main');
  });

  it('push remote to local bare repository', async () => {
    const localPath = await useFixture('commits');
    const remotePath = await makeTmpDir('remote-bare');
    const localRepo = await openRepository(localPath);
    const remoteRepo = await initRepository(remotePath, { bare: true });

    const remote = localRepo.createRemote('origin', remotePath);
    const localHead = localRepo.head().target()!;

    await remote.push(['refs/heads/main:refs/heads/main']);

    expect(remoteRepo.getReference('refs/heads/main').target()).toEqual(localHead);
  });

  it('push remote with explicit refspec', async () => {
    const localPath = await useFixture('commits');
    const remotePath = await makeTmpDir('remote-bare');
    const localRepo = await openRepository(localPath);
    const remoteRepo = await initRepository(remotePath, { bare: true });

    const remote = localRepo.createRemote('origin', remotePath);
    const localHead = localRepo.head().target()!;

    await remote.push(['refs/heads/main:refs/heads/pushed-main']);

    expect(remoteRepo.getReference('refs/heads/pushed-main').target()).toEqual(localHead);
  });

  it('push remote with callbacks', async () => {
    const localPath = await useFixture('commits');
    const remotePath = await makeTmpDir('remote-bare');
    const localRepo = await openRepository(localPath);
    const remoteRepo = await initRepository(remotePath, { bare: true });

    const remote = localRepo.createRemote('origin', remotePath);
    const localHead = localRepo.head().target()!;
    const updateTips = vi.fn();
    const pushUpdateReference = vi.fn();
    const pushTransferProgress = vi.fn();
    const pushNegotiation = vi.fn();
    const packProgress = vi.fn();

    await remote.push(['refs/heads/main:refs/heads/main'], {
      callbacks: {
        updateTips,
        pushUpdateReference,
        pushTransferProgress,
        pushNegotiation,
        packProgress,
      },
    });

    expect(remoteRepo.getReference('refs/heads/main').target()).toEqual(localHead);
    await vi.waitFor(() => {
      expect(updateTips).toHaveBeenCalledWith(
        'refs/remotes/origin/main',
        '0000000000000000000000000000000000000000',
        localHead
      );
      expect(pushUpdateReference).toHaveBeenCalledWith('refs/heads/main', null);
      expect(pushNegotiation).toHaveBeenCalledWith([
        {
          src: '0000000000000000000000000000000000000000',
          dst: localHead,
          srcRefname: 'refs/heads/main',
          dstRefname: 'refs/heads/main',
        },
      ]);
      expect(packProgress).toHaveBeenCalled();
    });
  });

  const throwingCallbackCases: Array<{
    callback: string;
    start: (throwing: () => never) => Promise<{ operation: Promise<unknown>; stopped?: () => boolean }>;
  }> = [
    {
      callback: 'transferProgress (clone)',
      start: async throwing => {
        const source = pathToFileURL(await useFixture('commits')).href;
        const dest = await makeTmpDir('clone');
        return { operation: cloneRepository(source, dest, { fetch: { callbacks: { transferProgress: throwing } } }) };
      },
    },
    {
      callback: 'updateTips (fetch)',
      start: async throwing => {
        const source = await useFixture('commits');
        const repo = await initRepository(await makeTmpDir('fetch'));
        const remote = repo.createRemote('origin', source);
        return { operation: remote.fetch(['main'], { fetch: { callbacks: { updateTips: throwing } } }) };
      },
    },
    {
      callback: 'slow updateTips (fetch)',
      start: async throwing => {
        const source = await useFixture('commits');
        const repo = await initRepository(await makeTmpDir('fetch'));
        const remote = repo.createRemote('origin', source);
        const slowThrowing = () => {
          const until = Date.now() + 300;
          while (Date.now() < until) {}
          return throwing();
        };
        return { operation: remote.fetch(['main'], { fetch: { callbacks: { updateTips: slowThrowing } } }) };
      },
    },
    {
      callback: 'pushNegotiation (push)',
      start: async throwing => {
        const localRepo = await openRepository(await useFixture('commits'));
        const remotePath = await makeTmpDir('remote-bare');
        const remoteRepo = await initRepository(remotePath, { bare: true });
        const remote = localRepo.createRemote('origin', remotePath);
        return {
          operation: remote.push(['refs/heads/main:refs/heads/main'], { callbacks: { pushNegotiation: throwing } }),
          stopped: () => remoteRepo.findReference('refs/heads/main') == null,
        };
      },
    },
    {
      callback: 'packProgress (push)',
      start: async throwing => {
        const localRepo = await openRepository(await useFixture('commits'));
        const remotePath = await makeTmpDir('remote-bare');
        await initRepository(remotePath, { bare: true });
        const remote = localRepo.createRemote('origin', remotePath);
        const pushUpdateReference = vi.fn();
        return {
          operation: remote.push(['refs/heads/main:refs/heads/main'], {
            callbacks: { packProgress: throwing, pushUpdateReference },
          }),
          stopped: () =>
            pushUpdateReference.mock.calls.length === 0 && localRepo.findReference('refs/remotes/origin/main') == null,
        };
      },
    },
  ];

  it.each(throwingCallbackCases)('a throwing $callback callback rejects the operation with the thrown error', async ({
    start,
  }) => {
    const thrown = new Error('callback failed');
    const throwing = vi.fn((): never => {
      throw thrown;
    });

    const { operation, stopped } = await start(throwing);

    await expect(operation).rejects.toBe(thrown);
    expect(throwing).toHaveBeenCalledTimes(1);
    if (stopped) {
      expect(stopped()).toBe(true);
    }
  });

  it.each([
    ['a string', 'cancelled', 'cancelled'],
    ['undefined', undefined, 'undefined'],
    ['a plain object', { code: 'STOP' }, '[object Object]'],
    ['a symbol', Symbol('cancelled'), 'callback threw a value that cannot be converted to a string'],
  ])('a callback throwing %s rejects with an Error carrying it as cause', async (_, thrown, message) => {
    const localRepo = await openRepository(await useFixture('commits'));
    const remotePath = await makeTmpDir('remote-bare');
    await initRepository(remotePath, { bare: true });
    const remote = localRepo.createRemote('origin', remotePath);

    const operation = remote.push(['refs/heads/main:refs/heads/main'], {
      callbacks: {
        pushNegotiation: () => {
          throw thrown;
        },
      },
    });

    await expect(operation).rejects.toThrow(message);
    await expect(operation).rejects.toHaveProperty('cause', thrown);
  });
});
