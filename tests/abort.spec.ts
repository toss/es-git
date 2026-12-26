import { randomBytes } from 'node:crypto';
import { getEventListeners } from 'node:events';
import fs from 'node:fs/promises';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';
import { describe, expect, it, vi } from 'vitest';
import {
  type Credential,
  cloneRepository,
  discoverRepository,
  initRepository,
  openRepository,
  type Repository,
} from '../index';
import { useFixture } from './fixtures';
import { hasGit, listen, packet, serveGitRepositories } from './http-server';
import { makeTmpDir } from './tmp';

/** A server that answers a fetch with progress messages and never sends the pack. */
async function useEndlessServer() {
  const oid = '1'.repeat(40);
  let onRequest = () => {};
  const requested = new Promise<void>(resolve => {
    onRequest = resolve;
  });
  const { url, close } = await listen((req, res) => {
    if (req.method === 'GET') {
      res.setHeader('Content-Type', 'application/x-git-upload-pack-advertisement');
      const refs = [`${oid} HEAD\0side-band-64k ofs-delta symref=HEAD:refs/heads/main\n`, `${oid} refs/heads/main\n`];
      const flush = Buffer.from('0000');
      res.end(Buffer.concat([packet('# service=git-upload-pack\n'), flush, ...refs.map(packet), flush]));
      return;
    }
    res.setHeader('Content-Type', 'application/x-git-upload-pack-result');
    res.write(packet('NAK\n'));
    const timer = setInterval(() => res.write(packet('\x02Counting objects\n')), 5);
    res.on('close', () => clearInterval(timer));
    onRequest();
  });
  return { url: `${url}/repo.git`, requested, close };
}

/** Keep every libuv thread busy with a clone that does not end, so that a task started next stays queued until `release`. */
async function occupyThreadPool() {
  const size = Number(process.env.UV_THREADPOOL_SIZE ?? 4);
  const tmp = await makeTmpDir('occupied');
  const controller = new AbortController();
  const servers = await Promise.all(Array.from({ length: size }, useEndlessServer));
  const clones = servers.map(({ url }, i) => cloneRepository(url, path.join(tmp, `${i}`), null, controller.signal));
  const settled = Promise.allSettled(clones);
  // A clone settles here only if it failed before it reached its server.
  await Promise.race([Promise.all(servers.map(x => x.requested)), Promise.all(clones)]);
  return {
    release: async () => {
      controller.abort();
      await settled;
      for (const server of servers) {
        server.close();
      }
    },
  };
}

