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

// 리모트에 기본 브랜치를 물어봐요. 리모트에 연결하지만 데이터를 가져오지는 않아요
const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"
```

`fetch()`는 변경한 로컬 레퍼런스 목록을 반환해요. 태그도 포함돼요. 새로 만든 레퍼런스는 `oldId`가 `null`이고, 삭제한 레퍼런스는
`newId`가 `null`이에요. 삭제는 prune할 때만 일어나요. 바뀐 것이 없으면 `references`는 빈 배열이에요.

```ts
const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
for (const { refname, oldId, newId } of references) {
  console.log(refname, oldId ?? '(생성)', newId ?? '(삭제)'); // refs/remotes/origin/main 9bb9b8a… 5f4c1d2…
}
```

::: warning
리모트에서 `fetch()`, `push()`, `prune()`, `defaultBranch()`가 실행되는 동안에는 그 리포지토리의 설정을 바꾸지 마세요. 반환된
Promise가 끝난 뒤에 바꾸세요. 이 메서드들은 다른 스레드에서 설정을 읽기 때문에, 동시에 설정을 바꾸면 프로세스가 비정상 종료될 수
있어요. `Config`의 `set*`, `remove*` 메서드뿐 아니라 `createRemote()`, `Branch.setUpstream()`, `sparseCheckoutSet()` 같은 메서드도 설정을 바꿔요.
:::

## 리모트에서 Pull 하기

`git pull`처럼 브랜치를 가져와서 현재 브랜치에 한 번에 반영하려면 [`pull()`](../reference/Repository/Methods/pull.md)를 사용해요.
옵션 없이 호출하면 현재 브랜치의 업스트림(`branch.<name>.remote`, `branch.<name>.merge`)을 가져와요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

const result = await repo.pull();
console.log(result.status); // "UpToDate", "FastForward", "Merge", "Rebase", "Conflict" 중 하나
console.log(result.head); // pull 이후 HEAD가 가리키는 커밋 ID
```

반영 방식은 git 설정(`pull.ff`, `branch.<name>.rebase`, `pull.rebase`)을 따라요. 아무것도 설정되어 있지 않으면
fast-forward만 허용하고, 브랜치가 갈라졌을 때는 에러를 던져요. 방식을 직접 고르려면 `strategy`를 넘겨요.

```ts
// 브랜치가 갈라졌으면 머지 커밋을 만들어요
await repo.pull({ strategy: 'Merge' });

// "origin"의 "main" 위에 로컬 커밋을 다시 적용해요
await repo.pull({ remote: 'origin', branch: 'main', strategy: 'Rebase' });
```

머지 커밋과 리베이스된 커밋의 커미터에는 리포지토리의 기본 서명(`user.name`, `user.email`)을 사용해요.
다른 서명을 쓰려면 `committer`를 넘겨요. 인증 정보 같은 fetch 옵션은 `fetch`에 넣어요.

```ts
await repo.pull({
  strategy: 'Merge',
  committer: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  fetch: {
    credential: {
      type: 'Plain',
      password: '<personal access token>',
    },
  },
});
```

`fetch: { unshallow: true }`로 pull한 뒤에도 이미 열려 있는 `Repository`에서는 잘린 히스토리가 보여요. 추가된 커밋을 읽으려면
`openRepository()`로 리포지토리를 다시 여세요.

머지나 리베이스가 충돌로 멈추면 `pull()`은 `Conflict` 상태를 돌려주고, 리포지토리를 git과 같은 상태로 남겨요.
머지라면 `MERGE_HEAD`와 인덱스의 충돌이, 리베이스라면 진행 중인 리베이스가 남아요.

```ts
const result = await repo.pull({ strategy: 'Rebase' });
if (result.status === 'Conflict') {
  const rebase = repo.openRebase();
  // 충돌을 해결하고 `rebase`로 이어가거나, 그만두려면:
  rebase.abort();
}
```

