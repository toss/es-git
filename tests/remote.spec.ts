import { pathToFileURL } from 'node:url';
import { describe, expect, it, vi } from 'vitest';
import { cloneRepository, initRepository, openRepository, type Remote } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { createPushRejectingServer, createRedirectingServer, createRejectingServer } from './http-server';
import { makeTmpDir } from './tmp';

async function createLocalRemote() {
  const localPath = await makeTmpDir('credential-validation-local');
  const remotePath = await makeTmpDir('credential-validation-remote');
  const repo = await initRepository(localPath);
  await initRepository(remotePath, { bare: true });
  return repo.createRemote('origin', remotePath);
}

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

  it('get remote default branch', { skip: isTarget('linux', undefined, 'gnu') }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    const remote = repo.getRemote('origin');
    const branch = await remote.defaultBranch();
    expect(branch).toEqual('refs/heads/main');
  });

  it('refuses an AbortSignal in place of the defaultBranch options', async () => {
    const remote = await createLocalRemote();
    const { signal } = new AbortController();
    expect(() => remote.defaultBranch(signal as any)).toThrow(/pass the AbortSignal as the second argument/);
  });

  it('runs several operations on one remote at the same time', async () => {
    const sourcePath = await useFixture('commits');
    const head = (await openRepository(sourcePath)).head().target()!;

    for (let round = 0; round < 20; round += 1) {
      const repo = await initRepository(await makeTmpDir('concurrent'));
      const remote = repo.createRemote('origin', sourcePath);
      // One fetch only: libgit2 fails parallel fetches into a repository on their shared lock files.
      const [, ...branches] = await Promise.all([
        remote.fetch(['+refs/heads/main:refs/remotes/origin/fetched']),
        remote.defaultBranch(),
        remote.defaultBranch(),
        remote.defaultBranch(),
      ]);
      expect(branches).toEqual(Array(3).fill('refs/heads/main'));
      expect(repo.findReference('refs/remotes/origin/fetched')?.target()).toEqual(head);
    }
  });

  it.each([
    ['fetch', (remote: Remote) => remote.fetch([])],
    ['defaultBranch', (remote: Remote) => remote.defaultBranch()],
    ['a failed fetch', (remote: Remote) => expect(remote.fetch([':::'])).rejects.toThrow()],
  ])('prune removes tracking references the remote no longer has after %s', async (_, connect) => {
    const sourcePath = await useFixture('commits');
    const source = await openRepository(sourcePath);
    source.createBranch('gone', source.getCommit(source.head().target()!));
    const repo = await initRepository(await makeTmpDir('prune'));
    await repo.createRemote('origin', sourcePath).fetch([]);
    expect(repo.findReference('refs/remotes/origin/gone')).not.toBeNull();

    source.getReference('refs/heads/gone').delete();
    const remote = repo.getRemote('origin');
    await remote.defaultBranch();
    await connect(remote);
    await remote.prune();

    expect(repo.findReference('refs/remotes/origin/gone')).toBeNull();
    expect(repo.findReference('refs/remotes/origin/main')).not.toBeNull();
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

  it.each([
    ['text', Buffer.from('policy'), /^the remote rejected 1 of 1 references: refs\/heads\/main \(policy\)$/],
    ['bytes that are not UTF-8', Buffer.from([0xff, 0xfe]), /push failed: .*Utf8Error/],
  ])('push rejects when the remote gives %s as the reason', async (_, reason, message) => {
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', `${await createPushRejectingServer(reason)}/repo.git`);
    await expect(remote.push(['refs/heads/main:refs/heads/main'])).rejects.toThrow(message);
  });

  // On Windows, libgit2 follows redirects only to `https://` URLs.
  it.skipIf(isTarget('win32'))('push follows http.followRedirects unless the option is given', async () => {
    const target = await createRejectingServer();
    // libgit2 applies the policy only to redirects to another host.
    const otherHost = target.url.replace('127.0.0.1', 'localhost');
    const repo = await openRepository(await useFixture('commits'));
    repo.config().setBool('http.followRedirects', false);
    const remote = repo.createRemote('origin', `${await createRedirectingServer(otherHost)}/repo.git`);

    await expect(remote.push(['refs/heads/main:refs/heads/main'])).rejects.toThrow();
    expect(target.authorizations).toHaveLength(0);

    await expect(remote.push(['refs/heads/main:refs/heads/main'], { followRedirects: 'Initial' })).rejects.toThrow();
    expect(target.authorizations).not.toHaveLength(0);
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

  it.each([
    {
      credential: { type: 'SSHKeyFromPath' },
      message: 'credential.privateKeyPath is required for SSHKeyFromPath credentials',
    },
    {
      credential: { type: 'SSHKey' },
      message: 'credential.privateKey is required for SSHKey credentials',
    },
    {
      credential: { type: 'Plain' },
      message: 'credential.password is required for Plain credentials',
    },
  ])('rejects missing required fields for $credential.type credentials', async ({ credential, message }) => {
    const remote = await createLocalRemote();
    await expect(remote.fetch([], { fetch: { credential: credential as any } })).rejects.toMatchObject({
      code: 'InvalidArg',
      message,
    });
  });

  it.each(['push', 'prune'] as const)('rejects a missing password before %s', async operation => {
    const remote = await createLocalRemote();
    const options = { credential: { type: 'Plain' } as any };
    const result = operation === 'push' ? remote.push([], options) : remote.prune(options);
    await expect(result).rejects.toMatchObject({
      code: 'InvalidArg',
      message: 'credential.password is required for Plain credentials',
    });
  });

  it.each([
    { type: 'SSHKeyFromPath', privateKeyPath: 'synthetic-private-key-path' },
    { type: 'SSHKey', privateKey: 'synthetic-private-key' },
    { type: 'Plain', password: 'synthetic-password' },
    { type: 'Plain', password: '' },
  ])('does not reject $type credentials with required fields present', async credential => {
    const remote = await createLocalRemote();
    await expect(remote.fetch([], { fetch: { credential: credential as any } })).resolves.toBeUndefined();
  });
});
