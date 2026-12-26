# 스파스 체크아웃

::: warning 실험 기능
스파스 체크아웃은 실험 기능이에요. 마이너 릴리스에서 API가 바뀔 수 있어요.

`statuses()`에 `renamesIndexToWorkdir`을 켜면, 새 파일의 내용이 비슷할 때 체크아웃 밖의 파일이 이름이 바뀐 것으로 나올 수
있어요.
:::

스파스 체크아웃은 리포지토리의 일부 디렉터리만 작업 디렉터리에 체크아웃해요. CI나, 큰 모노레포의 패키지 하나만 읽고 그 안에서
커밋하는 도구처럼 패키지 하나만 필요할 때 유용해요.

es-git은 git의 콘(cone) 모드를 지원해요. `git sparse-checkout set --cone`과 같은 상태를 써요. 설정의
`core.sparseCheckout`과 `core.sparseCheckoutCone`, `info/sparse-checkout` 패턴 파일, 그리고 체크아웃 밖에 있는 모든
인덱스 엔트리의 skip-worktree 비트예요. 그래서 es-git으로 설정한 스파스 체크아웃을 git CLI로 쓸 수 있고, 반대도 마찬가지예요.

디렉터리 목록이 주어지면 다음 파일이 체크아웃돼요.

- 리포지토리 루트에 있는 모든 파일
- 목록에 있는 디렉터리의 각 상위 디렉터리에 바로 들어 있는 파일 (`packages/app`이면 `packages/package.json`)
- 목록에 있는 각 디렉터리 아래의 모든 파일

## 스파스 체크아웃으로 클론하기

[`cloneRepository()`](../reference/Repository/cloneRepository.md)에 `sparseCheckout`을 넘기면 주어진 디렉터리만
체크아웃해요. 히스토리는 전부 가져오고, 작업 디렉터리만 스파스해요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  sparseCheckout: ['packages/app'],
});
```

빈 배열을 넘기면 루트에 있는 파일만 체크아웃해요. `sparseCheckout`은 `bare`나 `recursive`와 함께 쓸 수 없어요.

## 기존 리포지토리에 설정하기

[`sparseCheckoutSet()`](../reference/Repository/Methods/sparseCheckoutSet.md)은 디렉터리 목록을 바꾸고,
[`sparseCheckoutAdd()`](../reference/Repository/Methods/sparseCheckoutAdd.md)는 목록에 추가하고,
[`sparseCheckoutList()`](../reference/Repository/Methods/sparseCheckoutList.md)는 목록을 돌려줘요.
[`isSparseCheckout()`](../reference/Repository/Methods/isSparseCheckout.md)는 es-git과 git 중 누가 설정했든 스파스
체크아웃이 켜져 있는지 알려줘요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
repo.sparseCheckoutSet(['packages/app']);
repo.sparseCheckoutAdd(['packages/shared']);

console.log(repo.isSparseCheckout()); // true
console.log(repo.sparseCheckoutList()); // ["packages/app", "packages/shared"]
```

디렉터리는 리포지토리 루트 기준의 상대 경로이고 `/`로 구분해요. 절대 경로, 빈 문자열, `\`를 쓴 경로, `.`이나 `..`
세그먼트가 있는 경로는 거부해요. 끝의 슬래시와 중복은 제거하고, 목록의 다른 디렉터리 안에 있는 디렉터리는 빼요.

git처럼, 체크아웃 밖으로 나가는 파일에 로컬 변경이 있으면 지우지 않아요. 그런 파일은 `keptPaths`로 돌려줘요. 변경을
커밋하거나 버린 다음 [`sparseCheckoutReapply()`](../reference/Repository/Methods/sparseCheckoutReapply.md)를 호출하면
지워져요.

```ts
const { keptPaths } = repo.sparseCheckoutSet(['packages/app']);
if (keptPaths.length > 0) {
  console.warn('Left in the working directory because of local changes:', keptPaths);
}
```

이 메서드가 실행되는 동안 다른 프로그램이 저장한 파일도 남겨 둬요. 파일마다 지우기 직전에 다시 확인하거든요. 확인하고
지우는 그 짧은 순간에 저장한 내용만 사라지고, 이건 git도 마찬가지예요.

다른 프로세스가 잠금을 잡고 있는 경우처럼 이 메서드가 중간에 실패하면 다시 호출하세요. 파일은 마지막에 지우기 때문에,
스파스 체크아웃은 이미 켜졌는데 그 밖의 파일이 아직 남아 있을 수 있어요.

리베이스가 진행 중일 때는 스파스 체크아웃을 끌 수만 있고, 설정하거나 바꿀 수는 없어요.

설정은 `extensions.worktreeConfig`가 켜져 있으면 `config.worktree`에 쓰고(git은 스파스 체크아웃을 설정할 때 이 확장을
켜요), 아니면 리포지토리 설정에 써요. es-git은 이 확장을 직접 켜지 않아요. 연결된 워크트리가 있는 리포지토리에서는 리포지토리
설정을 모든 워크트리가 함께 쓰기 때문에 이 확장이 꼭 필요해요.

## 읽고 커밋하기

[`statuses()`](../reference/Repository/Methods/statuses.md),
[`getStatusFile()`](../reference/Repository/Methods/getStatusFile.md),
[`findStatusFile()`](../reference/Repository/Methods/findStatusFile.md)는 체크아웃 밖의 파일을 삭제됐다고 보고하지 않아요.
[`addAll()`](../reference/Index/Methods/addAll.md), [`updateAll()`](../reference/Index/Methods/updateAll.md),
[`removeAll()`](../reference/Index/Methods/removeAll.md)은 그런 파일을 건너뛰기 때문에, 커밋해도 `HEAD`에 있는 그대로
남아요.

```ts
const index = repo.index();
index.addAll(['*']);
index.write();

