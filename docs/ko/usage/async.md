# 동기와 비동기 호출

아래 표에 있는 호출은 프로미스를 반환해요. `statuses()`, diff, 커밋, 체크아웃, 병합, 설정 읽기를 비롯한 나머지는 모두 동기로 실행되고 결과를 바로 돌려줘요.

| 프로미스를 반환하는 것 | |
| --- | --- |
| 함수 | `openRepository()`, `initRepository()`, `cloneRepository()`, `discoverRepository()` |
| `Repository` | `pull()` |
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

## 옵션과 시그널

프로미스를 반환하는 함수는 모두 끝에서 두 번째 인자로 옵션 객체를, 마지막 인자로 `AbortSignal`을 받아요. 옵션 없이 시그널만 넘기려면 옵션 자리에 `null`을 넣으세요. `Submodule.open()`과 `Submodule.sync()`는 아직 옵션이 없어서 그 자리에 `null`이나 `undefined`만 받아요.

```ts
await remote.fetch(['main'], { fetch: { depth: 1 } }, signal);
await submodule.update({ init: true }, signal);
await submodule.sync(null, signal);
```

다음과 같은 실수는 프로미스를 반환하기 전에 바로 `InvalidArg` 에러를 던져요.

- 옵션 자리에 시그널을 넘기거나, 시그널 자리에 옵션을 넘긴 경우
- 웹의 `fetch()`처럼 옵션 안 어디든 `signal`을 넣은 경우. 시그널은 항상 별도의 인자로 넘겨요.
- 옵션 자리에 불리언처럼 객체가 아닌 값을 넘긴 경우
- 옵션을 다른 단계에 쓴 경우. 예를 들어 `credential`을 `fetch` 안이 아니라 옆에 쓰거나, `callbacks` 안에 쓴 경우예요. 에러 메시지에 올바른 위치가 나와요.

## AbortSignal로 취소하기

프로미스를 반환하는 함수는 모두 마지막 인자로 `AbortSignal`을 받아요. 시그널을 중단하면 프로미스는 시그널의 `reason`으로 거부돼요. `reason`을 따로 넘기지 않으면 이름이 `AbortError`인 에러이고, `AbortSignal.timeout()`이라면 `TimeoutError`예요. 같은 시그널을 여러 호출에 넘겨도 돼요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', null, AbortSignal.timeout(30_000));
```

- 이미 중단된 시그널을 넘겼거나 아직 스레드를 기다리는 호출은 아무 일도 하지 않아요.
- 실행 중인 `cloneRepository()`, `fetch()`, `push()`, `pull()`, `Submodule.update()`, `Submodule.clone()`은 서버에서 다음 메시지를 받거나 다음 단계로 넘어갈 때 멈춰요. 콜백을 넘기지 않아도 돼요.
- 이 호출들이 콜백이 반환한 프로미스를 기다리는 중이라면, 중단했을 때 더 기다리지 않아요. [몇 가지 예외](./remote.md#진행-상황-확인하기)가 있어요.
- `defaultBranch()`는 넘긴 콜백의 답을 기다리는 동안에만 멈춰요.
- 나머지 호출은 짧아서, 시작하면 끝까지 실행돼요.

멈추기 전에 작업이 끝나면 프로미스는 평소처럼 이행돼요. 다른 이유로 실패하면 그 오류로 거부돼요.

### 중단한 뒤에 남는 것

| 호출 | 상태 |
| --- | --- |
| `cloneRepository()` | 새로 만든 디렉터리를 지워요. `recursive`를 켜고 서브모듈을 업데이트하는 중에 중단하면, 클론한 리포지토리와 그때까지 끝난 서브모듈은 남아요. |
| `fetch()` | 객체를 내려받는 중이었다면 레퍼런스를 갱신하지 않아요. |
| `pull()` | 브랜치와 파일은 그대로예요. 리모트 추적 브랜치는 갱신됐을 수 있어요. 이미 시작한 병합이나 리베이스는 끝까지 진행돼요. |
| `push()` | 리모트는 그대로예요. 객체를 다 보낸 뒤에는 멈출 수 없고, 프로미스는 푸시 결과대로 끝나요. |
| `Submodule.update()`, `Submodule.clone()` | 서브모듈 디렉터리의 파일은 그대로 남아요. 이어서 하려면 같은 메서드를 다시 호출하세요. |

### 멈출 수 없는 작업

다음 작업은 libgit2가 멈출 방법을 제공하지 않아요. 프로미스는 이 작업이 끝나야 결정돼요.

- 호스트 이름을 찾거나, 연결하거나, 아무것도 보내지 않는 서버를 기다리는 작업
- 체크아웃에서 바뀐 파일 목록을 다 만든 뒤에 파일을 쓰는 작업
- `sparseCheckout`으로 클론할 때 데이터를 다 받은 뒤에 스파스 체크아웃을 설정하는 작업
- 로컬 경로에서 클론할 때 객체를 복사하는 작업. 멈출 수 있게 하려면 `file://` URL을 쓰세요.

응답이 없는 서버를 그만 기다리려면 프로미스와 시그널을 경쟁시키세요. 호출은 백그라운드에서 계속되고, 연결이 끝날 때까지 스레드를 차지해요.

```ts
const signal = AbortSignal.timeout(30_000);
const aborted = new Promise<never>((_, reject) => {
  signal.addEventListener('abort', () => reject(signal.reason), { once: true });
});
await Promise.race([remote.fetch(['main'], null, signal), aborted]);
```
