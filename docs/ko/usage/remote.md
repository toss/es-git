# 리모트

## 리모트 조회하기

현재 리포지토리에 등록된 리모트 이름을 조회하기 위해 [`remoteNames()`](../reference/Repository/Methods/remoteNames.md)를 사용해요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
console.log(repo.remoteNames()); // ["origin"]
```

리모트에 접근하기 위해서 [`getRemote()`](../reference/Repository/Methods/getRemote.md)를 사용해요. 만약 입력한 이름에 해당하는 리모트가 없으면
오류를 발생시켜요. 안전하게 리모트를 가져오고 싶다면 [`findRemote()`](../reference/Repository/Methods/findRemote.md)를 대신 사용할 수 있어요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');
console.log(remote.name()); // "origin"
console.log(remote.url()); // "https://github.com/toss/es-git"

// 이 리모트에 설정된 Refspec 조회하기
const refspecs = remote.refspecs();
console.log(refspecs[0]);
// "+refs/heads/*:refs/remotes/origin/*" 스펙에 대한 설정값
// {
//   "direction": "Fetch",
//   "src": "refs/heads/*",
//   "dst": "refs/remotes/origin/*",
//   "force": true
// }
```

## 리모트를 Fetch 하기

리모트 리포지토리에 있는 데이터를 가져오기 위해서 [`fetch()`](../reference/Remote/Methods/fetch.md)를 사용해요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// "main" 브랜치의 데이터를 가져오기
await remote.fetch(['main']);

// 빈 배열을 입력하면 리모트에 설정된 기본 Refspec 으로 데이터를 가져와요
await remote.fetch([]);

// 리모트 리포지토리의 기본 브래치를 불러올 때 fetch 동작도 같이 수행돼요
const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"
```

## 리모트에서 Pull 하기

`git pull`처럼 브랜치를 가져와서 현재 브랜치에 한 번에 반영하려면 [`pull()`](../reference/Repository/Methods/pull.md)를 사용해요.
옵션 없이 호출하면 현재 브랜치의 업스트림(`branch.<name>.remote`, `branch.<name>.merge`)을 가져와요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

const result = await repo.pull();
console.log(result.status); // "upToDate", "fastForward", "merge", "rebase", "conflict" 중 하나
console.log(result.head); // pull 이후 HEAD가 가리키는 커밋 ID
```

반영 방식은 git 설정(`pull.ff`, `branch.<name>.rebase`, `pull.rebase`)을 따라요. 아무것도 설정되어 있지 않으면
fast-forward만 허용하고, 브랜치가 갈라졌을 때는 에러를 던져요. 방식을 직접 고르려면 `strategy`를 넘겨요.

```ts
// 브랜치가 갈라졌으면 머지 커밋을 만들어요
await repo.pull({ strategy: 'merge' });

// "origin"의 "main" 위에 로컬 커밋을 다시 적용해요
await repo.pull({ remote: 'origin', branch: 'main', strategy: 'rebase' });
```

머지 커밋과 리베이스된 커밋의 커미터에는 리포지토리의 기본 서명(`user.name`, `user.email`)을 사용해요.
다른 서명을 쓰려면 `signature`를 넘겨요. 인증 정보 같은 fetch 옵션은 `fetch`에 넣어요.

```ts
await repo.pull({
  strategy: 'merge',
  signature: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  fetch: {
    credential: {
      type: 'Plain',
      password: '<personal access token>',
    },
  },
});
```

머지나 리베이스가 충돌로 멈추면 `pull()`은 `conflict` 상태를 돌려주고, 리포지토리를 git과 같은 상태로 남겨요.
머지라면 `MERGE_HEAD`와 인덱스의 충돌이, 리베이스라면 진행 중인 리베이스가 남아요.

```ts
const result = await repo.pull({ strategy: 'rebase' });
if (result.status === 'conflict') {
  const rebase = repo.openRebase();
  // 충돌을 해결하고 `rebase`로 이어가거나, 그만두려면:
  rebase.abort();
}
```

`pull()`은 로컬 변경사항을 덮어쓰지 않아요. fast-forward가 변경사항을 덮어써야 한다면 브랜치를 옮기기 전에 에러를 던지고,
리베이스는 작업 트리와 인덱스가 깨끗해야 해요.

## 리모트에 Push 하기

로컬 변경사항을 리모트 리포지토리로 올리기 위해서 [`push()`](../reference/Remote/Methods/push.md)를 사용해요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// 로컬 "main" 브랜치를 리모트 "other" 브랜치로 Push 하기
await remote.push(['refs/heads/main:refs/heads/other']);
```

만약, 리모트 리포지토리에 쓰기 권한이 필요한 경우 인증 옵션을 추가할 수 있어요. 아래 예시는 GitHub 저장소로 Push 하기
위해 [개인용 액세스 토큰](https://docs.github.com/ko/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens)
을 비밀번호로 지정해요.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: {
    type: 'Plain',
    password: '<personal access token>',
  },
});
```
