# 지원하지 않는 기능

es-git은 `git` 명령어가 아니라 [libgit2](https://libgit2.org)로 동작해요. 아래 기능은 es-git이 쓰는 libgit2 버전(1.9.2)에 없어요.

## 훅

es-git은 훅을 실행하지 않아요. 커밋, 푸시, 체크아웃, 병합을 해도 `pre-commit`, `commit-msg`, `pre-push` 같은 훅은 경고 없이 건너뛰어요. HTTP나 SSH로 푸시하면 서버에 있는 훅은 서버가 실행해요. 로컬 경로로 푸시할 때는 어떤 훅도 실행되지 않아요.

프로젝트에 꼭 필요한 훅이 있다면 [`git hook run`](https://git-scm.com/docs/git-hook)(Git 2.36 이상)으로 직접 실행하세요. 훅이 실패하면 `execFileSync()`가 에러를 던지므로 아래 커밋은 만들어지지 않아요.

```ts
import { execFileSync } from 'node:child_process';
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const index = repo.index();
index.addPath('README.md');
index.write(); // 훅은 디스크에 있는 인덱스를 읽어요.

execFileSync('git', ['hook', 'run', '--ignore-missing', 'pre-commit'], {
  cwd: repo.workdir()!,
  stdio: 'inherit',
});
index.read(); // 훅이 파일을 더 스테이징했을 수 있어요.

repo.commit(repo.getTree(index.writeTree()), 'update README', {
  updateRef: 'HEAD',
  parents: [repo.head().target()!],
});
```

훅이 받는 인자는 `--` 뒤에 적어요. 예를 들어 `commit-msg`에는 메시지 파일 경로를 넘겨요.

## 부분 클론

`git clone --filter`에 해당하는 기능이 없어요. `git`으로 부분 클론한 리포지토리에서 빠진 객체를 내려받지도 않아요. 그런 객체를 `get*` 메서드로 읽으면 `object not found` 에러가 나고, `find*` 메서드로 찾으면 `null`이 나와요. `findNote()`와 `findStatusFile()`은 찾는 데 필요한 객체가 빠져 있으면 같은 에러를 던져요. 설정에 `extensions.partialClone`이 있는 리포지토리는 `openRepository()`로 열 수 없어요.

해당 리포지토리에서 `git fetch --refetch --no-filter`를 실행해 모두 내려받거나, 처음부터 필터 없이 클론하세요. 이 명령어는 `extensions.partialClone`을 지우지 않으니, 이 설정이 있다면 다시 클론하세요.

내려받는 양을 줄이고 싶다면 `depth` 옵션으로 가져올 히스토리를 제한하세요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  fetch: { depth: 1 },
});
```

## Git LFS와 외부 필터

Git LFS는 `.gitattributes`에 지정한 `filter`로 동작하는데, libgit2는 이런 필터의 외부 명령어를 실행하지 않아요. 그래서 LFS로 관리하는 파일은 이렇게 돼요.

- 체크아웃하거나 클론하면 실제 내용 대신 작은 LFS 포인터 파일이 만들어져요.
- 스테이징하면 포인터가 아니라 파일 내용 전체가 리포지토리에 저장돼요.
- `git status`에는 없는 파일을 `statuses()`가 수정됐다고 알려줄 수 있어요.

이런 파일은 `git`과 `git lfs`로 체크아웃하고 스테이징하세요. 기본으로 제공되는 줄바꿈(`text`, `eol`) 속성과 `ident` 속성은 동작해요.
