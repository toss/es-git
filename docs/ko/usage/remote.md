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