describe('AbortSignal', () => {
  it('rejects every async function with the reason of an already aborted signal', async () => {
    const source = await useFixture('commits');
    const repo = await openRepository(await useFixture('commits'));
    const remote = repo.createRemote('origin', source);
    const submodule = repo.submodule(source, 'sub', true);
    const reason = new Error('no longer needed');
    const signal = AbortSignal.abort(reason);
    const tmp = await makeTmpDir('abort');
    const calls = {
      initRepository: () => initRepository(path.join(tmp, 'init'), null, signal),
      openRepository: () => openRepository(source, null, signal),
      discoverRepository: () => discoverRepository(source, null, signal),
      cloneRepository: () => cloneRepository(source, path.join(tmp, 'clone'), null, signal),
      pull: () => repo.pull({ remote: 'origin', branch: 'main' }, signal),
      fetch: () => remote.fetch([], null, signal),
      push: () => remote.push(['refs/heads/main'], null, signal),
      prune: () => remote.prune(null, signal),
      defaultBranch: () => remote.defaultBranch(null, signal),
      submoduleInit: () => submodule.init(null, signal),
      submoduleRepoInit: () => submodule.repoInit({ useGitlink: true }, signal),
      submoduleOpen: () => submodule.open(null, signal),
      submoduleReload: () => submodule.reload(null, signal),
      submoduleSync: () => submodule.sync(null, signal),
      submoduleUpdate: () => submodule.update({ init: true }, signal),
      submoduleClone: () => submodule.clone(null, signal),
    };

    for (const [name, call] of Object.entries(calls)) {
      const outcome = await call().then(
        () => 'resolved',
        e => e
      );
      expect(outcome, name).toBe(reason);
    }
    await expect(fs.readdir(tmp)).resolves.toEqual([]);
    expect(repo.findReference('refs/remotes/origin/main')).toBeNull();
  });

  it('cancels queued calls that share a signal with a finished one, and keeps the onabort of the caller', async () => {
    const controller = new AbortController();
    const { signal } = controller;
    const onabort = vi.fn();
    signal.onabort = onabort;
    const tmp = await makeTmpDir('abort');
    await initRepository(path.join(tmp, 'finished'), null, signal);

    const threadPool = await occupyThreadPool();
    const queued = Promise.allSettled(['a', 'b'].map(name => initRepository(path.join(tmp, name), null, signal)));
    controller.abort();
    await threadPool.release();

    for (const result of await queued) {
      expect(result).toMatchObject({ status: 'rejected', reason: { name: 'AbortError' } });
    }
    expect(onabort).toHaveBeenCalledTimes(1);
    await expect(fs.readdir(tmp)).resolves.toEqual(['finished']);
  });

  it('stops listening to the signal once the call settles', async () => {
    const { signal } = new AbortController();
    const tmp = await makeTmpDir('abort');
    const pending = [
      initRepository(path.join(tmp, 'a'), null, signal),
      openRepository(path.join(tmp, 'missing'), null, signal),
    ];
    expect(getEventListeners(signal, 'abort')).toHaveLength(2);

    const results = await Promise.allSettled(pending);

    expect(results.map(x => x.status)).toEqual(['fulfilled', 'rejected']);
    expect(getEventListeners(signal, 'abort')).toHaveLength(0);
  });

  describe('of a running call', () => {
    type Start = (url: string, signal: AbortSignal) => Promise<unknown>;

    /** libgit2 cannot store a pack without this directory, which the fixture lacks. */
    async function openFetchable() {
      const dir = await useFixture('commits');
      await fs.mkdir(path.join(dir, '.git/objects/pack'), { recursive: true });
      return openRepository(dir);
    }

    const fetches: Record<string, Start> = {
      cloneRepository: async (url, signal) =>
        cloneRepository(url, path.join(await makeTmpDir('abort'), 'c'), null, signal),
      fetch: async (url, signal) => {
        const repo = await openFetchable();
        return repo.createRemote('origin', url).fetch([], null, signal);
      },
      pull: async (url, signal) => {
        const repo = await openFetchable();
        repo.createRemote('origin', url);
        return repo.pull({ remote: 'origin', branch: 'main' }, signal);
      },
      submoduleClone: async (url, signal) => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.submodule(url, 'sub', true).clone(null, signal);
      },
    };

    it.each(Object.keys(fetches))('stops %s and rejects with the reason', async name => {
      const server = await useEndlessServer();
      const controller = new AbortController();
      const outcome = fetches[name]!(server.url, controller.signal).then(
        () => 'resolved',
        e => e
      );
      await server.requested;

      controller.abort('changed my mind');

      await expect(outcome).resolves.toBe('changed my mind');
      server.close();
    });

    it('removes the directory of an interrupted clone', async () => {
      const source = pathToFileURL(await useFixture('commits')).href;
      const reason = new Error('no longer needed');

      for (const callback of ['transferProgress', 'updateTips']) {
        const controller = new AbortController();
        const dir = path.join(await makeTmpDir('abort'), 'clone');
        const callbacks = { [callback]: () => controller.abort(reason) };
        await expect(cloneRepository(source, dir, { fetch: { callbacks } }, controller.signal), callback).rejects.toBe(
          reason
        );
        await expect(fs.readdir(path.dirname(dir)), callback).resolves.toEqual([]);
      }
    });

    it('leaves an interrupted submodule ready to be updated or cloned again', async () => {
      const url = pathToFileURL(await useFixture('commits')).href;
      const reason = new Error('no longer needed');
      const interrupt = async (run: (options: any, signal: AbortSignal) => Promise<unknown>) => {
        const controller = new AbortController();
        const callbacks = { updateTips: () => controller.abort(reason) };
        await expect(run({ fetch: { callbacks } }, controller.signal)).rejects.toBe(reason);
      };

      const parent = await makeTmpDir('abort');
      const cloned = (await initRepository(parent)).submodule(url, 'sub', true);
      await interrupt((options, signal) => cloned.clone(options, signal));
      await expect(fs.readdir(path.join(parent, 'sub'))).resolves.toEqual(['.git']);
      (await cloned.clone()).close();
      cloned.addFinalize();
      const files = await fs.readdir(path.join(parent, 'sub'));
      expect(files).toContain('first');

      await fs.rm(path.join(parent, 'sub'), { recursive: true });
      await fs.rm(path.join(parent, '.git/modules'), { recursive: true });
      const updated = (await openRepository(parent)).getSubmodule('sub');
      await interrupt((options, signal) => updated.update({ ...options, init: true }, signal));
      await expect(fs.readdir(path.join(parent, 'sub'))).resolves.toEqual(['.git']);
      await updated.update();
      await expect(fs.readdir(path.join(parent, 'sub'))).resolves.toEqual(files);
    });

    it('keeps the files of a submodule whose update only removes some', async () => {
      const me = { name: 'es-git', email: 'es-git@example.com' };
      const commitIndex = (repo: Repository, message: string) => {
        const tree = repo.getTree(repo.index().writeTree());
        const parents = repo.isEmpty() ? [] : [repo.head().target()!];
        return repo.commit(tree, message, { updateRef: 'HEAD', author: me, committer: me, parents });
      };
      const root = await makeTmpDir('abort');
      const sourceDir = await useFixture('commits');
      const source = await openRepository(sourceDir);
      const parent = await initRepository(path.join(root, 'parent'));
      const submodule = parent.submodule(pathToFileURL(sourceDir).href, 'sub', true);
      const nested = await submodule.clone();
      submodule.addFinalize();
      commitIndex(parent, 'add');
      const clone = await cloneRepository(path.join(root, 'parent'), path.join(root, 'clone'), { recursive: true });

      const index = source.index();
      index.removePath('first');
      index.write();
      const target = commitIndex(source, 'remove');
      await nested.getRemote('origin').fetch([]);
      nested.setHeadDetached(nested.getCommit(target));
      const parentIndex = parent.index();
      parentIndex.addPath('sub');
      parentIndex.write();
      commitIndex(parent, 'move');
      await clone.pull();

      const controller = new AbortController();
      const reason = new Error('no longer needed');
      const callbacks = { updateTips: () => controller.abort(reason) };
      const moved = clone.getSubmodule('sub');
      await expect(moved.update({ fetch: { callbacks } }, controller.signal)).rejects.toBe(reason);
      await expect(fs.readdir(path.join(root, 'clone/sub'))).resolves.toContain('first');

      await moved.update();
      await expect(fs.readdir(path.join(root, 'clone/sub'))).resolves.not.toContain('first');
    });

    it('stops a push before the remote changes', async () => {
      const bare = await makeTmpDir('abort');
      const target = await initRepository(bare, { bare: true });
      const repo = await openRepository(await useFixture('commits'));
      const remote = repo.createRemote('origin', bare);
      const controller = new AbortController();
      const reason = new Error('no longer needed');
      const callbacks = { packProgress: () => controller.abort(reason) };

      await expect(remote.push(['refs/heads/main'], { callbacks }, controller.signal)).rejects.toBe(reason);
      expect(target.findReference('refs/heads/main')).toBeNull();

      await remote.push(['refs/heads/main']);
      expect(target.findReference('refs/heads/main')).not.toBeNull();
    });

    it.each([
      'transferProgress',
      'packProgress',
      'pushNegotiation',
    ])('stops waiting for the promise of %s', async name => {
      const url = pathToFileURL(await useFixture('commits')).href;
      const parent = await makeTmpDir('abort');
      const controller = new AbortController();
      const reason = new Error('no longer needed');
      const callbacks = {
        [name]: () => {
          setTimeout(() => controller.abort(reason), 20);
          return new Promise<void>(() => {});
        },
      };
      const call = async () => {
        if (name === 'transferProgress') {
          return cloneRepository(url, path.join(parent, 'clone'), { fetch: { callbacks } }, controller.signal);
        }
        await initRepository(parent, { bare: true });
        const repo = await openRepository(await useFixture('commits'));
        return repo.createRemote('origin', parent).push(['refs/heads/main'], { callbacks }, controller.signal);
      };
      await expect(call()).rejects.toBe(reason);
    });

    it('rejects with the reason when a callback awaits work with the same signal', async () => {
      const url = pathToFileURL(await useFixture('commits')).href;
      const controller = new AbortController();
      const { signal } = controller;
      const callbacks = {
        transferProgress: () => {
          const work = sleep(60_000, undefined, { signal });
          controller.abort('changed my mind');
          return work;
        },
      };
      const clone = cloneRepository(url, await makeTmpDir('abort'), { fetch: { callbacks } }, signal);
      await expect(clone).rejects.toBe('changed my mind');
    });

    it('stops a push while it sends the objects', { skip: !hasGit }, async () => {
      const root = await makeTmpDir('abort');
      const target = await initRepository(path.join(root, 'repo.git'), { bare: true });
      const url = await serveGitRepositories(root);
      const remote = (await openRepository(await useFixture('commits'))).createRemote('origin', `${url}/repo.git`);
      const controller = new AbortController();
      const reason = new Error('no longer needed');
      const callbacks = {
        pushTransferProgress: (current: number, total: number) => {
          if (current < total) {
            controller.abort(reason);
          }
        },
      };

      await expect(remote.push(['refs/heads/main'], { callbacks }, controller.signal)).rejects.toBe(reason);
      expect(target.findReference('refs/heads/main')).toBeNull();
    });

    it('lets a push finish once all objects are sent', { skip: !hasGit }, async () => {
      const root = await makeTmpDir('abort');
      const target = await initRepository(path.join(root, 'repo.git'), { bare: true });
      const url = await serveGitRepositories(root);
      const remote = (await openRepository(await useFixture('commits'))).createRemote('origin', `${url}/repo.git`);
      const controller = new AbortController();
      let hasWaited = false;
      const callbacks = {
        pushTransferProgress: async (current: number, total: number) => {
          if (current === total) {
            controller.abort();
            await sleep(300);
            hasWaited = true;
          }
        },
      };

      const { references } = await remote.push(['refs/heads/main'], { callbacks }, controller.signal);

      expect(controller.signal.aborted).toBe(true);
      expect(hasWaited).toBe(true);
      expect(references).toEqual([{ refname: 'refs/heads/main', status: null }]);
      expect(target.findReference('refs/heads/main')).not.toBeNull();
    });

    it('keeps an error that the abort did not cause', { skip: !hasGit }, async () => {
      const root = await makeTmpDir('abort');
      const target = await initRepository(path.join(root, 'repo.git'), { bare: true });
      target.config().setString('transfer.hideRefs', 'refs/heads/main');
      const url = await serveGitRepositories(root);
      const repo = await openRepository(await useFixture('commits'));
      const remote = repo.createRemote('origin', `${url}/repo.git`);
      const controller = new AbortController();
      const callbacks = { pushUpdateReference: () => controller.abort() };

      await expect(remote.push(['refs/heads/main'], { callbacks }, controller.signal)).rejects.toMatchObject({
        code: 'PushRejected',
      });
      expect(controller.signal.aborted).toBe(true);
    });

    it.each(['transferProgress', 'packProgress'])('keeps what %s throws after it aborts', async name => {
      const url = pathToFileURL(await useFixture('commits')).href;
      const controller = new AbortController();
      const callbacks = {
        [name]: () => {
          controller.abort();
          throw new Error('mine');
        },
      };
      const parent = await makeTmpDir('abort');
      const call = async () => {
        if (name === 'transferProgress') {
          return cloneRepository(url, path.join(parent, 'clone'), { fetch: { callbacks } }, controller.signal);
        }
        await initRepository(parent, { bare: true });
        const repo = await openRepository(await useFixture('commits'));
        return repo.createRemote('origin', parent).push(['refs/heads/main'], { callbacks }, controller.signal);
      };
      await expect(call()).rejects.toThrow('mine');
    });

    it.each(['aborts', 'throws'])('lets the same remote fetch again after a callback that %s', {
      skip: !hasGit,
    }, async action => {
      const root = await makeTmpDir('abort');
      const dir = path.join(root, 'repo');
      const source = await initRepository(dir, { initialHead: 'main' });
      // libgit2 reports the bytes it receives only every 100 KiB.
      await fs.writeFile(path.join(dir, 'file'), randomBytes(2_000_000));
      const index = source.index();
      index.addPath('file');
      const signature = { name: 'es-git', email: 'es-git@example.com' };
      source.commit(source.getTree(index.writeTree()), 'large', {
        updateRef: 'refs/heads/main',
        author: signature,
        committer: signature,
      });
      const url = await serveGitRepositories(root);
      const repo = await initRepository(await makeTmpDir('abort'));
      const remote = repo.createRemote('origin', `${url}/repo/.git`);
      const controller = new AbortController();
      const reason = new Error('no longer needed');
      const callbacks = {
        transferProgress: ({ receivedBytes }: { receivedBytes: number }) => {
          if (receivedBytes > 100 * 1024) {
            if (action === 'throws') {
              throw reason;
            }
            controller.abort(reason);
          }
        },
      };

      await expect(remote.fetch([], { fetch: { callbacks } }, controller.signal)).rejects.toThrow(reason.message);
      expect(repo.findReference('refs/remotes/origin/main')).toBeNull();

      await remote.fetch([]);
      await remote.prune();
      expect(repo.findReference('refs/remotes/origin/main')).not.toBeNull();
    });

    describe('that asks for a credential', () => {
      async function fetchWithCredential(
        credential: ((abort: () => void) => any) | Credential,
        onChallenge = (_: () => void) => {},
        onRequest = (_: () => void) => {}
      ) {
        const authorizations: Array<string | undefined> = [];
        const reason = new Error('no longer needed');
        const controller = new AbortController();
        const abort = () => controller.abort(reason);
        const { url } = await listen((req, res) => {
          authorizations.push(req.headers.authorization);
          onRequest(abort);
          res.writeHead(401, { 'WWW-Authenticate': 'Basic realm="es-git"' }).end();
          onChallenge(abort);
        });
        const repo = await openRepository(await useFixture('commits'));
        const fetched = repo
          .createRemote('origin', `${url}/repo.git`)
          .fetch(
            [],
            { fetch: { credential: typeof credential === 'function' ? () => credential(abort) : credential } },
            controller.signal
          );
        await expect(fetched).rejects.toBe(reason);
        return authorizations;
      }

      it('stops waiting for the answer', async () => {
        await fetchWithCredential(abort => {
          abort();
          return new Promise<null>(() => {});
        });
      });

      it('does not send an answer given after the abort', async () => {
        const authorizations = await fetchWithCredential(abort => {
          abort();
          return { type: 'Plain', username: 'user', password: 'secret' };
        });
        expect(authorizations).toEqual([undefined]);
      });

      it('does not send a fixed credential after the abort', async () => {
        const credential = { type: 'Plain', username: 'user', password: 'secret' } as const;
        const authorizations = await fetchWithCredential(credential, undefined, abort => abort());
        expect(authorizations).toEqual([undefined]);
      });

      it('does not ask after the abort', async () => {
        const credential = vi.fn();
        await fetchWithCredential(credential, abort => {
          // Gives the worker the time to queue its request while this thread is busy.
          const end = Date.now() + 300;
          while (Date.now() < end) {}
          abort();
        });
        await new Promise(resolve => setTimeout(resolve, 50));
        expect(credential).not.toHaveBeenCalled();
      });
    });
  });
});
