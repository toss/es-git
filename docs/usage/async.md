# Sync and Async Calls

The calls in this table return a promise. Everything else runs synchronously and returns its result directly, including `statuses()`, diffs, commits, checkouts, merges and reading config.

| Returns a promise | |
| --- | --- |
| Functions | `openRepository()`, `initRepository()`, `cloneRepository()`, `discoverRepository()` |
| `Repository` | `pull()` |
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

## Options and the Signal

Every function that returns a promise takes its options object second to last and an `AbortSignal` last. To pass a signal without options, put `null` in their place. `Submodule.open()` and `Submodule.sync()` have no options yet, so they accept only `null` or `undefined` there.

```ts
await remote.fetch(['main'], { fetch: { depth: 1 } }, signal);
await submodule.update({ init: true }, signal);
await submodule.sync(null, signal);
```

These mistakes throw an `InvalidArg` error at once, before a promise is returned:

- A signal in place of the options, or options in place of the signal.
- A `signal` key anywhere in the options, as in the web `fetch()`. The signal is always its own argument.
- A boolean or another value that is not an object in place of the options.
- An option at the wrong level, such as `credential` next to `fetch` instead of inside it, or `credential` inside `callbacks`. The message shows where it goes.

## Cancelling with an AbortSignal

Every function that returns a promise takes an `AbortSignal` as its last argument. When you abort it, the promise rejects with the signal's `reason`, which is an error named `AbortError`, or `TimeoutError` with `AbortSignal.timeout()`, unless you pass your own. You can pass the same signal to several calls.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', null, AbortSignal.timeout(30_000));
```

- A call whose signal is already aborted, or that is still waiting for a thread, does nothing.
- A running `cloneRepository()`, `fetch()`, `push()`, `pull()`, `Submodule.update()` or `Submodule.clone()` stops at the next message from the server or the next step of its own work. This needs no callback.
- While one of these waits for a promise that your callback returned, an abort ends the wait, [with a few exceptions](./remote.md#following-the-progress).
- `defaultBranch()` stops only while it waits for one of your callbacks.
- The other calls are short, and run to their end once started.

If the work finishes before it can stop, the promise resolves as usual. If it fails for another reason, the promise rejects with that error.

### What an Aborted Call Leaves Behind

| Call | State |
| --- | --- |
| `cloneRepository()` | The new directory is removed. With `recursive`, aborting while submodules are updated leaves the cloned repository and the submodules done so far. |
| `fetch()` | References are not updated while objects are still being downloaded. |
| `pull()` | Your branch and files are unchanged. The remote-tracking branch may be updated. A merge or rebase that has begun is finished. |
| `push()` | The remote is unchanged. Once all objects are sent, the push can no longer be stopped and the promise settles with its result. |
| `Submodule.update()`, `Submodule.clone()` | Files in the submodule's directory stay. Call the same method again to continue. |

### What Cannot Be Stopped

libgit2 gives no chance to stop in these cases, so the promise settles only when they are over:

- Resolving the host name, connecting, and waiting for a server that sends nothing.
- Writing files in a checkout, once the list of changed files is complete.
- Setting up the sparse checkout of a clone with `sparseCheckout`, which starts once all data is received.
- Copying objects when you clone from a local path. Use a `file://` URL to be able to stop it.

To stop waiting for a silent server, race the promise against the signal. The call goes on in the background and keeps its thread until the connection ends.

```ts
const signal = AbortSignal.timeout(30_000);
const aborted = new Promise<never>((_, reject) => {
  signal.addEventListener('abort', () => reject(signal.reason), { once: true });
});
await Promise.race([remote.fetch(['main'], null, signal), aborted]);
```