const signature = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
repo.commit(repo.getTree(index.writeTree()), 'update app', {
  updateRef: 'HEAD',
  author: signature,
  committer: signature,
  parents: [repo.head().target()!],
});
```

인덱스를 읽은 뒤에 git CLI 같은 다른 프로세스가 스파스 체크아웃을 바꾸면, 이 세 메서드는 잘못된 파일을 스테이징하지 않도록
`SparseCheckout` 에러를 던져요. 예전 인덱스로 그 변경을 덮어쓰게 되는 [`write()`](../reference/Index/Methods/write.md),
`apply()`, `checkoutIndex()`, `stashApply()`, `stashPop()`, `Submodule.addToIndex()`, `Submodule.addFinalize()`와
`refresh: false`를 쓴 `checkoutHead()`, `checkoutTree()`도 마찬가지예요. 먼저 `repo.index().read(true)`를 호출하세요. 아직 쓰지 않은 인덱스 변경은 버려져요.

체크아웃 메서드, `statuses()`, `getStatusFile()`, `diffIndexToWorkdir()`, `diffTreeToWorkdirWithIndex()`와 스파스 체크아웃
메서드는 다른 프로세스가 인덱스를 바꿨으면 인덱스를 다시 읽어요. 이때 아직 쓰지 않은 인덱스 변경이 있으면 변경을 버리지 않고
`SparseCheckout` 에러를 던져요.

## 끄기

[`sparseCheckoutDisable()`](../reference/Repository/Methods/sparseCheckoutDisable.md)은 모든 파일을 다시 체크아웃하고
`core.sparseCheckout`을 `false`로 설정해요.

```ts
repo.sparseCheckoutDisable();
console.log(repo.isSparseCheckout()); // false
```

## 자리를 차지한 파일

체크아웃할 디렉터리를 늘려도 파일을 덮어쓰지 않아요. 제외된 파일이 작업 디렉터리에 다시 있으면 그대로 두고, 바뀐
파일이면 [`statuses()`](../reference/Repository/Methods/statuses.md)가 보고해요. 디렉터리가 들어갈 자리에 `docs` 같은
파일이 있어도 그대로 두고 `keptPaths`에 넣어요. 이때 그 디렉터리는 아직 체크아웃하지 않아요. 파일을 옮긴 다음
`sparseCheckoutReapply()`를 호출하세요. `sparseCheckoutDisable()`은 이 경우에 에러를 던져요.

## 제한 사항

- **패턴 파일이 있어야 해요.** 스파스 체크아웃이 켜져 있는데 `info/sparse-checkout` 파일이 없으면
  `sparseCheckoutList()`, `sparseCheckoutAdd()`, `sparseCheckoutReapply()`가 `SparseCheckout` 에러를 던져요.

- **콘 모드만 지원해요.** 논콘(non-cone) 모드(`git sparse-checkout set --no-cone`)이거나 패턴 파일이 콘 모드 형식이
  아니면 `sparseCheckoutList()`, `sparseCheckoutAdd()`, `sparseCheckoutReapply()`가 "non-cone sparse checkout is not
  supported" 에러를 던져요. `sparseCheckoutSet()`은 이를 콘 모드 체크아웃으로 바꿔요.
- **스파스 체크아웃을 무시하는 작업은 에러를 던져요.** libgit2는 작업 디렉터리를 갱신할 때 스파스 체크아웃을 따르지 않아서,
  스파스 체크아웃이 켜져 있으면 다음 작업이 에러를 던져요. [`merge()`](../reference/Repository/Methods/merge.md),
  [`pull()`](../reference/Repository/Methods/pull.md), `inMemory`를 켜지 않은 [`rebase()`](../reference/Repository/Methods/rebase.md),
  [`openRebase()`](../reference/Repository/Methods/openRebase.md),
  [`cherrypick()`](../reference/Repository/Methods/cherrypick.md), [`revert()`](../reference/Repository/Methods/revert.md),
  [`stashSave()`](../reference/Repository/Methods/stashSave.md), [`stashApply()`](../reference/Repository/Methods/stashApply.md),
  [`stashPop()`](../reference/Repository/Methods/stashPop.md), 그리고 `force`나 `recreateMissing`을 켠
  [`checkoutHead()`](../reference/Repository/Methods/checkoutHead.md),
  [`checkoutIndex()`](../reference/Repository/Methods/checkoutIndex.md),
  [`checkoutTree()`](../reference/Repository/Methods/checkoutTree.md)예요. `checkoutIndex()`와 `checkoutTree()`는 `targetDir`와
  상관없이 인덱스나 트리가 체크아웃 밖의 파일을 추가하거나 바꿔도 에러를 던져요. `checkoutTree()`는 트리가 스테이징한 변경이 있는 그런 파일을
  삭제하거나, 그런 파일이 있는 디렉터리의 자리에 파일을 둬도 에러를 던져요.
  [`apply()`](../reference/Repository/Methods/apply.md)는 diff가 그런 파일을 건드리거나 그런 파일이 있는 디렉터리의
  자리에 파일을 추가하면 에러를 던져요. 이 작업이
  필요하면 먼저 `sparseCheckoutDisable()`을 호출하세요.
- **서브모듈의 스파스 체크아웃은 일부만 지원해요.** 서브모듈에 스파스 체크아웃이 켜져 있을 때 새 커밋이 그 밖의 파일을
  추가하거나 바꾸면, 또는 `force`나 `recreateMissing`을 켜면
  [`Submodule.update()`](../reference/Submodule/Methods/update.md)가 에러를 던져요. 이때는 `git submodule update`를 쓰세요.
- **diff는 제외된 파일을 삭제됐다고 보고해요.** libgit2가 [libgit2#5813](https://github.com/libgit2/libgit2/issues/5813)을
  고치기 전까지 [`diffIndexToWorkdir()`](../reference/Repository/Methods/diffIndexToWorkdir.md)와
  [`diffTreeToWorkdir()`](../reference/Repository/Methods/diffTreeToWorkdir.md)는 체크아웃 밖의 모든 파일을 삭제됐다고
  보고해요. `pathspecs`로 diff를 체크아웃된 디렉터리로 제한하세요.

  ```ts
  const diff = repo.diffIndexToWorkdir(undefined, { pathspecs: repo.sparseCheckoutList() });
  ```

  이 pathspec에는 루트에 있는 파일과 상위 디렉터리에 바로 들어 있는 파일이 포함되지 않아요. 그 파일들도 보려면 대신
  skip-worktree 엔트리의 삭제를 건너뛰세요.

  ```ts
  const SKIP_WORKTREE = 1 << 14;
  const excluded = new Set(
    [...repo.index().entries()]
      .filter(entry => (entry.flagsExtended & SKIP_WORKTREE) !== 0)
      .map(entry => entry.path)
  );
  const deltas = [...repo.diffIndexToWorkdir().deltas()].filter(
    delta => !(delta.status() === 'Deleted' && excluded.has(delta.oldFile().path() ?? ''))
  );
  ```

- **체크섬이 없는 인덱스는 먼저 저장해야 해요.** `index.skipHash=true`이면(`feature.manyFiles`가 켜요) git이 인덱스를 체크섬
  없이 써요. 이때 저장하지 않은 변경이 있거나 다른 프로세스가 인덱스를 바꿨으면 `sparseCheckoutSet()`, `sparseCheckoutAdd()`,
  `sparseCheckoutReapply()`, `sparseCheckoutDisable()`이 에러를 던져요. 스파스 체크아웃에서는
  `checkoutHead()`, `checkoutTree()`, `statuses()`, `getStatusFile()`, `findStatusFile()`, `diffIndexToWorkdir()`,
  `diffTreeToWorkdirWithIndex()`도 에러를 던져요. libgit2가 인덱스를 다시 읽으면서 변경을 버리기 때문이에요. 먼저 인덱스의 `write()`를 호출하거나, 저장하지 않은
  변경을 버리려면 `read(true)`를 호출하세요.
- **Windows에서는 UTF-8이 아닌 파일 이름을 일부만 지원해요.** 스파스 체크아웃에서 `addAll()`, `updateAll()`, `removeAll()`이 그런
  이름과 일치하면 에러를 던지고, 그런 파일이 있는 디렉터리는 체크아웃할 수 없어요.
- **스파스 인덱스는 지원하지 않아요.** libgit2는 스파스 인덱스를 읽지 못해서, git이 스파스 인덱스를 쓴 리포지토리
  (`index.sparse=true`나 `git sparse-checkout set --sparse-index`)는 es-git이 인덱스를 읽을 수 없어요.
  `git sparse-checkout set --no-sparse-index`로 되돌리세요.
