# sparseCheckoutSet

콘 모드 스파스 체크아웃으로 주어진 디렉터리만 체크아웃해요.

`git sparse-checkout set --cone <directories>`와 같은 동작이고, 같은 상태를 써요. 설정의
`core.sparseCheckout`과 `core.sparseCheckoutCone`, git 디렉터리의 `info/sparse-checkout`, 그리고 콘 밖에
있는 모든 인덱스 엔트리의 skip-worktree 비트예요. 리포지토리 루트에 있는 파일, 주어진 디렉터리의 각 상위 디렉터리에 바로
들어 있는 파일, 주어진 디렉터리 아래의 모든 파일은 체크아웃된 상태로 남아요.

설정은 `extensions.worktreeConfig`가 켜져 있으면 `config.worktree`에, 아니면 리포지토리 설정에 써요. 이 메서드는
확장을 직접 켜지 않아요.

제외되는 파일에 로컬 변경이 있으면 git처럼 작업 디렉터리에 남겨 두고 `keptPaths`로 돌려줘요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

## 시그니처

```ts
class Repository {
  sparseCheckoutSet(directories: string[]): SparseCheckoutResult;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">체크아웃할 디렉터리. 리포지토리 루트 기준의 상대 경로이고 <code>/</code>로 구분해요. 빈 배열을 넘기면 루트에 있는 파일만 체크아웃해요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SparseCheckoutResult</span>
    <br>
    <p class="param-description">로컬 변경이 있어서 작업 디렉터리에 남겨 둔 파일.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">keptPaths</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
        <br>
        <p class="param-description">로컬 변경이 있어서 작업 디렉터리에 남겨 둔, 스파스 체크아웃 밖의 추적 파일. skip-worktree로 표시하지 않아요. 변경을 커밋하거나 버린 다음 <code>sparseCheckoutReapply()</code>를 호출하면 지워져요. 체크아웃할 디렉터리의 자리에 있는 파일도 들어 있어요. 이 파일을 옮긴 다음 <code>sparseCheckoutReapply()</code>를 호출하면 디렉터리를 체크아웃해요.</p>
        <p class="param-description">새 스파스 체크아웃 안에 있는 수정된 파일은 들어 있지 않아요. 그 파일은 그대로 남고 <code>statuses()</code>가 보고해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">디렉터리가 절대 경로이거나, 비어 있거나, 백슬래시를 포함하거나, <code>.</code>이나 <code>..</code> 세그먼트를 포함하면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 bare이거나, 인덱스에 해결되지 않은 충돌이 있거나, 리베이스가 진행 중이면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리에 연결된 워크트리가 있는데 <code>extensions.worktreeConfig</code>가 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">git이 <code>index.skipHash</code>로 인덱스를 썼는데 저장하지 않은 변경이 있거나 다른 프로세스가 인덱스를 바꿨으면 에러를 던져요. 먼저 인덱스의 <code>write()</code>를 호출하거나, 저장하지 않은 변경을 버리려면 <code>read(true)</code>를 호출하세요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
```