`pull()`은 로컬 변경사항을 덮어쓰지 않고, 브랜치를 옮기기 전에 에러를 던져요. 머지할 때는 스테이징된 변경사항이 없어야 하고,
리베이스할 때는 작업 트리와 인덱스가 깨끗해야 해요. git과 마찬가지로 무시된(ignored) 파일은 보호하지 않아서, pull이 같은
경로에 파일을 쓰면 무시된 파일을 대체해요. 파일 추적을 중단한 커밋을 리베이스가 다시 적용할 때도 마찬가지예요.

커밋하지 않은 변경사항 때문에 실패하면, 에러의 `conflicts`에 해당 파일이 들어 있어요.

```ts
import { isPullConflictError } from 'es-git';

try {
  await repo.pull();
} catch (e) {
  if (isPullConflictError(e) && e.code === 'LocalChangesConflict') {
    console.log('먼저 커밋하거나 stash할 파일:', e.conflicts);
  } else {
    throw e;
  }
}
```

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

`credential`에 리모트가 인증을 요청할 때 credential을 반환하는 함수를 지정할 수도 있어요.
[인증을 요청받을 때 credential 고르기](./repository.md#인증을-요청받을-때-credential-고르기)를 참고하세요.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: ({ url }) => ({ type: 'Plain', password: tokenFor(new URL(url).host) }),
});
```

리모트가 hook 등으로 레퍼런스를 거부하면 `push()`가 reject돼요. 거부된 레퍼런스는 에러의 `references`에 들어 있어요. 같은
push의 다른 레퍼런스는 이미 업데이트됐을 수 있어요.

```ts
import { isPushRejectedError } from 'es-git';

