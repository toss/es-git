# 에러 처리

## GitError

libgit2가 보고하는 모든 실패는 `GitError`로 던져져요. 동기 메서드에서 던지는 에러도, 비동기 메서드(`openRepository()`,
`cloneRepository()`, `Remote.fetch()`, `Remote.push()`, 서브모듈 작업 등)가 반환한 Promise가 거부될 때의 에러도 모두
`GitError`예요.

`GitError`는 `Error`를 상속하므로 `message`와 `stack`을 그대로 쓸 수 있어요. 어떻게 처리할지는 `code`로 판단하고,
에러인지 확인할 때는 [`isGitError()`](../reference/Error/isGitError.md)나 `instanceof GitError`를 사용하세요.

```ts
import { GitError, isGitError, openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

try {
  repo.head();
} catch (e) {
  if (isGitError(e) && e.code === 'UnbornBranch') {
    console.log('아직 커밋이 없어요');
  } else {
    throw e;
  }
}

try {
  await repo.getRemote('origin').push(['refs/heads/main:refs/heads/main']);
} catch (e) {
  if (e instanceof GitError && e.code === 'NotFastForward') {
    console.log('먼저 pull 하세요');
  } else {
    throw e;
  }
}
```

| 속성         | 타입            | 설명                                                                    |
| ------------ | --------------- | ----------------------------------------------------------------------- |
| `name`       | `'GitError'`    | 항상 `'GitError'`예요.                                                  |
| `message`    | `string`        | libgit2의 메시지 그대로예요. 예: `reference 'refs/heads/main' not found` |
| `code`       | `GitErrorCode`  | 무엇이 잘못되었는지 나타내요. 아래 표를 참고하세요.                     |
| `errorClass` | `GitErrorClass` | 에러가 발생한 libgit2 영역이에요. 예: `'Reference'`, `'Odb'`, `'Net'`   |
| `rawCode`    | `number`        | libgit2의 숫자 에러 코드(`git_error_code`)예요. 예: `-3`                |
| `rawClass`   | `number`        | libgit2의 숫자 에러 클래스(`git_error_t`)예요. 예: `4`                  |

## `find*`와 `get*`

찾는 대상이 없으면 `find*` 메서드는 `null`을 반환하고, `get*` 메서드는 에러를 던져요. 이 에러의 `code`는 대부분
`'NotFound'`예요. 올바르지 않은 이름이나 손상된 개체처럼 다른 이유로 실패하면 둘 다 같은 에러를 던져요.

```ts
repo.findReference('refs/heads/missing'); // null
repo.getReference('refs/heads/missing'); // 에러, code는 'NotFound'
repo.findReference('a b..c'); // 에러, code는 'InvalidSpec'
```

사용자가 입력한 값은 먼저 [`isValidOid()`](../reference/Oid/isValidOid.md)나
[`isValidReferenceName()`](../reference/Reference/isValidReferenceName.md)으로 확인하세요. `isValidOid()`를 통과한 짧은
ID도 4자보다 짧거나 여러 개체와 일치하면 `code`가 `'Ambiguous'`인 에러가 발생할 수 있어요.

## 에러 코드

