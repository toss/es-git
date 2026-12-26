# 호환성

es-git 1.0부터 무엇을 믿고 써도 되는지, 메이저 버전이 바뀌지 않아도 무엇이 달라질 수 있는지 정리했어요.

## 버전

es-git은 [유의적 버전](https://semver.org/lang/ko/)을 따라요. 문서에 있는 API를 이 페이지에서 설명하는 대로 쓴 코드라면, 그 코드를 깨뜨리는 변경은 메이저 버전에서만 해요. 문서와 다르게 동작하는 부분은 어느 버전에서든 바로잡을 수 있어요.

마이너 버전에서는 이런 것이 추가될 수 있어요.

- 함수, 메서드, 옵션
- 결과 객체와 콜백 인자의 필드
- `GitErrorCode`, `PullStatus`, `DeltaType` 같은 유니언의 값
- 지금은 아무것도 반환하지 않는 메서드의 반환 값

그래서 유니언을 `switch`로 나눌 때는 `default`를 꼭 두세요. 모든 값을 처리했는지 TypeScript로 검사하는 코드도 피하는 게 좋아요.

```ts
const { status } = await repo.pull();
switch (status) {
  case 'UpToDate':
    break;
  case 'Conflict':
    console.log('충돌을 먼저 해결하세요');
    break;
  default:
    console.log(`Pull 완료: ${status}`);
}
```

결과 객체 전체가 정확히 같은지 비교하지 말고, 필요한 필드만 읽으세요.

## 에러

에러는 `code`로 구분하세요. 다른 필드는 [`isGitError()`](../reference/Error/isGitError.md), [`isPushRejectedError()`](../reference/Error/isPushRejectedError.md), [`isPullConflictError()`](../reference/Error/isPullConflictError.md)로 확인한 뒤에 읽으면 돼요. `message`는 사람이 읽는 문장이라 어느 버전에서든 바뀔 수 있으니 파싱하지 마세요.

`GitError`의 코드는 대부분 libgit2에서 와요. 마이너 버전에서 libgit2를 업데이트하면 같은 실패가 다른 코드로 나올 수 있어요. 그럴 때는 릴리스 노트에 적어 둘게요.

원인을 더 자세히 알 수 없다는 뜻의 값이 세 가지 있어요. `code`의 `'GenericError'`와 `'GenericFailure'`, `errorClass`의 `'None'`이에요. 이런 에러는 마이너 버전에서 더 구체적인 값으로 바뀔 수 있으니, 이 세 값이 나올 거라고 기대하는 코드는 쓰지 마세요.

전체 코드 목록은 [에러 처리](./error-handling.md)에 있어요.

## 옵션

es-git은 모르는 이름의 옵션을 무시해요. 하지만 여기에 기대지는 마세요. 나중에는 에러가 되거나, 그 이름에 새로운 의미가 생길 수 있어요.

프로미스를 반환하는 함수는 아는 옵션이 엉뚱한 단계에 있으면 지금도 `InvalidArg` 에러를 던져요. `credential`을 `fetch` 안이 아니라 옆에 쓴 경우가 그래요. `proxy`의 `url`과 `auto`는 예외라서 에러 없이 무시해요. [옵션과 시그널](./async.md#옵션과-시그널)을 참고하세요.

## 지원하는 버전

| | 최소 버전 | 최소 버전을 올릴 수 있는 때 |
| --- | --- | --- |
| Node.js | 20 | 메이저 버전 |
| TypeScript | 5.2 | 마이너 버전 |
| `@types/node` | 20의 최신 업데이트 | 마이너 버전 |

`using` 선언은 Node.js 24부터 그대로 쓸 수 있어요. TypeScript가 이전 문법으로 컴파일한다면 Node.js 20.4부터 동작해요. 그 밖에는 [`close()`](../reference/Repository/Methods/close.md)를 호출하세요.

## 타입

es-git의 객체는 es-git만 만들어요. 클래스를 직접 생성하거나, 상속하거나, `implements`로 구현하지 마세요. 메서드가 하나만 추가돼도 그 클래스가 깨져요. 함수에 클래스의 일부만 필요하다면 그 부분만 받으세요. 그러면 테스트에서 평범한 객체를 넘길 수 있어요.

```ts
import type { Repository } from 'es-git';

export function isIdle(repo: Pick<Repository, 'state'>) {
  return repo.state() === 'Clean';
}

isIdle({ state: () => 'Clean' });
```

타입에 선언된 것만 쓰세요. 런타임에는 `ObjectType`이나 `FetchRemoteTask` 같은 객체도 보이지만 API가 아니에요. `'Commit'`처럼 문자열을 그대로 쓰면 돼요.

## 객체 ID

객체 ID는 16진수 문자열이에요. 비교하고, 저장하고, es-git에 다시 넘기는 데 쓰세요. 길이는 정해져 있다고 가정하지 마세요.

## 동기 메서드와 콜백

동기 메서드는 계속 동기로 남아요. 비동기 버전이 생긴다면 다른 이름으로 추가돼요. 어떤 호출이 프로미스를 반환하는지는 [동기와 비동기 호출](./async.md)에 있어요.

콜백에서는 타입이 허용하는 값만 반환하세요. 지금은 무시되는 값이라도 나중을 위해 남겨 둔 거예요.

## 실험 기능

타입과 레퍼런스에 `@experimental`이라고 표시된 기능은 마이너 버전에서 바뀌거나 없어질 수 있어요. 지금은 [스파스 체크아웃](./sparse-checkout.md)이 여기에 해당해요.

- [`sparseCheckoutSet()`](../reference/Repository/Methods/sparseCheckoutSet.md), [`sparseCheckoutAdd()`](../reference/Repository/Methods/sparseCheckoutAdd.md), [`sparseCheckoutReapply()`](../reference/Repository/Methods/sparseCheckoutReapply.md), [`sparseCheckoutDisable()`](../reference/Repository/Methods/sparseCheckoutDisable.md), [`sparseCheckoutList()`](../reference/Repository/Methods/sparseCheckoutList.md), [`isSparseCheckout()`](../reference/Repository/Methods/isSparseCheckout.md)와 그 반환 값
- [`cloneRepository()`](../reference/Repository/cloneRepository.md)의 `sparseCheckout` 옵션
- 에러 코드 `'SparseCheckout'`, 그리고 스파스 체크아웃에서 이 에러를 던지는 다른 메서드의 범위

## 약속하지 않는 것

- **중단되는 지점.** 중단한 호출이 무엇을 남길 수 있는지는 [가이드](./async.md#abortsignal로-취소하기)에 있지만, 정확히 어느 단계에서 멈추는지는 정해져 있지 않아요.
- **콜백이 호출되는 횟수.** 진행 상황 콜백은 지금보다 자주, 또는 드물게 호출될 수 있어요.
- **목록의 순서.** 레퍼런스에 순서가 적혀 있지 않다면 바뀔 수 있어요. 순서가 중요하면 직접 정렬하세요.
- **libgit2.** 어느 버전에서든 libgit2가 바뀔 수 있고, libgit2가 스스로 정하는 동작도 함께 달라질 수 있어요.

## 리포지토리를 동시에 사용하기

어떤 호출은 JavaScript가 계속 실행되는 동안 다른 스레드에서 일해요. 프로미스가 끝날 때까지는 이렇게 하세요.

- `pull()`: 그 `Repository`를 아예 쓰지 마세요. [`pull()`](../reference/Repository/Methods/pull.md)을 참고하세요.
- `fetch()`, `push()`, `prune()`, `defaultBranch()`: 그 리포지토리의 설정을 바꾸지 마세요. [리모트를 Fetch 하기](./remote.md#리모트를-fetch-하기)를 참고하세요.

es-git 객체는 `Worker`로 보낼 수 없어요. [동기와 비동기 호출](./async.md#동기-호출은-이벤트-루프를-막아요)의 예제처럼 워커 안에서 리포지토리를 다시 여세요.