try {
  await remote.push(['refs/heads/main', 'refs/heads/topic']);
} catch (e) {
  if (!isPushRejectedError(e)) {
    throw e;
  }
  for (const { refname, status } of e.references) {
    console.log(refname, status); // refs/heads/main pre-receive hook declined
  }
}
```

에러 없이 모든 레퍼런스의 결과를 받으려면 `allowRejected: true`를 전달하고 레퍼런스별 `status`를 확인하세요. 업데이트됐으면
`null`이고, 거부됐으면 리모트가 보낸 이유예요.

```ts
const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
for (const { refname, status } of references) {
  console.log(refname, status ?? 'updated');
}
```

## 진행 상황 확인하기

`callbacks`를 전달하면 fetch, push, pull, clone의 진행 상황을 확인하거나 작업을 멈출 수 있어요. 콜백이 프로미스를 반환하면
작업은 그 프로미스를 기다려요. 콜백이 에러를 던지거나 reject하면 작업이 멈추고 같은 에러로 거부돼요. 다만
[`certificateCheck`](#인증서-검증하기)의 에러는 `GitError`의 메시지로 바뀌어요. 예를 들어 `pushNegotiation`은 리모트에
연결한 뒤, 레퍼런스나 객체를 보내기 전에 호출되므로 여기서 푸시를 막을 수 있어요.

```ts
await remote.push(['refs/heads/main'], {
  callbacks: {
    pushNegotiation: async updates => {
      if (!(await confirm(updates))) {
        throw new Error('push cancelled');
      }
    },
    pushTransferProgress: (current, total) => {
      console.log(`${current}/${total}`);
    },
  },
});
```

- 콜백이 반환하거나 프로미스가 끝날 때까지 전송도 멈춰 있어요. 진행 상황 콜백은 수천 번 호출될 수 있으니 짧게 끝내세요.
- 아무것도 반환하지 마세요. 다른 반환값은 지금은 무시하지만, 이후 버전에서 쓰려고 남겨 뒀어요. 반환값으로 답하는 콜백은
  `certificateCheck`뿐이에요.
- 에러는 `Error`로 던지거나 reject하세요. 다른 값은 `Error`로 감싸고, 원래 값은 `cause`에 담겨요.
- `packProgress`나 `pushTransferProgress`에서 에러가 나도 libgit2를 바로 멈출 수는 없어요. 그래서 프로미스가 거부되기 전에
  리모트가 업데이트될 수 있어요. 푸시를 막으려면 `pushNegotiation`을 사용하세요.

::: warning
콜백 안에서 그 콜백을 호출한 작업을 기다리지 마세요. `const done = remote.fetch([], { fetch: { callbacks } })`에서 콜백이
`done`을 기다리면 콜백과 작업이 서로를 기다리게 돼요. 같은 `Remote`의 `defaultBranch()` 같은 다른 호출은 기다려도 괜찮아요.

기다리는 콜백은 Node.js 스레드 풀의 스레드도 하나 차지해요. 기다리는 콜백이 스레드(기본 4개)를 모두 차지한 채로
`fs.promises`나 또 다른 `fetch()`처럼 스레드가 더 필요한 작업을 기다리면 어느 것도 진행되지 않아요.
:::

시그널을 중단하면 프로미스를 더 기다리지 않고, 작업은 시그널의 `reason`으로 거부돼요. 중단 때문에 프로미스가 거부돼도
마찬가지라서, 콜백이 기다리는 작업에 같은 시그널을 넘겨도 돼요. 다만 작업을 더는 멈출 수 없는 곳에서는
계속 기다려요. `updateTips`, `pushUpdateReference`, 그리고 푸시 중의 `sidebandProgress`와 `current`가 `total`과 같은
`pushTransferProgress`가 그래요. 이런 `pushTransferProgress`는 여러 번 호출될 수 있어요. 여기서 끝나지 않는 프로미스를 반환하면
중단한 뒤에도 작업이 계속 기다릴 수 있어요.

## Credential Helper

`CredentialHelper` credential은 `credential.helper`에 설정된 [git credential helper](https://git-scm.com/docs/gitcredentials)에서
`git` 명령줄과 같은 방식으로 사용자 이름과 비밀번호를 읽어요. `fetch()`와 `push()`는 저장소 설정(전역 설정 포함)을,
`cloneRepository()`와 서브모듈은 전역 설정을 읽어요. helper에는 credential을 요청하기만 하고, 저장하거나 지우라고 알리지는 않아요.
`username`은 선택이며, 지정하면 helper에 전달해요.

```ts
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: { type: 'CredentialHelper' },
});
```

URL에 사용자 이름이 없는 SSH 리모트는 먼저 사용자 이름만 요청해요. 이때 credential 콜백은 `allowedTypes`로 `['Username']`을 받고,
`{ type: 'Username', username: 'git' }`으로 답할 수 있어요.

## 인증서 검증하기

기본적으로 libgit2는 HTTPS 리모트의 TLS 인증서를 시스템 신뢰 저장소로, SSH 리모트의 호스트 키를 `known_hosts`로
검증해요. 직접 판단하려면 `callbacks`에 `certificateCheck`를 지정하세요. 이 콜백은 `host`와 `certificate`를 받아요.
HTTPS면 DER로 인코딩된 인증서가 담긴 `{ type: 'X509', data }`, SSH면 `{ type: 'HostKey', hostKeyType, sha256, ... }`이에요.
`true`를 반환하면 받아들이고, `false`를 반환하면 거부하고, `undefined`를 반환하면 libgit2에 맡겨요. 예외를 던지거나
reject해도 작업이 실패해요.

```ts
import { createHash } from 'node:crypto';

const pinned = '<서버 인증서의 SHA-256 지문 (hex)>';

await remote.fetch([], {
  fetch: {
    callbacks: {
      certificateCheck: ({ certificate }) => {
        if (certificate.type !== 'X509') {
          return undefined;
        }
        // 고정한 인증서는 자체 서명이어도 받아들이고, 그 밖에는 기본 검증을 따라요.
        return createHash('sha256').update(certificate.data).digest('hex') === pinned ? true : undefined;
      },
    },
  },
});
```

`true`를 반환하면 유효하지 않거나 자체 서명된 인증서라도 그 연결의 검증을 끄게 되므로, 직접 확인한 인증서에만
반환하세요.