마이너 버전에서 코드가 추가될 수 있으니, `code`를 `switch`로 나눌 때는 `default`를 두세요. [호환성](./compatibility.md#에러)을 참고하세요.

`GitErrorCode`는 libgit2의 `git_error_code`와 같아요.

| `code`              | 의미                                                   |
| ------------------- | ------------------------------------------------------ |
| `'GenericError'`    | 일반 에러예요. `errorClass`와 `message`를 확인하세요.  |
| `'NotFound'`        | 요청한 객체를 찾을 수 없어요.                          |
| `'Exists'`          | 객체가 이미 있어서 작업할 수 없어요.                   |
| `'Ambiguous'`       | 둘 이상의 객체가 일치해요.                             |
| `'BufSize'`         | 출력 버퍼가 데이터를 담기에 너무 작아요.               |
| `'User'`            | 사용자가 발생시킨 에러예요.                            |
| `'BareRepo'`        | bare 리포지토리에서는 할 수 없는 작업이에요.           |
| `'UnbornBranch'`    | HEAD가 커밋이 없는 브랜치를 가리켜요.                  |
| `'Unmerged'`        | 병합이 진행 중이어서 작업할 수 없어요.                 |
| `'NotFastForward'`  | 레퍼런스를 fast-forward 할 수 없어요.                  |
| `'InvalidSpec'`     | 이름이나 refspec의 형식이 올바르지 않아요.             |
| `'Conflict'`        | 체크아웃 충돌 때문에 작업할 수 없어요.                 |
| `'Locked'`          | 잠금 파일 때문에 작업할 수 없어요.                     |
| `'Modified'`        | 레퍼런스 값이 예상과 달라요.                           |
| `'Auth'`            | 인증 에러예요.                                         |
| `'Certificate'`     | 서버 인증서가 올바르지 않아요.                         |
| `'Applied'`         | 패치나 병합이 이미 적용되어 있어요.                    |
| `'Peel'`            | 요청한 peel 작업을 할 수 없어요.                       |
| `'Eof'`             | 예상하지 못한 EOF예요.                                 |
| `'Invalid'`         | 올바르지 않은 작업이나 입력이에요.                     |
| `'Uncommitted'`     | 인덱스에 커밋하지 않은 변경 사항이 있어서 작업할 수 없어요. |
| `'Directory'`       | 디렉터리에는 할 수 없는 작업이에요.                    |
| `'MergeConflict'`   | 병합 충돌이 있어서 계속할 수 없어요.                   |
| `'HashsumMismatch'` | 객체의 해시가 일치하지 않아요.                         |
| `'IndexDirty'`      | 저장하지 않은 인덱스 변경 사항을 덮어쓰게 돼요.        |
| `'ApplyFail'`       | 패치를 적용하지 못했어요.                              |
| `'Owner'`           | 현재 사용자가 소유한 객체가 아니에요.                  |
| `'Timeout'`         | 시간이 초과되었어요.                                   |
| `'Unchanged'`       | 바뀐 내용이 없어요. |
| `'NotSupported'`    | 지원하지 않는 옵션이에요. |
| `'ReadOnly'`        | 읽기 전용이라 바꿀 수 없어요. |

`GitErrorClass`는 libgit2의 `git_error_t`와 같아요: `'None'`, `'NoMemory'`, `'Os'`, `'Invalid'`, `'Reference'`,
`'Zlib'`, `'Repository'`, `'Config'`, `'Regex'`, `'Odb'`, `'Index'`, `'Object'`, `'Net'`, `'Tag'`, `'Tree'`,
`'Indexer'`, `'Ssl'`, `'Submodule'`, `'Thread'`, `'Stash'`, `'Checkout'`, `'FetchHead'`, `'Merge'`, `'Ssh'`,
`'Filter'`, `'Revert'`, `'Callback'`, `'CherryPick'`, `'Describe'`, `'Rebase'`, `'Filesystem'`, `'Patch'`,
`'Worktree'`, `'Sha1'`, `'Http'`.

## 그 밖의 에러

libgit2가 아니라 es-git이 직접 발생시키는 에러는 일반 `Error`예요. `isGitError()`는 이 에러에 대해 `false`를 반환하고,
각 에러에는 문자열 `code`가 있어요.

| `code`                   | 발생하는 경우                                                                               |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| `'InvalidArg'`           | es-git이 인자를 거부했어요. 예: 올바르지 않은 서명 필드나 인덱스                            |
| `'StringExpected'`, …    | 인자의 JavaScript 타입이 잘못되었어요. 이 코드는 napi-rs가 정해요.                          |
| `'InvalidUtf8'`          | 커밋 메시지처럼 리포지토리에서 읽은 데이터가 올바른 UTF-8이 아니에요.                       |
| `'InvalidTime'`          | 리포지토리에 저장된 시각을 `Date`로 나타낼 수 없어요.                                       |
| `'SignatureNotFound'`    | 서명을 넘기지 않았고, 설정된 서명(`user.name`, `user.email`)도 없어요.                      |
| `'PushRejected'`         | `Remote.push()`: 리모트가 레퍼런스를 거부했어요. `references`에 레퍼런스와 이유가 있어요.   |
| `'LocalChangesConflict'` | `Repository.pull()`: 커밋하지 않은 변경사항 때문에 실패했어요. `conflicts`에 경로가 있어요. |
| `'IndexConflict'`        | `Repository.pull()`: 인덱스에 충돌이 남아 있어요. `conflicts`에 경로가 있어요.              |
| `'RepositoryClosed'`     | `Repository.close()`로 닫은 리포지토리를 사용했어요.                                        |
| `'SparseCheckout'`       | 스파스 체크아웃 작업을 거부했어요. 예: 잘못된 디렉터리, 스파스 체크아웃에서 호출한 `pull()` |
| `'Io'`                   | 스파스 체크아웃 패턴 파일 등을 읽거나 쓰거나 지우지 못했어요.                               |
| `'GenericFailure'`       | es-git 내부의 그 밖의 실패예요.                                                             |

필드가 더 있는 에러는 [`isPushRejectedError()`](../reference/Error/isPushRejectedError.md)와
[`isPullConflictError()`](../reference/Error/isPullConflictError.md)로 확인하고 타입을 좁힐 수 있어요.

`AbortSignal`로 비동기 작업을 멈추면 시그널의 `reason`으로 거부돼요. 직접 넘기지 않는 한 `reason`은 `GitError`가 아니에요.
[AbortSignal로 취소하기](./async.md#abortsignal로-취소하기)를 참고하세요.

## 순회 중에 발생하는 에러

이터레이터는 돌려줄 수 없는 항목을 만나면 에러를 던지고, `for...of`는 거기서 끝나요. 그 뒤의 항목이 사라지는 것은 아니에요. 같은 이터레이터를 다시 순회하면 실패한 항목 다음부터 이어져요.

```ts
const entries = repo.config().entries();
let done = false;
while (!done) {
  try {
    for (const { name, value } of entries) {
      console.log(name, value);
    }
    done = true;
  } catch (e) {
    if (!(e instanceof Error && 'code' in e && e.code === 'InvalidUtf8')) {
      throw e;
    }
  }
}
```

| 이터레이터 | 이어서 순회할 수 있는 에러 |
| --- | --- |
| `Config.entries()`, `Config.multivar()` | `'InvalidUtf8'`: 이름이나 값이 올바른 UTF-8이 아니에요. |
| `Repository.branches()` | `'InvalidUtf8'`: 브랜치 이름이 올바른 UTF-8이 아니에요. |
| `Index.entries()` | `'InvalidTime'`: 시각을 `Date`로 나타낼 수 없어요. |

`GitError`가 발생하면 config, 브랜치, 노트의 이터레이터는 끝나요.

## 메시지 파싱에서 옮겨 오기

이전에는 모든 에러의 `code`가 `'GenericFailure'`였고, 메시지가
`libgit2 error: reference 'refs/heads/main' not found; class=Reference (4); code=NotFound (-3)` 같은 형태라서 에러를
구분하려면 메시지를 파싱해야 했어요. 이제 메시지에는 libgit2의 문장만 남고, 에러의 종류는 `code`와 `errorClass`에 담겨요.

```ts
// 이전
try {
  repo.getReference('refs/heads/main');
} catch (e) {
  if (e instanceof Error && /code=NotFound/.test(e.message)) {
    // ...
  }
}

// 이후
try {
  repo.getReference('refs/heads/main');
} catch (e) {
  if (isGitError(e) && e.code === 'NotFound') {
    // ...
  }
}
```
