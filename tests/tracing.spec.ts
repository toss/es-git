import { afterEach, describe, expect, it, vi } from 'vitest';
import { initRepository, type TraceLevel, traceClear, traceSet } from '../index';
import { isTarget } from './env';
import { createRejectingServer } from './http-server';
import { makeTmpDir } from './tmp';

/**
 * Sends requests, and returns once every message of the first one has arrived. A message can arrive after the promise of
 * its request settled, but not after the server, which runs on this thread too, has answered another request.
 */
async function sendRequests() {
  const { url } = await createRejectingServer();
  const repo = await initRepository(await makeTmpDir('tracing'));
  const remote = repo.createRemote('origin', `${url}/repo.git`);
  await expect(remote.fetch([])).rejects.toThrow();
  await expect(remote.fetch([])).rejects.toThrow();
}

// libgit2 traces little more than its own HTTP client, which it does not use on Windows.
describe.skipIf(isTarget('win32'))('tracing', () => {
  afterEach(() => traceClear());

  it.each<{ level: TraceLevel; levels: TraceLevel[] }>([
    { level: 'Trace', levels: ['Debug', 'Trace'] },
    { level: 'Debug', levels: ['Debug'] },
    { level: 'None', levels: [] },
  ])('gives the messages of the levels $levels with $level', async ({ level, levels }) => {
    const given = new Set<TraceLevel>();
    traceSet(level, x => given.add(x));

    await sendRequests();

    expect([...given].sort()).toEqual(levels);
  });

  it('gives the text of a message', async () => {
    const callback = vi.fn();
    traceSet('Trace', callback);

    await sendRequests();

    const request = expect.stringMatching(/GET \/repo\.git\/info\/refs\?service=git-upload-pack HTTP\/1\.1/);
    expect(callback).toHaveBeenCalledWith('Trace', request);
  });

  it('calls only the last callback, and none after traceClear', async () => {
    const [first, second] = [vi.fn(), vi.fn()];
    traceSet('Trace', first);
    traceSet('Trace', second);
    await sendRequests();
    expect(second).toHaveBeenCalled();

    traceClear();
    // Messages from before `traceClear` can still arrive during these requests.
    await sendRequests();
    second.mockClear();
    await sendRequests();
    expect(second).not.toHaveBeenCalled();
    expect(first).not.toHaveBeenCalled();
  });
});
