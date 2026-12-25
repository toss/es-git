# Sync and Async Calls

The calls in this table return a promise. Everything else runs synchronously and returns its result directly, including `statuses()`, diffs, commits, checkouts, merges and reading config.

| Returns a promise | |
| --- | --- |
| Functions | `openRepository()`, `initRepository()`, `cloneRepository()`, `discoverRepository()` |
| `Remote` | `fetch()`, `push()`, `prune()`, `defaultBranch()` |
| `Submodule` | `init()`, `repoInit()`, `open()`, `reload()`, `sync()`, `update()`, `clone()` |

## Synchronous Calls Block the Event Loop

While a synchronous call runs, no timer, request handler or other JavaScript on the same thread runs. This is usually fine in a CLI or a build script. In a server or an Electron main process, a call that visits many files or commits (`statuses()`, a large diff, a checkout, a long `revwalk()`) can be long enough to notice.

In that case, run the work in a [`Worker`](https://nodejs.org/api/worker_threads.html). es-git objects such as `Repository` cannot be sent between threads, so send the path, open the repository inside the worker and send plain data back.

```js
// status-worker.mjs
import { parentPort, workerData } from 'node:worker_threads';
import { openRepository } from 'es-git';

const repo = await openRepository(workerData.path);
const paths = [...repo.statuses()].map(entry => entry.path());
parentPort.postMessage(paths);
```

```js
// main.mjs
import { once } from 'node:events';
import { Worker } from 'node:worker_threads';

const worker = new Worker(new URL('./status-worker.mjs', import.meta.url), {
  workerData: { path: '/path/to/repo' },
});
const [paths] = await once(worker, 'message');
```

Calls that return a promise do their work on Node.js's thread pool, which `fs` and `dns.lookup()` also use. It has 4 threads unless you set [`UV_THREADPOOL_SIZE`](https://nodejs.org/api/cli.html#uv_threadpool_sizesize), so further calls wait until a thread is free.

## Cancelling with an AbortSignal

Every function that returns a promise takes an `AbortSignal` as its last argument. **It only cancels a call that is still waiting for a thread.** Such a call does nothing, and its promise rejects with an error named `AbortError`.

Once the work has started, aborting the signal has no effect. A fetch keeps downloading and updates its references, and its promise resolves as usual.

Two more cases have no effect:

- The signal was already aborted when you passed it. Call `signal.throwIfAborted()` first.
- The signal was passed to an earlier call that has finished. Use a new signal for each call.

es-git also sets the signal's `onabort` property. To listen for the event yourself, use `addEventListener('abort', ...)`.

### Stopping a Running Fetch or Clone

Throw from the `transferProgress` callback. The transfer stops and the promise rejects with the error you threw.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');
const signal = AbortSignal.timeout(30_000);

await remote.fetch(['main'], {
  fetch: {
    callbacks: {
      transferProgress: () => signal.throwIfAborted(),
    },
  },
});
```

The callback only runs while objects are arriving, so this does not interrupt a connection that has stalled. To stop waiting in that case, race the promise against the signal. The fetch itself continues in the background.

```ts
const aborted = new Promise<never>((_, reject) => {
  signal.addEventListener('abort', () => reject(signal.reason), { once: true });
});
await Promise.race([remote.fetch(['main']), aborted]);
```
