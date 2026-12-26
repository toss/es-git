import { pbkdf2 } from 'node:crypto';
import { getEventListeners } from 'node:events';
import fs from 'node:fs/promises';
import path from 'node:path';
import { promisify } from 'node:util';
import { describe, expect, it, vi } from 'vitest';
import { cloneRepository, discoverRepository, initRepository, openRepository } from '../index';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

/** Keep every libuv thread busy, so that a task started next stays queued until this settles. */
function occupyThreadPool() {
  const size = Number(process.env.UV_THREADPOOL_SIZE ?? 4);
  return Promise.all(Array.from({ length: size }, () => promisify(pbkdf2)('es-git', 'salt', 300_000, 64, 'sha512')));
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
      discoverRepository: () => discoverRepository(source, signal),
      cloneRepository: () => cloneRepository(source, path.join(tmp, 'clone'), null, signal),
      pull: () => repo.pull({ remote: 'origin', branch: 'main' }, signal),
      fetch: () => remote.fetch([], null, signal),
      push: () => remote.push(['refs/heads/main'], null, signal),
      prune: () => remote.prune(null, signal),
      defaultBranch: () => remote.defaultBranch(null, signal),
      submoduleInit: () => submodule.init(false, signal),
      submoduleRepoInit: () => submodule.repoInit(true, signal),
      submoduleOpen: () => submodule.open(signal),
      submoduleReload: () => submodule.reload(false, signal),
      submoduleSync: () => submodule.sync(signal),
      submoduleUpdate: () => submodule.update(true, null, signal),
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

    const occupied = occupyThreadPool();
    const queued = ['a', 'b'].map(name => initRepository(path.join(tmp, name), null, signal));
    controller.abort();

    for (const result of await Promise.allSettled(queued)) {
      expect(result).toMatchObject({ status: 'rejected', reason: { name: 'AbortError' } });
    }
    await occupied;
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
});
