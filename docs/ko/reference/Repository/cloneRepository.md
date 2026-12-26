# cloneRepository

원격 리포지토리를 로컬로 클론해요.

이 메서드는 지정된 옵션을 사용해 특정 URL의 리포지토리를 지정된 로컬 경로로 클론해요.

## 시그니처

```ts
function cloneRepository(
  url: string,
  path: string,
  options?: RepositoryCloneOptions | null | undefined,
  signal?: AbortSignal | null | undefined
): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
      클론할 원격 리포지토리의 URL이에요.
    </p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
      리포지토리를 클론할 로컬 경로예요.
    </p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RepositoryCloneOptions</span>
    <br>
    <p class="param-description">
      클론 옵션이에요.
    </p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">
          리포지토리를 <code>bare</code> 모드로 클론할지 설정해요.  
          <code>true</code>로 설정하면 워킹 디렉터리 없이 개체 저장소만 클론돼요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">branch</span><span class="param-type">string</span>
        <br>
        <p class="param-description">
          클론 후 체크아웃할 브랜치 이름이에요.  
          지정하지 않으면 원격 리포지토리의 기본 브랜치가 사용돼요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">
          <code>fetch</code> 작업에 사용할 옵션이에요.
        </p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
            <br>
            <p class="param-description">작업 중에 호출되는 함수들이에요. 작업은 함수가 반환한 프로미스를 기다려요. 함수가 에러를 던지거나 reject하면 작업이 멈추고 같은 에러로 거부돼요. 다만 <code>certificateCheck</code>의 에러는 <code>GitError</code>의 메시지로 바뀌어요.</p>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">certificateCheck</span><span class="param-type">(args: CertificateCheckArgs) =&gt; boolean | Promise&lt;boolean | null | undefined&gt; | null | undefined</span>
                <br>
                <p class="param-description">원격 저장소가 제시한 인증서(HTTPS)나 호스트 키(SSH)를 신뢰할지 정해요.  연결마다 한 번, 원격 저장소의 <code>host</code>와 <code>certificate</code>를 받아 호출돼요. <code>true</code>를 반환(또는 resolve)하면 받아들이고, <code>false</code>를 반환하면 거부하고 작업이 실패해요. <code>undefined</code>를 반환하면 libgit2의 기본 검증에 맡겨요. 예외를 던지거나 reject하면 그 이유로 작업이 실패해요.  이 콜백이 없으면 libgit2가 시스템 신뢰 저장소(HTTPS)나 <code>known_hosts</code>(SSH)로 검증해요. <code>true</code>를 반환하면 그 연결의 검증을 건너뛰므로, 고정해 둔 지문처럼 직접 확인한 인증서에만 반환하세요. 콜백은 libgit2의 검증 결과를 받지 않아요. 그 결과를 따르려면 <code>undefined</code>를 반환하세요.  작업은 <code>credential</code> 콜백과 같은 방식으로 이 콜백의 응답을 기다려요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">packProgress</span><span class="param-type">(stage: PackBuilderStage, current: number, total: number) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">팩 빌드 중 진행 정보를 전달하기 위해 호출되는 함수예요. 이 함수는 팩 빌드 작업과 인라인으로 호출되므로 성능에 영향을 줄 수 있어요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushNegotiation</span><span class="param-type">(update: PushUpdate[]) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">리모트에 연결한 뒤, 레퍼런스나 객체를 보내기 전에 한 번 호출돼요. 에러를 던지거나 reject하면 푸시를 막을 수 있어요. 콜백의 인수는 목적지에 명령으로 전송될 업데이트를 포함하는 슬라이스예요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushTransferProgress</span><span class="param-type">(current: number, total: number, bytes: number) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">push 전송 진행 상황을 모니터링하는 콜백.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushUpdateReference</span><span class="param-type">(refname: string, status: string | null) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">push 시 업데이트된 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조의 이름이고 두 번째는 서버에서 보낸 상태 메시지예요. 상태가 <code>null</code>이 아니면 push가 거부된 거예요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">sidebandProgress</span><span class="param-type">(data: Uint8Array) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">원격의 텍스트 진행 상황이에요. 진행 사이드 밴드를 통해 전송된 텍스트가 이 함수로 전달돼요 (이것은 &#39;counting objects&#39; 출력이에요).</p>
              </li>
              <li class="param-li">
                <span class="param-name">transferProgress</span><span class="param-type">(data: RemoteTransferProgress) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">fetch 중 전송 진행 상황과 함께 호출돼요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">updateTips</span><span class="param-type">(refname: string, oldId: string, newId: string) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">참조가 로컬에서 업데이트될 때마다 관련 정보와 함께 콜백이 호출돼요.</p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
            <br>
            <p class="param-description">인증에 사용할 credential, 또는 credential을 반환하는 함수예요.  함수는 리모트가 인증을 요청할 때만 호출되고, 리모트 URL, URL에 들어 있는 사용자 이름, 리모트가 허용하는 credential 유형을 받아요. credential을 바로 반환하거나 Promise로 반환할 수 있어요. 리모트가 credential을 거부하면 다시 호출돼요. <code>null</code>/<code>undefined</code>를 반환하거나 에러를 던지면 인증을 포기하고, 작업은 그 이유와 함께 실패해요. 한 작업에서 10번 호출된 뒤에는 작업이 실패해요.  작업은 함수의 응답을 기다리므로, 완료되지 않는 Promise를 반환하면 작업도 끝나지 않아요. 기다리는 동안 libuv 스레드 풀의 스레드 하나를 점유하므로, 기다리는 작업으로 스레드 풀이 가득 찰 수 있는 상황에서는 함수 안에서 다른 스레드 풀 작업(예: <code>fs.promises</code>)을 기다리지 마세요.</p>
            <p class="param-description">libgit2에서 Git 인증 정보를 나타내는 인터페이스예요.<br><br><code>SSHKeyFromPath</code>에는 <code>privateKeyPath</code>, <code>SSHKey</code>에는 <code>privateKey</code>, <code>Plain</code>에는 <code>password</code>, <code>Username</code>에는 <code>username</code>이 필요해요. 빈 비밀번호도 허용해요. 다른 유형에서 사용자 이름의 기본값은 <code>&quot;git&quot;</code>이고, <code>CredentialHelper</code>는 URL에 들어 있는 사용자 이름을 사용해요. 공개 키와 패스프레이즈는 선택 사항이에요.<br><br>인증 정보는 연결 전에 검증하며, 인증이 필요 없는 공개 또는 로컬 리모트에도 적용돼요. 인증이 필요하지 않으면 <code>credential</code>을 생략하세요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">customHeaders</span><span class="param-type">string[]</span>
            <br>
            <p class="param-description">
              <code>fetch</code> 요청에 추가할 HTTP 헤더 목록이에요.
            </p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">fetch 깊이로, 각 원격 브랜치의 최신 커밋부터 가져올 커밋 수를 설정해요. 0보다 크면 얕은 리포지토리가 만들어져요(<code>Repository.isShallow()</code> 참고).  0 이하의 값이면 모든 커밋을 가져와요(사실상 깊이 제한을 선언하지 않은 것과 같아요). 이미 얕은 리포지토리를 전체 리포지토리로 바꾸지는 않으므로, 그럴 때는 <code>unshallow</code>를 사용해요.  로컬 전송은 얕은 fetch를 지원하지 않아서 로컬 경로나 <code>file://</code> URL에서는 <code>depth</code>가 실패해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">downloadTags</span><span class="param-type">AutotagOption</span>
            <br>
            <p class="param-description">
              태그 다운로드 방식을 설정해요.
            </p>
            <p class="param-description">
              - <code>Unspecified</code> : 원격 리포지토리의 설정을 따름<br>
              - <code>Auto</code> : 다운로드하는 개체와 연결된 태그만 가져옴 (기본값)<br>
              - <code>None</code> : 태그를 다운로드하지 않음<br>
              - <code>All</code> : 모든 태그를 다운로드함
            </p>
          </li>
<li class="param-li">
  <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
  <br>
  <p class="param-description">
    원격 리디렉션 설정을 지정해요.  
    다른 호스트로의 리디렉션을 허용할지 여부를 설정할 수 있어요.  
    기본적으로 Git은 첫 번째 요청(<code>/info/refs</code>)에서는 리디렉션을 따르지만,  
    이후 요청에서는 리디렉션을 따르지 않아요.
  </p>
  <p class="param-description">
    - <code>None</code> : <code>fetch</code> 또는 <code>push</code> 과정에서 어떤 리디렉션도 따르지 않음<br>
    - <code>Initial</code> : 첫 번째 요청에서만 리디렉션을 허용 (기본값)<br>
    - <code>All</code> : <code>fetch</code> 또는 <code>push</code> 과정 중 언제든지 리디렉션을 허용
  </p>
</li>
<li class="param-li">
  <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
  <br>
  <p class="param-description">
    `fetch` 작업에 사용할 프록시(proxy) 설정이에요.
  </p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">auto</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        Git 설정에서 프록시를 자동으로 감지할지 여부를 설정해요.  
        활성화하면 이전에 설정한 <code>url</code> 값을 덮어써요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">url</span><span class="param-type">string</span>
      <br>
      <p class="param-description">
        사용할 프록시의 정확한 URL을 지정해요.  
        설정하면 이전에 활성화한 <code>auto</code> 옵션을 덮어써요.
      </p>
    </li>
  </ul>
</li>
          <li class="param-li">
            <span class="param-name">prune</span><span class="param-type">FetchPrune</span>
            <br>
            <p class="param-description">
              <code>fetch</code> 후 불필요한 원격 브랜치를 제거할지 설정해요.
            </p>
            <p class="param-description">
              - <code>Unspecified</code> : 설정을 따름<br>
              - <code>On</code> : 자동으로 삭제<br>
              - <code>Off</code> : 삭제하지 않음
            </p>
          </li>
          <li class="param-li">
            <span class="param-name">unshallow</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>git fetch --unshallow</code>처럼 얕은 리포지토리에 없는 히스토리를 가져와요. 원격 리포지토리도 얕은 리포지토리라면 원격에 있는 만큼만 가져와요.  이미 열려 있는 <code>Repository</code>에서는 여전히 잘린 히스토리가 보일 수 있어요. 추가된 커밋을 읽으려면 <code>openRepository()</code>로 다시 여세요.  <code>true</code>이면 <code>depth</code>는 무시돼요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">recursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">
          서브모듈을 재귀적으로 초기화하고 업데이트할지 설정해요.  
          <code>git clone --recursive</code>와 같은 동작을 해요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">sparseCheckout</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">
          모든 파일을 체크아웃하는 대신 이 디렉터리들로 콘 모드 스파스 체크아웃을 설정해요. <code>git clone --sparse</code> 다음에 <code>git sparse-checkout set</code>을 실행한 것과 같아요. 빈 배열을 넘기면 루트에 있는 파일만 체크아웃해요.
          히스토리는 전부 가져와요. <code>bare</code>나 <code>recursive</code>와 함께 쓸 수 없어요. 디렉터리를 해석하는 방법은 <code>Repository.sparseCheckoutSet()</code>을 참고하세요. 실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.
        </p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">
      클론 작업을 취소할 수 있도록 <code>AbortSignal</code>을 설정할 수 있어요.
    </p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">클론된 리포지토리를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options.fetch.credential</code>에 <code>type</code>별 필수 필드(<code>SSHKeyFromPath</code>의 <code>privateKeyPath</code>, <code>SSHKey</code>의 <code>privateKey</code>, <code>Plain</code>의 <code>password</code>, <code>Username</code>의 <code>username</code>)가 없으면 <code>InvalidArg</code> 오류가 발생해요. 인증이 필요 없는 리모트에도 적용돼요. clone 작업이 실패해도 오류가 발생해요.</p>
  </li>
</ul>

## 예제

`https://` 프로토콜을 사용해 리포지토리 클론해요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository(
  'https://github.com/toss/es-git',
  '/path/to/clone',
);
```

`git://` 프로토콜을 사용해 리포지토리 클론해요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository(
  'git@github.com:toss/es-git',
  '/path/to/clone',
);
```

인증 정보를 사용해 리포지토리 클론해요.

```ts
import { cloneRepository } from 'es-git';

// SSH 에이전트를 사용해 인증
const repo = await cloneRepository('git@github.com:toss/es-git', '.', {
  fetch: {
    credential: {
      type: 'SSHKeyFromAgent',
    },
  },
});
```

서버가 인증을 요청할 때만 토큰을 읽어 리포지토리를 클론해요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '.', {
  fetch: {
    credential: async () => ({ type: 'Plain', password: await readTokenFromKeychain() }),
  },
});
```

최신 커밋만 가져오는 얕은 클론을 해요.

```ts
import { cloneRepository } from 'es-git';

const repo = await cloneRepository('https://github.com/toss/es-git', '/path/to/clone', {
  fetch: { depth: 1 },
});
console.log(repo.isShallow()); // true

// 나머지 히스토리는 나중에 가져와요.
await repo.getRemote('origin').fetch([], { fetch: { unshallow: true } });
console.log(repo.isShallow()); // false
```
