# 동기와 비동기 호출

아래 표에 있는 호출은 프로미스를 반환해요. `statuses()`, diff, 커밋, 체크아웃, 병합, 설정 읽기를 비롯한 나머지는 모두 동기로 실행되고 결과를 바로 돌려줘요.

| 프로미스를 반환하는 것 | |
| --- | --- |
| 함수 | `openRepository()`, `initRepository()`, `cloneRepository()`, `discoverRepository()` |
| `Remote` | `fetch()`, `push()`, `prune()`, `defaultBranch()` |
| `Submodule` | `init()`, `repoInit()`, `open()`, `reload()`, `sync()`, `update()`, `clone()` |

## 동기 호출은 이벤트 루프를 막아요

동기 호출이 실행되는 동안에는 같은 스레드의 타이머, 요청 핸들러, 다른 JavaScript 코드가 모두 멈춰요. CLI나 빌드 스크립트에서는 대개 문제가 없어요. 하지만 서버나 Electron 메인 프로세스에서는 파일이나 커밋을 많이 훑는 호출(`statuses()`, 큰 diff, 체크아웃, 긴 `revwalk()`)이 눈에 띄게 오래 걸릴 수 있어요.

이럴 때는 [`Worker`](https://nodejs.org/api/worker_threads.html)에서 실행하세요. `Repository` 같은 es-git 객체는 스레드 사이에 주고받을 수 없어요. 경로를 넘겨 워커 안에서 리포지토리를 열고, 결과는 일반 데이터로 돌려주세요.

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

프로미스를 반환하는 호출은 Node.js 스레드 풀에서 실행돼요. `fs`와 `dns.lookup()`도 같은 풀을 써요. [`UV_THREADPOOL_SIZE`](https://nodejs.org/api/cli.html#uv_threadpool_sizesize)를 따로 지정하지 않으면 스레드는 4개이고, 모두 쓰는 중이면 다음 호출은 자리가 날 때까지 기다려요.

## AbortSignal로 취소하기

프로미스를 반환하는 함수는 모두 마지막 인자로 `AbortSignal`을 받아요. **단, 아직 스레드를 기다리는 호출만 취소돼요.** 취소된 호출은 아무 일도 하지 않고, 프로미스는 이름이 `AbortError`인 에러로 거부돼요.

작업이 시작된 뒤에는 시그널을 중단해도 소용없어요. fetch는 끝까지 내려받아 레퍼런스를 갱신하고, 프로미스도 평소처럼 이행돼요.

다음 두 경우에도 취소되지 않아요.

- 이미 중단된 시그널을 넘긴 경우예요. 호출하기 전에 `signal.throwIfAborted()`로 확인하세요.
- 앞서 끝난 호출에 넘겼던 시그널을 다시 쓴 경우예요. 호출할 때마다 새 시그널을 만드세요.

es-git은 시그널의 `onabort` 속성을 덮어써요. 이벤트를 직접 받으려면 `addEventListener('abort', ...)`를 쓰세요.

### 진행 중인 fetch나 클론 멈추기

`transferProgress` 콜백에서 에러를 던지세요. 전송이 멈추고, 프로미스는 던진 에러로 거부돼요.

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

이 콜백은 객체를 받는 동안에만 호출돼서, 응답이 없는 연결은 끊지 못해요. 그럴 때 기다리는 것만이라도 그만두려면 프로미스와 시그널을 경쟁시키세요. fetch 자체는 백그라운드에서 계속돼요.

```ts
const aborted = new Promise<never>((_, reject) => {
  signal.addEventListener('abort', () => reject(signal.reason), { once: true });
});
await Promise.race([remote.fetch(['main']), aborted]);
```
