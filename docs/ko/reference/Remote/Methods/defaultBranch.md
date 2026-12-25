# defaultBranch

리모트의 기본 브랜치를 가져와요.

리모트에 연결해서 기본 브랜치를 물어봐요. 데이터를 가져오지는 않아요.

## 시그니처

```ts
class Remote {
  defaultBranch(
    options?: DefaultBranchOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<string>;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DefaultBranchOptions</span>
    <br>
    <p class="param-description">리모트에 연결할 때 사용할 옵션이에요. <code>fetch()</code>와 달리 커스텀 헤더와 리다이렉트는 설정할 수 없어요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
        <br>
        <p class="param-description">데이터를 전송하지 않으므로 <code>certificateCheck</code>처럼 연결에 관한 콜백만 호출돼요. 콜백 목록은 <a href="./fetch.md"><code>fetch()</code></a>와 같아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
        <br>
        <p class="param-description">인증에 사용할 credential, 또는 credential을 반환하는 함수예요. <a href="./fetch.md"><code>fetch()</code></a>의 <code>credential</code>과 같아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
        <br>
        <p class="param-description">연결에 사용할 프록시 설정이에요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">요청을 중단할 때 사용할 <code>AbortSignal</code> 객체예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;string&gt;</span>
    <br>
    <p class="param-description">
      리모트의 기본 브랜치 이름을 반환해요.
    </p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options</code> 자리에 <code>AbortSignal</code>을 전달하거나 <code>options.credential</code>에 <code>type</code>별 필수 필드가 없으면 <code>InvalidArg</code> 오류가 발생해요. 연결에 실패해도 오류가 발생해요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"

// 인증이 필요한 리모트에서 가져와요.
await remote.defaultBranch({ credential: { type: 'Plain', password: '<personal access token>' } });
```
