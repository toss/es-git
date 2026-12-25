# close

리포지토리를 닫고 열린 파일, 메모리 맵, 캐시처럼 리포지토리가 쥐고 있는 자원을 해제해요.

닫지 않으면 리포지토리와 거기서 얻은 객체를 아무도 참조하지 않게 된 뒤에 가비지 컬렉터가 해제해요. 그 시점은
정할 수 없어요. 한 프로세스에서 리포지토리를 많이 열거나, Windows에서 디렉터리를 지우거나 옮기려면 직접 닫으세요.

- 닫은 뒤에 리포지토리를 쓰거나, 거기서 얻은 커밋, 리모트, 이터레이터 등의 객체를 쓰면 `the repository is closed`
  에러가 발생해요. 비동기 메서드는 이 에러로 거부돼요.
- fetch나 콜백에서 `close()`를 호출한 메서드처럼 이미 실행 중인 작업은 끝까지 진행돼요. 리포지토리는 그 뒤에 해제돼요.
- 복사된 값은 계속 읽을 수 있어요. 문자열, 일반 객체, `TreeEntry`, `StatusEntry`, `ReflogEntry`, `StashEntry`,
  `DiffDelta`, `DiffFile`, `DiffStats`, `Mailmap`, `Worktree`가 여기에 해당해요. `mergeTrees()`의 결과처럼 메모리에만 있는
  인덱스도 계속 쓸 수 있어요.
- 따로 연 리포지토리는 경로가 같아도 영향을 받지 않아요. 열린 팩 파일은 함께 쓰기 때문에 마지막 리포지토리를 닫을 때 닫혀요.
- 여러 번 닫아도 괜찮아요.

`using` 선언에서 쓸 수 있도록 `[Symbol.dispose]()`도 같은 일을 해요.

## 시그니처

```ts
class Repository {
  close(): void;
}
```

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./repo');
try {
  console.log(repo.head().target());
} finally {
  repo.close();
}
```

`using` 선언을 쓰면 이렇게 돼요.

```ts
using repo = await openRepository('./repo');
console.log(repo.head().target());
```
