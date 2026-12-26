import fs from 'node:fs/promises';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';
import { describe, expect, it, vi } from 'vitest';
import { cloneRepository, initRepository, openRepository, type Remote } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { hasGit, serveGitRepositories } from './git-server';
import { createPushRejectingServer } from './http-server';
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
    expect(() => repo.getRemote('not_exists')).toThrowError(
      expect.objectContaining({ code: 'NotFound', errorClass: 'Config' })
    );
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

  it('fetch resolves to the local references it changed', async () => {
    const source = await openRepository(await useFixture('commits'));
    const head = source.head().target()!;
    const parent = source.revparseSingle('HEAD~1');
    source.createBranch('moved', source.getCommit(parent));
    source.createBranch('gone', source.getCommit(head));
    source.createLightweightTag('v1', source.getObject(head));
    const repo = await initRepository(await makeTmpDir('fetch-result'));
    const remote = repo.createRemote('origin', source.workdir()!);
    const fetch = async (refspecs: string[] = []) => {
      const { references } = await remote.fetch(refspecs, { fetch: { prune: 'On' } });
      return references.sort((a, b) => a.refname.localeCompare(b.refname));
    };

    expect(await fetch()).toEqual([
      { refname: 'refs/remotes/origin/gone', oldId: null, newId: head },
      { refname: 'refs/remotes/origin/main', oldId: null, newId: head },
      { refname: 'refs/remotes/origin/moved', oldId: null, newId: parent },
      { refname: 'refs/tags/v1', oldId: null, newId: head },
    ]);

    source.getReference('refs/heads/gone').delete();
    source.createBranch('moved', source.getCommit(head), { force: true });
    expect(await fetch()).toEqual([
      { refname: 'refs/remotes/origin/gone', oldId: head, newId: null },
      { refname: 'refs/remotes/origin/moved', oldId: parent, newId: head },
    ]);

    expect(await fetch()).toEqual([]);
    expect(await fetch(['HEAD'])).toEqual([]);
  });

  it('fetch reports a reference that several refspecs write once, with its final id', async () => {
    const source = await openRepository(await useFixture('commits'));
    const head = source.head().target()!;
    const parent = source.revparseSingle('HEAD~1');
    source.createBranch('older', source.getCommit(parent));
    const repo = await initRepository(await makeTmpDir('fetch-result'));
    const remote = repo.createRemote('origin', source.workdir()!, { fetchRefspec: '+refs/none/*:refs/none/*' });
    const refspecs = ['+refs/heads/main:refs/fetched/tip', '+refs/heads/older:refs/fetched/tip'];
    const updateTips = vi.fn();

    const first = await remote.fetch(refspecs, { fetch: { callbacks: { updateTips } } });
    expect(first.references).toEqual([{ refname: 'refs/fetched/tip', oldId: null, newId: parent }]);
    expect(updateTips.mock.calls).toEqual([
      ['refs/fetched/tip', '0'.repeat(40), head],
      ['refs/fetched/tip', head, parent],
    ]);

    const second = await remote.fetch(refspecs);
    expect(second.references).toEqual([]);
  });

  // macOS and Windows cannot store a loose reference with such a name.
  it('fetch changes references whose name is not UTF-8 and leaves them out of the result', {
    skip: !isTarget('linux'),
  }, async () => {
    const source = await openRepository(await useFixture('commits'));
    const head = source.head().target()!;
    const parent = source.revparseSingle('HEAD~1');
    const badName = Buffer.from('caf\xe9', 'latin1');
    const setBranches = (branches: Array<[name: string | Buffer, id: string]>) =>
      fs.writeFile(
        path.join(source.path(), 'packed-refs'),
        Buffer.concat(
          branches.flatMap(([name, id]) => [Buffer.from(`${id} refs/heads/`), Buffer.from(name), Buffer.from('\n')])
        )
      );
    const repo = await initRepository(await makeTmpDir('fetch-not-utf8'));
    const remote = repo.createRemote('origin', source.workdir()!);
    const trackingBranches = async () => {
      const names = await fs.readdir(path.join(repo.path(), 'refs/remotes/origin'), { encoding: 'buffer' });
      return names.map(x => x.toString('latin1')).sort();
    };
    const fetch = async () => {
      const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
      return references.sort((a, b) => a.refname.localeCompare(b.refname));
    };

    await setBranches([
      ['before', head],
      [badName, head],
      ['gone', head],
      ['later', parent],
    ]);
    expect(await fetch()).toEqual([
      { refname: 'refs/remotes/origin/before', oldId: null, newId: head },
      { refname: 'refs/remotes/origin/gone', oldId: null, newId: head },
      { refname: 'refs/remotes/origin/later', oldId: null, newId: parent },
      { refname: 'refs/remotes/origin/main', oldId: null, newId: head },
    ]);
    expect(await trackingBranches()).toEqual(['before', 'caf\xe9', 'gone', 'later', 'main']);

    source.createLightweightTag('v1', source.getObject(head));
    const { references } = await repo
      .createRemote('again', source.workdir()!)
      .fetch(['refs/tags/v1', '+refs/heads/*:refs/remotes/again/*']);
    expect(references).toContainEqual({ refname: 'refs/tags/v1', oldId: null, newId: head });
    expect(await fs.readFile(path.join(repo.path(), 'FETCH_HEAD'), 'latin1')).toMatch(
      new RegExp(`^${head}\\t\\ttag 'v1' of .*\\n${head}\\tnot-for-merge\\tbranch 'before' of `)
    );
    source.getReference('refs/tags/v1').delete();

    await setBranches([
      ['before', head],
      ['later', head],
    ]);
    expect(await fetch()).toEqual([
      { refname: 'refs/remotes/origin/gone', oldId: head, newId: null },
      { refname: 'refs/remotes/origin/later', oldId: parent, newId: head },
    ]);
    expect(await trackingBranches()).toEqual(['before', 'later', 'main']);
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
    ['bytes that are not UTF-8', Buffer.from([0xff, 0xfe]), /Utf8Error/],
  ])('push rejects when the remote gives %s as the reason', async (_, reason, message) => {
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', `${await createPushRejectingServer(reason)}/repo.git`);
    await expect(remote.push(['refs/heads/main:refs/heads/main'])).rejects.toThrow(message);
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
      expect(packProgress).toHaveBeenCalledWith('AddingObjects', expect.any(Number), expect.any(Number));
    });
  });

  const failures: Array<[string, (reason: unknown) => () => void | Promise<void>]> = [
    [
      'throwing',
      reason => () => {
        throw reason;
      },
    ],
    [
      'rejecting',
      reason => async () => {
        await sleep(20);
        throw reason;
      },
    ],
  ];

  const throwingCallbackCases: Array<{
    callback: string;
    start: (throwing: () => void | Promise<void>) => Promise<{ operation: Promise<unknown>; stopped?: () => boolean }>;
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
      callback: 'updateTips (pull)',
      start: async throwing => {
        const source = await useFixture('commits');
        const repo = await initRepository(await makeTmpDir('pull'), { initialHead: 'main' });
        repo.createRemote('origin', source);
        return {
          operation: repo.pull({ remote: 'origin', branch: 'main', fetch: { callbacks: { updateTips: throwing } } }),
          stopped: () => repo.findReference('refs/heads/main') == null,
        };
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

  it.each(
    throwingCallbackCases.flatMap(x => failures.map(([kind, fail]) => ({ ...x, kind, fail })))
  )('a $kind $callback callback rejects the operation with the same error', async ({ start, fail }) => {
    const thrown = new Error('callback failed');
    const throwing = vi.fn(fail(thrown));

    const { operation, stopped } = await start(throwing);

    await expect(operation).rejects.toBe(thrown);
    expect(throwing).toHaveBeenCalledTimes(1);
    if (stopped) {
      expect(stopped()).toBe(true);
    }
  });

  it('a callback rejecting with a value that is not an Error gives it as the cause', async () => {
    const localRepo = await openRepository(await useFixture('commits'));
    const remotePath = await makeTmpDir('remote-bare');
    await initRepository(remotePath, { bare: true });
    const remote = localRepo.createRemote('origin', remotePath);

    const operation = remote.push(['refs/heads/main'], {
      callbacks: { pushNegotiation: () => Promise.reject('cancelled') },
    });

    await expect(operation).rejects.toMatchObject({ message: 'cancelled', cause: 'cancelled' });
  });

  it('waits for a callback that uses the same remote', async () => {
    const source = pathToFileURL(await useFixture('commits')).href;
    const repo = await initRepository(await makeTmpDir('fetch'));
    const remote = repo.createRemote('origin', source);
    const order: string[] = [];
    const updateTips = async () => {
      order.push(await remote.defaultBranch());
    };

    await remote.fetch(['main'], { fetch: { callbacks: { updateTips } } });
    order.push('fetched');

    expect(order).toEqual(['refs/heads/main', 'fetched']);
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
    await expect(remote.fetch([], { fetch: { credential: credential as any } })).resolves.toEqual({ references: [] });
  });
});
