# Repository

## cloneRepository {#cloneRepository}

원격 리포지토리를 로컬로 클론해요.

이 메서드는 지정된 옵션을 사용해 특정 URL의 리포지토리를 지정된 로컬 경로로 클론해요.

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
                <p class="param-description">push 시 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조의 이름이고 두 번째는 서버에서 보낸 상태 메시지예요. 리모트가 참조를 받아들였으면 이미 최신이었던 경우에도 상태가 <code>null</code>이에요. <code>null</code>이 아니면 push가 거부된 거예요.</p>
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
    `fetch` 작업에 사용할 프록시(proxy) 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.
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
          git처럼 <code>submodule.&lt;name&gt;.update</code>가 <code>none</code>인 서브모듈은 클론하지 않아요. 초기화만 하고 디렉터리는 비워 둬요. 이 서브모듈은 <code>Submodule.update()</code>로 클론할 수 있어요.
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

### 예제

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

## discoverRepository {#discoverRepository}

주어진 경로 또는 상위 디렉터리에서 기존 리포지토리를 찾아 열어요.

이 함수는 `path`에서 시작해 파일 시스템을 위로 탐색하며 `.git` 디렉터리를 찾을 때까지 반복해요.

```ts
function discoverRepository(
  path: string,
  options?: DiscoverRepositoryOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
      리포지토리를 검색할 디렉터리 경로예요.
    </p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DiscoverRepositoryOptions</span>
    <br>
    <p class="param-description">탐색 범위를 제한하는 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ceilingDirs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">상위 디렉터리를 탐색할 때 진입하지 않고 멈출 절대 경로들이에요. 상대 경로는 무시해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">crossFs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">상위 디렉터리를 탐색할 때 파일시스템 경계를 넘어 계속할지 여부예요 (stat의 st_dev 값이 변경될 때 감지해요). <code>openRepository()</code>와 달리 기본값은 <code>true</code>예요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">
      검색 작업을 취소할 수 있도록 `AbortSignal`을 설정할 수 있어요.
    </p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description"> 발견된 Git 리포지토리를 반환해요.</p>
  </li>
</ul>

## initRepository {#initRepository}

지정된 디렉터리에 새로운 리포지토리를 생성해요.

```ts
function initRepository(
  path: string,
  options?: RepositoryInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">새로운 리포지토리를 생성할 디렉터리 경로예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RepositoryInitOptions</span>
    <br>
    <p class="param-description">리포지토리 초기화 방식을 설정하는 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>bare</code> 리포지토리로 생성할지 설정해요. <code>true</code>로 설정하면 워킹 디렉터리 없이 <code>.git</code> 디렉터리만 생성돼요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">description</span><span class="param-type">string</span>
        <br>
         <p class="param-description">
          <code>.git/description</code> 파일의 내용을 설정해요.  
          설정하지 않으면 기본 템플릿 내용이 사용돼요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">externalTemplate</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">외부 템플릿을 사용할지 설정해요. 활성화하면 <code>templatePath</code>를 먼저 확인한 후, <code>git config init.templatedir</code>, <code>/usr/share/git-core/templates</code>(Windows에서는 설치된 Git의 템플릿, 존재하는 경우) 순서로 검색해요. 비활성화해도 <code>templatePath</code>를 설정했다면 그 템플릿은 사용해요. 기본값은 <code>true</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">initialHead</span><span class="param-type">string</span>
        <br>
        <p class="param-description"><code>HEAD</code>가 가리킬 브랜치 이름을 설정해요. 설정하지 않으면 Git의 기본 설정을 따르고, <code>refs/</code>로 시작하지 않으면 자동으로 <code>refs/heads/</code>가 추가돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mkdir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">필요한 경우 리포지토리 경로를 자동으로 생성할지 설정해요. 기본값은 <code>true</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mkpath</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">리포지토리 및 워킹 디렉터리 경로를 자동으로 생성할지 설정해요. 기본값은 <code>true</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-type">number</span>
        <br>
        <p class="param-description"><code>RepositoryInit</code> 상수 중 하나를 설정하거나, 사용자 지정 값을 입력할 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noDotgitDir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">기본적으로 <code>.git/</code> 디렉터리가 리포지토리 경로에 자동으로 추가되지만, 이 옵션을 설정하면 해당 동작을 방지할 수 있어요. 기본값은 <code>false</code>예요.<code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noReinit</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">해당 경로에 이미 리포지토리가 존재하는 경우 오류를 발생시킬지 설정해요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">originUrl</span><span class="param-type">string</span>
        <br>
        <p class="param-description"> 설정하면 <code>origin</code> 리모트가 자동으로 추가돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">templatePath</span><span class="param-type">string</span>
        <br>
        <p class="param-description">가장 먼저 확인할 템플릿 디렉터리 경로를 설정해요. <code>externalTemplate</code>이 <code>false</code>여도 사용해요. 설정하지 않으면 기본 위치에서 템플릿을 검색하고, <code>externalTemplate</code>이 <code>false</code>면 검색하지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">workdirPath</span><span class="param-type">string</span>
        <br>
        <p class="param-description">워킹 디렉터리의 경로를 설정해요. 상대 경로를 입력하면 리포지토리 경로를 기준으로 설정돼요. <code>bare</code> 리포지토리가 아닌 경우 <code>.git</code> 내부에 <code>gitlink</code> 파일이 생성돼요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">초기화 작업을 취소할 수 있도록 <code>AbortSignal</code>을 설정할 수 있어요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description"> 생성된 리포지토리를 반환해요.</p>
  </li>
</ul>

### 예제

기본 예시예요.

```ts
import { initRepository } from 'es-git';

const repo = await initRepository('/path/to/repo');
```

`bare` 리포지토리를 생성해요.

```ts
import { initRepository } from 'es-git';

const repo = await initRepository('/path/to/repo.git', {
  bare: true,
});
```

## openRepository {#openRepository}

주어진 경로에서 기존 리포지토리를 열어요.

```ts
function openRepository(
  path: string,
  options?: RepositoryOpenOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">이미 존재하는 리포지토리가 위치한 디렉터리 경로예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RepositoryOpenOptions</span>
    <br>
    <p class="param-description">리포지토리를 오픈할 때 적용할 옵션들을 설정할 수 있어요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">bare</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션이 <code>true</code>로 설정되면, 리포지토리가 bare하지 않더라도 강제로 bare 형태로 열며, 워킹 디렉터리는 무시하고 리포지토리 구성을 성능 향상을 위해 지연해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ceilingDirs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">상위 디렉터리를 탐색할 때 진입하지 않고 멈출 절대 경로들이에요. 상대 경로는 무시해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">crossFs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션이 <code>true</code>로 설정되면, 상위 디렉터리를 탐색할 때 파일시스템 경계를 넘어 계속해요 (stat의 st_dev 값이 변경될 때 감지해요). 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">fromEnv</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션이 <code>true</code>로 설정되면, <code>open</code>은 다른 옵션과 <code>ceilingDirs</code>를 무시하고 git이 사용하는 환경 변수를 따르게 돼요. 다만, <code>path</code>가 <code>$GIT_DIR</code>을 덮어써요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noDotgit</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션이 <code>true</code>로 설정되면, <code>path</code>에 <code>/.git</code>을 덧붙이지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noSearch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션이 <code>true</code>로 설정되면, 경로가 리포지토리를 직접 가리켜야 해요. 그렇지 않으면 <code>open</code>이 상위 디렉터리로 탐색해요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">작업을 취소할 수 있도록 <code>AbortSignal</code>을 설정할 수 있어요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">열린 리포지토리를 반환해요.</p>
  </li>
</ul>

### 예제

기본 예시

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
```

`bare` 리포지토리를 열어요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo.git', {
  bare: true,
});
```

## openRepositoryFromWorktree {#openRepositoryFromWorktree}

워크트리에서 리포지토리를 열어요.

주어진 워크트리와 연결된 리포지토리를 열어요.

```ts
function openRepositoryFromWorktree(worktree: Worktree): Repository;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">worktree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Worktree</span>
    <br>
    <p class="param-description">리포지토리를 열 워크트리.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Repository</span>
    <br>
    <p class="param-description">리포지토리 인스턴스.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리 열기에 실패하면 오류를 발생시켜요.</p>
  </li>
</ul>

### 예제

워크트리에서 리포지토리를 열어요.

```ts
import { openWorktreeFromRepository, openRepositoryFromWorktree } from 'es-git';

const worktree = await openWorktreeFromRepository(repo);
const repo = openRepositoryFromWorktree(worktree);
```

## addIgnoreRule {#addIgnoreRule}

리포지토리에 무시 규칙을 추가해요.

이것은 리포지토리에 무시 규칙을 추가해요. 이 규칙들은
기존의 무시 규칙들(.gitignore 파일 등)과 함께 사용돼요.

```ts
addIgnoreRule(rules: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">rules</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">추가할 규칙들, 줄바꿈으로 구분</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
repo.addIgnoreRule("node_modules/");
```

## analyzeMerge {#analyzeMerge}

주어진 브랜치를 분석하고 리포지토리의 HEAD에 병합할 수 있는 기회를 결정해요.

```ts
analyzeMergeFor(theirHeads: AnnotatedCommit[]): MergeAnalysisResult;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">theirHeads</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">병합할 대상 헤드.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">MergeAnalysisResult</span>
    <br>
    <p class="param-description">병합 분석 결과.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">analysis</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">MergeAnalysis</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForward</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">주어진 병합 입력이 HEAD에서 fast-forward이며 병합을 수행할 필요가 없어요. 대신 클라이언트는 주어진 병합 입력을 체크아웃할 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합이 불가능해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">normal</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;일반&quot; 병합이에요. HEAD와 주어진 병합 입력 모두 공통 조상에서 분기되었어요. 분기된 커밋은 병합되어야 해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">unborn</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">현재 리포지토리의 HEAD가 &quot;unborn&quot; 상태이며 유효한 커밋을 가리키지 않아요. 병합을 수행할 수 없지만, 호출자는 HEAD를 대상 커밋으로 설정할 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">upToDate</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">주어진 모든 병합 입력이 HEAD에서 도달 가능해요. 이는 리포지토리가 최신 상태이며 병합을 수행할 필요가 없음을 의미해요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">preference</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">MergePreference</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForwardOnly</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>merge.ff=only</code> 구성 설정이 있으며, 사용자가 fast-forward 병합만 원한다는 것을 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noFastForward</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>merge.ff=false</code> 구성 설정이 있으며, 사용자가 fast-forward 병합을 허용하지 않으려 한다는 것을 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합에 대한 선호 동작을 제안하는 구성이 없어요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

## analyzeMergeForRef {#analyzeMergeForRef}

주어진 브랜치를 분석하고 참조에 병합할 수 있는 기회를 결정해요.

```ts
analyzeMergeForRef(ourRef: Reference, theirHeads: AnnotatedCommit[]): MergeAnalysisResult;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ourRef</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Reference</span>
    <br>
    <p class="param-description">분석을 수행할 참조.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirHeads</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">병합할 헤드.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">MergeAnalysisResult</span>
    <br>
    <p class="param-description">병합 분석 결과.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">analysis</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">MergeAnalysis</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForward</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">주어진 병합 입력이 HEAD에서 빨리 감기(fast-forward)이므로 병합을 수행할 필요가 없어요. 대신, 클라이언트는 주어진 병합 입력을 체크아웃할 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합이 불가능해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">normal</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;일반&quot; 병합으로, HEAD와 주어진 병합 입력 모두 공통 조상에서 분기되었어요. 분기된 커밋을 병합해야 해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">unborn</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">현재 리포지토리의 HEAD가 &quot;unborn&quot; 상태이며 유효한 커밋을 가리키지 않아요. 병합을 수행할 수 없지만, 호출자는 HEAD를 대상 커밋으로 설정하고 싶을 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">upToDate</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">주어진 모든 병합 입력이 HEAD에서 도달 가능하므로, 리포지토리가 최신 상태이며 병합을 수행할 필요가 없어요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">preference</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">MergePreference</span>
        <br>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">fastForwardOnly</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>merge.ff=only</code> 구성 설정이 있으며, 사용자가 빨리 감기(fast-forward) 병합만 원한다는 것을 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noFastForward</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>merge.ff=false</code> 구성 설정이 있으며, 사용자가 빨리 감기(fast-forward) 병합을 허용하지 않으려 한다는 것을 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">none</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합에 대한 선호 동작을 제안하는 구성이 없어요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

## apply {#apply}

주어진 리포지토리에 Diff를 적용해서 작업 디렉터리, 인덱스 또는 둘 다에 직접 변경 사항을 반영해요.

```ts
apply(diff: Diff, location: ApplyLocation, options?: ApplyOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">적용할 diff</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">location</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ApplyLocation</span>
    <br>
    <p class="param-description">적용할 위치</p>
    <p class="param-description">git_apply의 가능한 적용 위치<br>&lt;https://libgit2.org/libgit2/#HEAD/type/git_apply_options&gt; 참고</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | ApplyOptions</span>
    <br>
    <p class="param-description">apply에 대한 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">check</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">실제로 변경 사항을 만들지 않고 패치가 적용되는지만 테스트해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있고 diff가 그 밖의 파일을 건드리거나 그런 파일이 있는 디렉터리의 자리에 파일을 추가하면 에러를 던져요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## applyToTree {#applyToTree}

제공된 트리에 Diff를 적용하고, 결과 Index를 반환해요.

```ts
applyToTree(
  tree: Tree,
  diff: Diff,
  options?: ApplyOptions | null | undefined
): Index;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">diff를 적용할 트리</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">적용할 diff</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | ApplyOptions</span>
    <br>
    <p class="param-description">apply에 대한 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">check</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">실제로 변경하지 않고, 패치가 적용되는지만 테스트해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">적용 결과의 postimage</p>
  </li>
</ul>

## blameFile {#blameFile}

지정된 경로의 파일에 대한 blame 개체를 생성해요

```ts
blameFile(path: string, options?: BlameOptions): Blame;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">blame할 파일의 경로</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | BlameOptions</span>
    <br>
    <p class="param-description">blame 동작을 제어하는 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">firstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">첫 번째 부모만 따라가며 도달 가능한 커밋으로 검색을 제한해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">공백 차이를 무시해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxLine</span><span class="param-type">number</span>
        <br>
        <p class="param-description">blame할 최대 줄 번호 (1부터 시작하는 인덱스)</p>
      </li>
      <li class="param-li">
        <span class="param-name">minLine</span><span class="param-type">number</span>
        <br>
        <p class="param-description">blame할 최소 줄 번호 (1부터 시작하는 인덱스)</p>
      </li>
      <li class="param-li">
        <span class="param-name">newestCommit</span><span class="param-type">string</span>
        <br>
        <p class="param-description">고려할 가장 최신 커밋의 oid. 기본값은 HEAD예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">oldestCommit</span><span class="param-type">string</span>
        <br>
        <p class="param-description">고려할 가장 오래된 커밋의 oid. blame 알고리즘은 이 커밋에 도달하면 중단해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">작업 중인 파일의 경로. 경로는 리포지토리 루트에 상대적이어야 해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesAnyCommitCopies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">어떤 커밋에든 존재하는 다른 파일에서 복사된 줄을 추적해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesSameCommitCopies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">같은 커밋에 존재하는 다른 파일에서 복사된 줄을 추적해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackCopiesSameCommitMoves</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">같은 커밋에서 파일 간에 이동한 줄을 추적해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">trackLinesMovement</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 내에서 이동한 줄을 추적해요. 이것은 git-blame -M 옵션이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useMailmap</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">mailmap 파일을 사용하여 작성자와 커미터의 이름과 이메일 주소를 정식 실명과 이메일 주소로 매핑해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blame</span>
    <br>
    <p class="param-description">지정된 파일에 대한 Blame 개체</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">파일이 존재하지 않거나 열 수 없는 경우, 또는 <code>newestCommit</code>이나 <code>oldestCommit</code>이 개체 ID가 아닌 경우</p>
  </li>
</ul>

### 예제

```ts
// 전체 파일을 blame
const blame = repo.blameFile('path/to/file.js');

// 한 줄만 blame
const lineBlame = repo.blameFile('path/to/file.js', { minLine: 10, maxLine: 10 });

// 줄 범위를 blame
const rangeBlame = repo.blameFile('path/to/file.js', { minLine: 5, maxLine: 15 });
```

## branches {#branches}

브랜치를 순회하는 반복자를 만들어요.

```ts
branches(filter?: BranchesFilter | null | undefined): Branches;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">filter</span><span class="param-type">null | BranchesFilter</span>
    <br>
    <p class="param-description">브랜치 반복자를 위한 필터에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">type</span><span class="param-type">BranchType</span>
        <br>
        <p class="param-description">필터할 브랜치 유형이에요.</p>
        <p class="param-description">- <code>Local</code> : 원격에 없는 로컬 브랜치에요.<br>- <code>Remote</code> : 원격 브랜치에요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branches</span>
    <br>
    <p class="param-description">브랜치를 순회하는 반복자</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름이 올바른 UTF-8이 아닌 브랜치에서 이터레이터가 <code>InvalidUtf8</code> 오류를 던져요. 같은 이터레이터를 다시 순회하면 그다음 브랜치부터 이어져요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

for (const branch of repo.branches()) {
  console.log(branch.type); // "Local"
  console.log(branch.name); // "main"
}
```

## checkoutHead {#checkoutHead}

HEAD가 가리키는 커밋의 내용과 일치하도록 인덱스와 작업 트리의 파일을 업데이트해요.

리포지토리에 이미 인덱스가 있으면 파일을 HEAD와 비교해요. 그래서 `setHead()` 직후에 호출하면 `force`를 설정하지 않는 한 두 커밋 사이에 달라진 파일을 쓰지 않아요. `recreateMissing`은 없는 파일만 써요. 브랜치를 전환하려면 `setHead()`보다 먼저 새 커밋으로 `checkoutTree()`를 호출하세요.

`force`를 설정해도 작업 디렉터리의 파일이 이미 HEAD와 같으면 스테이징한 변경은 인덱스에 남아요.

```ts
checkoutHead(options?: CheckoutOptions | undefined | null): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CheckoutOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 체크아웃을 취소하는 대신 충돌이 있어도 안전한 파일 업데이트를 적용해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 조상 쪽 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대해 일반 병합 파일을 작성해야 하는지 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 디렉토리가 생성되는 모드를 설정해요. 기본값은 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">CRLF 변환 같은 필터를 적용할지 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 처리해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 파일이 생성되는 모드를 설정해요. 기본값은 blob에 의해 지정된 0644 또는 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리를 대상과 일치시키기 위해 필요한 모든 작업을 수행하며, 수정된 파일을 잠재적으로 삭제할 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 우리 쪽 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃 중 무시된 파일을 덮어써야 하는지 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 경로를 추가해요. 경로는 <code>disablePathspecMatch</code>가 설정되지 않는 한 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로가 지정되지 않으면 모든 파일이 체크아웃돼요. 그렇지 않으면 지정된 경로만 체크아웃돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 전에 인덱스와 git 속성을 디스크에서 새로 고쳐야 하는지 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 무시된 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 추적되지 않는 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 안전하게 수행되어야 함을 나타내며, 새 파일 생성은 허용하지만 기존 파일이나 변경 사항은 덮어쓰지 않아요. 이것이 기본값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너뛰어요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 디렉토리 설정</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 그들 쪽 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 업데이트된 파일 정보를 인덱스에 쓰지 못하게 해요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이미 존재하는 파일의 내용만 업데이트해요. 설정하면 파일이 생성되거나 삭제되지 않아요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 2 버전(&quot;ours&quot;)을 사용하여 진행해야 하는지 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 3 버전(&quot;theirs&quot;)을 사용하여 진행해야 하는지 나타내요. 기본값은 false예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있을 때 <code>force</code>나 <code>recreateMissing</code>을 설정하면 에러를 던져요. 이 옵션은 스파스 체크아웃과 상관없이 모든 파일을 쓰기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## checkoutIndex {#checkoutIndex}

작업 트리의 파일들을 인덱스의 내용과 일치하도록 업데이트해요.

```ts
checkoutIndex(
  index?: Index | undefined | null,
  options?: CheckoutOptions | undefined | null,
): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-type">null | Index</span>
    <br>
    <p class="param-description">체크아웃할 인덱스. 제공되지 않으면 리포지토리의 인덱스를 사용해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CheckoutOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 충돌이 있을 때 체크아웃을 취소하는 대신 안전한 파일 업데이트를 적용해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 조상 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대해 일반 병합 파일을 작성해야 하는지를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 디렉토리가 생성되는 모드를 설정해요. 기본값은 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 처리해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 파일이 생성되는 모드를 설정해요. 기본값은 blob에서 지정한 대로 0644 또는 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">수정된 파일을 잠재적으로 삭제하는 것을 포함하여 작업 디렉토리를 대상과 일치시키기 위해 필요한 모든 조치를 취해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 우리 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃 중에 무시된 파일을 덮어쓸지 여부를 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 경로를 추가해요. <code>disablePathspecMatch</code>가 설정되지 않는 한 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로가 지정되지 않으면 모든 파일이 체크아웃돼요. 그렇지 않으면 지정된 경로만 체크아웃돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 전에 인덱스와 git 속성을 디스크에서 새로 고쳐야 하는지를 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 무시된 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 추적되지 않은 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 안전하게 수행되어야 함을 나타내며, 새 파일 생성은 허용하지만 기존 파일이나 변경 사항은 덮어쓰지 않아요. 이것이 기본값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너뛰어요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 디렉토리를 설정</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 그들 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 업데이트된 파일의 정보를 인덱스에 쓰는 것을 방지해요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이미 존재하는 파일의 내용만 업데이트해요. 설정하면 파일이 생성되거나 삭제되지 않아요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌 시 파일의 스테이지 2 버전(&quot;ours&quot;)을 사용하여 체크아웃을 진행할지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌 시 파일의 스테이지 3 버전(&quot;theirs&quot;)을 사용하여 체크아웃을 진행할지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있을 때 <code>force</code>나 <code>recreateMissing</code>을 설정하면 에러를 던져요. 이 옵션은 스파스 체크아웃과 상관없이 모든 파일을 쓰기 때문이에요. 인덱스에 스파스 체크아웃 밖의 파일이 추가되거나 바뀌어 있거나, 그런 파일이 있는 디렉터리 자리에 파일이 있어도 에러를 던져요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## checkoutTree {#checkoutTree}

treeish가 가리키는 트리의 내용과 일치하도록 인덱스와 작업 트리의 파일을 업데이트해요.

```ts
checkoutTree(treeish: GitObject, options?: CheckoutOptions | undefined | null): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">treeish</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">트리를 가리키는 Git 개체</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CheckoutOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 체크아웃을 취소하는 대신 충돌이 있어도 안전한 파일 업데이트를 적용해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 조상 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대해 일반 병합 파일을 작성해야 하는지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 디렉토리가 생성되는 모드를 설정해요. 기본값은 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 처리해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 파일이 생성되는 모드를 설정해요. 기본값은 blob에서 지정한 대로 0644 또는 0755예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">수정된 파일을 잠재적으로 삭제하는 것을 포함하여 작업 디렉토리를 대상과 일치시키는 데 필요한 모든 조치를 취해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 우리 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃 중에 무시된 파일을 덮어써야 하는지 여부를 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 경로를 추가해요. 경로는 <code>disablePathspecMatch</code>가 설정되지 않는 한 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로가 지정되지 않으면 모든 파일이 체크아웃돼요. 그렇지 않으면 지정된 경로만 체크아웃돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 전에 인덱스와 git 속성을 디스크에서 새로고침해야 하는지 여부를 나타내요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 무시된 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 추적되지 않은 파일을 제거해요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 안전하게 수행되어야 함을 나타내요. 새 파일 생성은 허용하지만 기존 파일이나 변경 사항은 덮어쓰지 않아요. 이것이 기본값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너뛰어요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 디렉토리 설정</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 그들 측 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 업데이트된 파일 정보를 인덱스에 쓰지 못하도록 해요. 기본값은 true예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이미 존재하는 파일의 내용만 업데이트해요. 설정하면 파일이 생성되거나 삭제되지 않아요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 2 버전(&quot;ours&quot;)을 사용하여 진행해야 하는지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 3 버전(&quot;theirs&quot;)을 사용하여 진행해야 하는지 여부를 나타내요. 기본값은 false예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있을 때 <code>force</code>나 <code>recreateMissing</code>을 설정하면 에러를 던져요. 이 옵션은 스파스 체크아웃과 상관없이 모든 파일을 쓰기 때문이에요. 트리가 스파스 체크아웃 밖의 파일을 추가하거나 바꿔도, 스테이징한 변경이 있는 그런 파일을 삭제해도, 그런 파일이 있는 디렉터리 자리에 파일을 둬도 에러를 던져요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## cherrypick {#cherrypick}

지정된 커밋을 HEAD에 체리픽하고 워킹 트리와 인덱스를 업데이트해요.
이 메서드는 커밋이 적용된 것처럼 인덱스와 트리를 준비하지만, 실제로 새 커밋을 만들지는 않아요.

```ts
cherrypick(
  commit: Commit,
  options?: CherrypickOptions | undefined | null,
): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">체리픽할 커밋</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CherrypickOptions</span>
    <br>
    <p class="param-description">체리픽 작업을 위한 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">워킹 디렉터리를 업데이트할 때의 체크아웃 동작을 위한 옵션</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 충돌이 있더라도 체크아웃을 취소하는 대신 안전한 파일 업데이트를 적용할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 조상(ancestor) 쪽의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 일반 병합(merge) 파일을 작성할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리를 만들 때 사용할 모드. 기본값은 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환 같은 필터를 적용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 취급할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일을 만들 때 사용할 모드. 기본값은 blob에 따라 0644 또는 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">수정된 파일을 폐기할 수도 있도록 워킹 디렉터리를 대상과 일치시키는 데 필요한 모든 동작을 수행할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 our 쪽의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃 중 무시된 파일을 덮어쓸지 여부. 기본값은 true</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 경로를 추가해요. <code>disablePathspecMatch</code>가 설정되지 않았다면 이 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로를 지정하지 않으면 모든 파일을 체크아웃해요. 그렇지 않으면 지정된 경로만 체크아웃해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 전에 디스크에서 인덱스와 git attributes를 새로 고칠지 여부. 기본값은 true</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">워킹 디렉터리에서 무시된 파일을 제거할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">워킹 디렉터리에서 추적되지 않은 파일을 제거할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">기존 파일이나 변경 사항을 덮어쓰지 않으면서 새 파일 생성은 허용하는 안전한 방식으로 체크아웃을 수행할지 여부. 기본값</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">인덱스에 병합되지 않은 항목이 있는 파일을 건너뛸지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 디렉터리</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 their 쪽의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃이 업데이트된 파일 정보을 인덱스에 기록하지 못하게 할지 여부. 기본값은 true</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트할지 여부. 설정하면 파일을 생성하거나 삭제하지 않아요. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 stage 2 버전(&quot;ours&quot;)을 사용해서 체크아웃을 진행할지 여부. 기본값은 false</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 stage 3 버전(&quot;theirs&quot;)을 사용해서 체크아웃을 진행할지 여부. 기본값은 false</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">병합 커밋의 부모 번호(1부터 시작). 병합이 이 부모를 기준으로 만든 변경사항을 적용해요. main에 병합한 브랜치라면 <code>1</code>이 main이므로, <code>1</code>을 넘기면 브랜치의 변경사항을 적용해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">병합 커밋을 체리픽할 때의 병합 해결을 위한 옵션</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일을 생성할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌이 발생하면 충돌 해결을 계속 시도하지 않고 즉시 종료할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결에서 우선할 쪽</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경을 감지할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝의 공백을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간을 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되는 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합해 재귀 병합 베이스를 만들지 않고 첫 번째 베이스만 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘을 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크로스 크로스 병합에서 가상 병합 베이스를 만들기 위해 공통 조상을 병합하는 최대 횟수. 이 제한에 도달하면 다음 조상은 병합을 시도하지 않고 그대로 사용해요. 기본값은 무제한</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일을 이름 변경으로 간주할 유사도(기본값 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">단순화된 diff 파일을 위해 영숫자가 아닌 구간을 축약할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 기록하지 않을지 여부. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일을 생성할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경을 검사할 유사도 소스의 최대 개수(기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지를 중단해요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">커밋이 병합 커밋인데 mainline이 지정되지 않은 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">체리픽 작업 중 충돌이 발생한 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 체리픽은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const cherrypickCommit = repo.getCommit('cherrypick-commit');

// Cherrypick the commit onto HEAD and working tree
repo.cherrypick(cherrypickCommit);
repo.cleanupState();

// Cherrypick the commit against our commit selecting the first parent as mainline (This is necessary because, for merge commits, there is ambiguity about which side of the merge should be treated as the baseline.)
repo.cherrypick(cherrypickCommit, { mainline: 1 });
repo.cleanupState();

// Prevent working tree changes (dry run) but compute conflicts
repo.cherrypick(cherrypickCommit, { checkoutOptions: { dryRun: true } });
repo.cleanupState();

// Cherrypick the commit against our commit selecting the first parent as mainline and prevent working tree changes (dry run) but compute conflicts
repo.cherrypick(cherrypickCommit, { mainline: 1, checkoutOptions: { dryRun: true } });
repo.cleanupState();
```

## cherrypickCommit {#cherrypickCommit}

`ourCommit`에 대해 `cherrypickCommit`의 체리픽을 적용하고, 그 결과로 생성되는 Index를 반환해요.
작업 디렉터리나 리포지토리 상태는 수정하지 않아요.
이 메서드는 디스크에 어떤 변경도 기록하지 않고 HEAD도 업데이트하지 않아요.
실제로 적용하지 않고도 체리픽 결과가 어떻게 보일지 계산하는 데 유용해요.

```ts
cherrypickCommit(
  cherrypickCommit: Commit,
  ourCommit: Commit,
  options?: CherrypickCommitOptions | undefined | null,
): Index;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">cherrypickCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">체리픽할 커밋</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">체리픽을 적용할 대상 커밋(보통 HEAD)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CherrypickCommitOptions | null</span>
    <br>
    <p class="param-description">체리픽 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">병합 커밋의 부모 번호(1부터 시작). 병합이 이 부모를 기준으로 만든 변경사항을 적용해요. main에 병합한 브랜치라면 <code>1</code>이 main이므로, <code>1</code>을 넘기면 브랜치의 변경사항을 적용해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">병합 충돌 해결 옵션.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 발생 시 충돌 해결을 계속 시도하지 않고 즉시 종료 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결 시 우선할 측면 지정.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경 감지 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간 투입 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합할 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합하여 재귀적 병합 베이스를 구성하지 않고 단순히 첫 번째 베이스를 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크리스크로스 병합 시 가상 병합 베이스를 구성하기 위해 공통 조상을 병합하는 최대 횟수. 이 한도에 도달하면 다음 조상은 병합 시도 없이 그대로 사용돼요. 기본값은 무제한.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일 이름 변경으로 간주하는 유사도 (기본값 50).</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">간소화된 diff 파일을 위해 영숫자가 아닌 영역 압축 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 쓰지 않을지 여부. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경 감지를 위해 검사할 최대 유사도 소스 수 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">인덱스 결과</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">체리픽 커밋이 머지인데 <code>mainline</code>을 지정하지 않은 경우예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">충돌이 있고 <code>mergeOptions.failOnConflict</code>가 <code>true</code>인 경우예요. 그 외에는 반환된 인덱스에 충돌이 들어 있어요.</p>
  </li>
</ul>

### 예제

```ts
// This is an example for cherrypick_commit
import { openRepository } from "es-git";

const repo = await openRepository("./path/to/repo");
const cherry = repo.getCommit("cherrypick-commit");
const target = repo.getCommit("onto-commit");

// Returns the Index resulting from the cherrypick in memory,
// without affecting HEAD or the working tree.
const idx = repo.cherrypickCommit(cherry, target);

// For a merge commit, `mainline` says which parent to use as the baseline (1 or 2).
const merge = repo.getCommit("merge-commit");
const mergeIdx = repo.cherrypickCommit(merge, target, { mainline: 1 });

// You can check for conflicts with idx.hasConflicts()
```

## cleanupState {#cleanupState}

병합, 되돌리기, 체리픽 등과 같은 진행 중인 명령과 관련된 모든 메타데이터를 제거해요. 예: `MERGE_HEAD`, `MERGE_MSG` 등.

```ts
cleanupState(): void;
```

## clearIgnoreRules {#clearIgnoreRules}

명시적으로 추가된 무시 규칙을 지워요.

기본 내부 무시 규칙으로 재설정해요.
이는 파일 시스템에 실제로 존재하는 .gitignore 파일의 규칙은 끄지 않아요.
기본 내부 무시 규칙은 ".", ".." 및 ".git" 항목을 무시해요.

```ts
clearIgnoreRules(): void;
```

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
repo.addIgnoreRule("*.log");
// 나중에 추가된 모든 규칙을 지워요
repo.clearIgnoreRules();
```

## close {#close}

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

```ts
close(): void;
```

### 예제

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

## commit {#commit}

리포지토리에 새로운 커밋을 생성해요.

`updateRef`가 `null`이 아니면 해당 레퍼런스가 이 커밋을 가리키도록 업데이트돼요.  
레퍼런스가 직접 레퍼런스가 아니면 직접 레퍼런스로 변환돼요.  
`"HEAD"`를 전달하면 현재 브랜치의 HEAD를 이 커밋으로 업데이트해요.  
레퍼런스가 존재하지 않으면 새로 생성되며, 존재하는 경우 첫 번째 부모 커밋은 해당 브랜치의 최신 커밋이어야 해요.

외부에서 서명하려면 `commitCreateBuffer`로 커밋 내용을 만들고, 두 메서드에 같은 트리,
메시지, 부모 커밋, 작성자, 커미터를 전달하세요. 작성자와 커미터의 `timestamp`도 고정해야 해요.
이 메서드는 커밋 내용을 다시 만들며, `signature`가 그 내용과 일치하는지 검증하지 않아요.
타임스탬프나 내용이 달라지면 서명이 유효하지 않게 돼요.

```ts
commit(tree: Tree, message: string, options?: CommitOptions | null | undefined): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">커밋할 트리예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">전체 커밋 메시지예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CommitOptions</span>
    <br>
    <p class="param-description">커밋을 생성할 때 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">
          작성자 정보(이름, 이메일, 시간)예요. 설정하지 않으면 리포지토리의 기본 서명을 사용해요.
          기본 서명이 없으면 오류가 발생해요.
        </p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">작성자의 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">작성자의 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">
          커미터 정보(이름, 이메일, 시간)예요. 설정하지 않으면 리포지토리의 기본 서명을 사용해요.
          기본 서명이 없으면 오류가 발생해요.
        </p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">커밋 작성자의 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">커밋 작성자의 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">parents</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">부모 커밋 ID 목록이고, 첫 번째 부모가 맨 앞이에요. ID는 줄여 써도 되지만 브랜치 이름은 쓸 수 없어요. 생략하면 부모가 없는 루트 커밋이 돼요. 현재 <code>HEAD</code>를 기본값으로 쓰지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">
          새 커밋을 가리키도록 옮길 레퍼런스의 전체 이름이에요. 예: <code>HEAD</code>, <code>refs/heads/main</code>. <code>HEAD</code>를 전달하면 현재 브랜치를 옮겨요.
          레퍼런스가 없으면 새로 만들고, 있으면 <code>parents[0]</code>이 그 레퍼런스의 현재 커밋이어야 해요.
          생략하면 어떤 레퍼런스도 옮기지 않아요. 커밋은 저장되지만 어느 브랜치에도 속하지 않아서 나중에 <code>git gc</code>가 지울 수 있어요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">signature</span><span class="param-type">string</span>
        <br>
        <p class="param-description">정확한 UTF-8 커밋 내용에 대한 ASCII-armored 형식의 서명이에요. 서명은 검증하지 않아요. <code>commitCreateBuffer</code>로 내용을 만들고, 두 메서드에 같은 작성자와 커미터 정보를 고정된 <code>timestamp</code>와 함께 전달하세요. 서명을 저장하기 전에 마지막 줄바꿈 하나를 제거해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">signatureField</span><span class="param-type">string</span>
        <br>
        <p class="param-description">서명을 저장할 헤더 필드 이름이에요. 비어 있으면 안 되고, 공백 문자나 NUL 바이트를 포함할 수 없어요. 제공하지 않으면 기본 서명 필드(gpgsig)가 사용돼요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">
      생성된 커밋의 SHA-1 ID를 반환해요.
    </p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">명시적으로 지정한 작성자나 커미터 정보가 유효하지 않으면 오류가 발생해요. 예를 들어 이름이나 이메일이 비어 있거나 <code>&lt;</code>, <code>&gt;</code>, NUL 바이트를 포함하는 경우예요. 생략한 정보에 사용할 리포지토리 기본 서명이 없거나, 부모 커밋이 존재하지 않거나, <code>updateRef</code>를 업데이트할 수 없는 경우에도 오류가 발생해요. 서명된 커밋에서는 <code>signatureField</code>가 비어 있거나 공백 문자 또는 NUL 바이트를 포함해도 오류가 발생해요. 유효하지 않은 명시적 작성자나 커미터 정보를 리포지토리 기본값으로 대체하지 않아요.</p>
  </li>
</ul>

## commitCreateBuffer {#commitCreateBuffer}

외부에서 서명할 커밋 객체의 원본 내용을 만들어요.

서명되지 않은 커밋 내용을 만들지만 객체 데이터베이스에는 저장하지 않아요.
반환된 문자열의 UTF-8 바이트를 그대로 서명한 뒤 `commit`에 `signature`와 `updateRef`를
전달하면 서명된 커밋을 저장하고 레퍼런스를 갱신할 수 있어요.
레퍼런스를 갱신하지 않고 객체만 저장하려면 `commitSigned`를 사용하세요.
공백이나 줄바꿈을 포함해 내용을 변경하면 서명이 유효하지 않게 돼요.

`commit`을 사용할 때는 두 메서드에 같은 트리, 메시지, 부모 커밋, 작성자, 커미터를
전달하고 작성자와 커미터의 `timestamp`를 고정하세요. 그렇지 않으면 `commit`이
내용을 다시 만들 때 타임스탬프가 달라질 수 있어요. 두 저장 메서드 모두 서명을 검증하지 않아요.

```ts
commitCreateBuffer(
  tree: Tree,
  message: string,
  options?: CommitCreateBufferOptions | null | undefined,
): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">tree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">커밋 내용을 만들 트리 객체예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋 메시지예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">CommitCreateBufferOptions | null</span>
    <br>
    <p class="param-description">커밋 내용 생성 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">작성자 정보(이름, 이메일, 시간)예요. 지정하지 않으면 리포지토리의 기본 서명을 사용해요. 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용할 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용할 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">커미터 정보(이름, 이메일, 시간)예요. 지정하지 않으면 리포지토리의 기본 서명을 사용해요. 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용할 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용할 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">parents</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">부모 커밋 ID 목록이에요. 첫 번째 부모는 이 커밋이 바로 뒤를 잇는 커밋이에요. 루트 커밋을 만들려면 생략하세요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">외부에서 서명할 커밋 내용이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">작성자나 커미터 정보가 유효하지 않거나, 기본 서명이 설정되어 있지 않거나,<br>부모 커밋이 존재하지 않을 때 발생해요.</p>
  </li>
</ul>

### 예제

```ts
import { execFileSync } from 'node:child_process';

// Requires GPG with a signing key configured.
const identity = {
  name: 'Seokju Na',
  email: 'seokju.me@toss.im',
  timestamp: Math.floor(Date.now() / 1000),
  offset: 0,
};
const options = { author: identity, committer: identity, parents: [repo.head().target()!] };
const content = repo.commitCreateBuffer(tree, 'signed commit', options);
const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  input: Buffer.from(content, 'utf8'),
}).toString('utf8');
const oid = repo.commit(tree, 'signed commit', { ...options, signature, updateRef: 'HEAD' });
```

## commitSigned {#commitSigned}

외부에서 서명한 커밋 내용으로 서명된 커밋을 만들어요.

서명된 커밋을 객체 데이터베이스에 저장하지만 `HEAD`나 다른 레퍼런스는 갱신하지 않아요.
레퍼런스도 갱신하려면 `commit`에 `signature`와 `updateRef`를 전달하세요.
`signatureField`를 생략하면 Git의 기본 필드인 `gpgsig`를 사용해요. 서명 자체는 검증하지 않아요.
서명을 저장하기 전에 마지막 줄바꿈 하나를 제거해요.

```ts
commitSigned(commitContent: string, signature: string, signatureField?: string | null | undefined): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commitContent</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description"><code>commitCreateBuffer</code>가 반환한 커밋 내용이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description"><code>commitContent</code>에 대한 ASCII-armored 형식의 서명이에요. <code>gpg --detach-sign --armor</code>나 <code>ssh-keygen -Y sign -n git</code>의 출력이 여기에 해당해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signatureField</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">헤더 필드 이름이에요. 기본값은 <code>gpgsig</code>예요. 비어 있으면 안 되고, 공백 문자나 NUL 바이트를 포함할 수 없어요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">생성한 커밋의 ID(SHA1)예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">커밋 내용을 파싱할 수 없거나, 트리나 부모 커밋이 존재하지 않거나,<br>인자에 NUL 바이트가 있거나, 서명 필드가 비어 있거나 공백 문자를 포함할 때 발생해요.</p>
  </li>
</ul>

### 예제

```ts
import { execFileSync } from 'node:child_process';

// Requires GPG with a signing key configured.
const content = repo.commitCreateBuffer(tree, 'signed commit', {
  parents: [repo.head().target()!],
});
const signature = execFileSync('gpg', ['--detach-sign', '--armor'], {
  input: Buffer.from(content, 'utf8'),
}).toString('utf8');
const oid = repo.commitSigned(content, signature); // HEAD is unchanged.
```

## config {#config}

이 리포지토리의 구성 파일을 가져와요.

```ts
config(): Config;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">구성 파일이 설정되지 않은 경우, 전역 및 시스템 구성(사용 가능한 경우)을 포함하여 리포지토리에 설정된 기본 구성이 반환돼요.</p>
  </li>
</ul>

## createAnnotationTag {#createAnnotationTag}

리포지토리에서 개체를 기반으로 주석 태그(annotation tag)를 생성해요.

이 메서드는 레퍼런스를 생성하지 않고 태그 개체만 만들어요.  
태그 이름은 유효성을 검사하며, 아래 문자는 사용할 수 없어요.
- `~`, `^`, `:`, `\`, `?`, `[`, `*`
- `".."`, `"@{"` (특수한 의미를 가짐)

```ts
createAnnotationTag(
  name: string,
  target: GitObject,
  message: string,
  options?: CreateAnnotationTagOptions | null | undefined,
): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">태그 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">이 태그가 가리킬 Git 개체예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">태그 메시지예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateAnnotationTagOptions</span>
    <br>
    <p class="param-description">태그 생성 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">tagger</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">
          태그 작성자의 서명이에요.  
          설정하지 않으면 리포지토리의 기본 서명을 사용해요.  
          기본 서명이 없으면 오류가 발생해요.
        </p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">태그 작성자의 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">태그 작성자의 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">생성된 태그의 OID(SHA-1)를 반환해요.</p>
  </li>
</ul>

## createBranch {#createBranch}

특정 커밋을 가리키는 새로운 브랜치를 생성해요.

```ts
createBranch(
  branchName: string,
  target: Commit,
  options?: CreateBranchOptions | null | undefined,
): Branch;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">새로운 브랜치의 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">이 브랜치가 가리킬 대상 커밋이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateBranchOptions</span>
    <br>
    <p class="param-description">브랜치를 생성할 때의 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>force</code>가 true면, 주어진 이름으로 이미 참조가 존재할 경우 그것이 대체돼요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">새로 생성된 브랜치예요.</p>
  </li>
</ul>

## createLightweightTag {#createLightweightTag}

대상 개체를 가리키는 새로운 경량 태그(lightweight tag)를 생성해요.

이 메서드는 대상 개체를 가리키는 직접 레퍼런스를 생성해요.

```ts
createLightweightTag(
  name: string,
  target: GitObject,
  options?: CreateLightweightTagOptions | null | undefined,
): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">태그 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">이 태그가 가리킬 Git 개체예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateLightweightTagOptions</span>
    <br>
    <p class="param-description">태그 생성 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">
          <code>force</code>가 <code>true</code>이면,  
          동일한 이름의 레퍼런스가 이미 존재하더라도 덮어써요.
        </p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">생성된 태그의 OID(SHA-1)를 반환해요.</p>
  </li>
</ul>

## createRemote {#createRemote}

리포지토리 설정에 기본 fetch refspec을 가진 리모트를 추가해요.

```ts
createRemote(name: string, url: string, options?: CreateRemoteOptions | null | undefined): Remote;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">리모트의 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">리모트의 URL이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateRemoteOptions</span>
    <br>
    <p class="param-description">리모트 생성 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetchRefspec</span><span class="param-type">string</span>
        <br>
        <p class="param-description">리모트에서 데이터를 가져올(fetch) refspec을 설정해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Remote</span>
    <br>
    <p class="param-description">생성된 리모트를 반환해요.</p>
  </li>
</ul>

## createTag {#createTag}

리포지토리에서 개체를 기반으로 새 태그를 생성해요.

이 메서드는 태그 개체뿐만 아니라, 해당 태그를 가리키는 레퍼런스도 함께 생성해요.  
태그 이름은 유효성을 검사하며, 아래 문자는 사용할 수 없어요.
- `~`, `^`, `:`, `\`, `?`, `[`, `*`
- `".."`, `"@{"` (특수한 의미를 가짐)

```ts
createTag(
  name: string,
  target: GitObject,
  message: string,
  options?: CreateTagOptions | null | undefined,
): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">태그 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">GitObject</span>
    <br>
    <p class="param-description">이 태그가 가리킬 Git 개체예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">message</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">태그 메시지예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateTagOptions</span>
    <br>
    <p class="param-description">태그 생성 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">
          <code>force</code>가 <code>true</code>이면,  
          동일한 이름의 태그가 존재하더라도 덮어써요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">tagger</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">
          태그 작성자의 서명이에요.  
          설정하지 않으면 리포지토리의 기본 서명을 사용해요.  
          기본 서명이 없으면 오류가 발생해요.
        </p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">태그 작성자의 이메일 주소예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">태그 작성자의 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">생성된 태그의 OID(SHA-1)를 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const commit = repo.getCommit('828954df9f08dc8e172447cdacf0ddea1adf9e63');

const sha = repo.createTag(
  'mytag',
  commit.asObject(),
  'this is my tag message',
  {
    tagger: {
      name: 'Seokju Na',
      email: 'seokju.me@toss.im',
    },
  },
);
const tag = repo.getTag(sha);
console.log(tag.name()); // "mytag"
console.log(tag.target().id()); // "828954df9f08dc8e172447cdacf0ddea1adf9e63"
```

## deleteNote {#deleteNote}

개체에 대한 노트를 제거해요.

`notesRef` 인수는 사용할 참조의 정규 이름이에요.
기본값은 "refs/notes/commits"예요.

지정된 id는 노트를 제거할 Git 개체의 Oid예요.

```ts
deleteNote(id: string, options?: DeleteNoteOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">노트를 제거할 Git 개체의 OID예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DeleteNoteOptions</span>
    <br>
    <p class="param-description">노트를 삭제하기 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 작성자의 서명이에요. 제공하지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 커미터의 서명이에요. 제공하지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">사용할 참조의 정규 이름이에요. 기본값은 &quot;refs/notes/commits&quot;예요.</p>
      </li>
    </ul>
  </li>
</ul>

## deleteTag {#deleteTag}

기존 태그 레퍼런스를 삭제해요.

```ts
deleteTag(name: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
      삭제할 태그의 이름이에요.  
      태그 이름의 유효성 검사는 <code>isValidTagName</code>을 참고하세요.
    </p>
  </li>
</ul>

## describe {#describe}

커밋을 설명해요

현재 커밋과 작업 트리에 대해 describe 연산을 수행해요.
`HEAD`에 대해 describe를 수행한 다음 status를 실행하고, 변경 사항이 있으면 설명이 더럽다고 간주해요.

```ts
describe(options?: DescribeOptions | null | undefined): Describe;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DescribeOptions</span>
    <br>
    <p class="param-description">describe 연산에 대한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">describeAll</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">참조 조회 전략을 설정해요. git-describe의 <code>--all</code> 옵션처럼 동작해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">describeTags</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">참조 조회 전략을 설정해요. git-describe의 <code>--tags</code> 옵션처럼 동작해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">maxCandidatesTags</span><span class="param-type">number</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">onlyFollowFirstParent</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">일치하는 태그나 참조로부터의 거리를 계산할 때, 첫 번째 부모 조상 경로만 따라갈지 여부를 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pattern</span><span class="param-type">string</span>
        <br>
      </li>
      <li class="param-li">
        <span class="param-name">showCommitOidAsFallback</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">일치하는 태그나 참조를 찾지 못해 describe 연산이 일반적으로 실패할 경우에 대한 동작을 제어해요. 이 옵션이 설정되면, 대신 커밋의 전체 ID를 보여주도록 해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Describe</span>
    <br>
    <p class="param-description">describe 인스턴스에요.</p>
  </li>
</ul>

## diffIndexToIndex {#diffIndexToIndex}

두 개의 인덱스(index)간의 차이를 비교(diff)해요.

```ts
diffIndexToIndex(
  oldIndex: Index,
  newIndex: Index,
  options?: DiffOptions | null | undefined,
): Diff;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldIndex</span><span class="param-type">Index</span>
    <br>
    <p class="param-description">이전 상태의 인덱스로, diff에서 "oldFile" 역할을 해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newIndex</span><span class="param-type">Index</span>
    <br>
    <p class="param-description">새로운 상태의 인덱스로, diff에서 "newFile" 역할을 해요.</p>
  </li>
  <li class="param-li param-li-root">
  <span class="param-name">options</span><span class="param-type">null | DiffOptions</span>
  <br>
  <p class="param-description">diff 실행 방식을 설정하는 옵션이에요.</p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">contextLines</span><span class="param-type">number</span>
      <br>
      <p class="param-description">
        변경된 부분 주변에서 표시할 동일한 코드 줄 개수를 설정해요. 기본값은 3이에요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        패스스펙(pathspec)을 사용할 때, 기본적으로 와일드카드(`fnmatch`)가 적용돼요.  
        이 옵션을 활성화하면 정확한 문자열 비교로 동작해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        기본적으로 Git은 추적되지 않은 디렉터리를 찾으면 내부 파일을 검사해요.  
        이 옵션을 활성화하면 이러한 검사를 생략하고, 디렉터리를 바로 "추적되지 않음" 상태로 설정해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 바이너리 파일로 간주하고 텍스트 diff를 비활성화해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceText</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 텍스트 파일로 간주하고 바이너리 속성 감지를 비활성화해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">idAbbrev</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    OID(Object ID) 축약 길이를 설정해요.  
    기본값은 <code>core.abbrev</code> 설정값이며, 설정되지 않았을 경우 7이에요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">빈 줄을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">대소문자를 구분하지 않고 diff를 수행할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 권한(mode) 변경을 무시할지 설정해요.  
    활성화하면 실행 권한 변경과 같은 파일 모드 변경 사항이 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    모든 서브모듈을 변경되지 않은 상태로 간주할지 설정해요.  
    활성화하면 diff에서 서브모듈 변경 사항을 무시해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">모든 공백을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        공백 개수 변경을 무시할지 설정해요.  
        (예: 공백 1개 → 2개 변경은 무시되지만, 문자 변경은 감지됨)
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">줄 끝의 공백을 무시할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    Git에서 무시(ignore)된 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 타입이 변경된(typechange) 항목을 diff에 포함할지 설정해요.  
    활성화하면, 예를 들어 파일에서 디렉터리로 변경된 경우 이를 감지할 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    <code>includeTypechange</code>가 활성화된 경우,  
    기본적으로 삭제된 블롭(blob)으로 표시되던 항목을  
    올바르게 타입 변경(typechange) 기록으로 처리해요.  
    이때, <code>newFile</code>의 모드는 트리(tree)로 설정되지만,  
    트리의 SHA 값은 제공되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    변경되지 않은 파일도 diff에 포함할지 설정해요.  
    기본적으로 변경되지 않은 파일은 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에서 추적되지 않은(untracked) 파일로 간주할지 설정해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        추적되지 않은(untracked) 파일을 diff에 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    들여쓰기와 공백을 고려하는 휴리스틱(heuristic) 알고리즘을 사용해요.  
    이를 활성화하면 애매한 diff 구간(hunk)에서도 더 나은 비교 결과를 얻을 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">interhunkLines</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    두 개의 diff 구간(hunk) 사이에 변경되지 않은 줄이  
    이 값보다 많으면 hunk를 하나로 병합해요. 기본값은 0이에요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">maxSize</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    이 크기(바이트 단위)보다 큰 블롭(blob)은 자동으로 바이너리로 처리돼요.  
    음수 값을 설정하면 이 기능을 비활성화할 수 있어요. 기본값은 512MB예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">minimal</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    최소한의 diff를 찾기 위해 추가 연산을 수행할지 설정해요.  
    활성화하면 더 정확한 diff 결과를 얻을 수 있지만, 속도가 느려질 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">newPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    새로운 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"b"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">oldPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    이전 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"a"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
  <br>
  <p class="param-description">
    diff를 적용할 파일 경로나 <code>fnmatch</code> 패턴을 설정해요.  
    지정한 패턴과 일치하는 파일만 diff에 포함돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">patience</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    "patience diff" 알고리즘을 사용할지 설정해요.  
    이 알고리즘은 변경된 줄을 보다 정확하게 매칭하지만, 성능이 느릴 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    무시(ignore)된 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 확인해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    추적되지 않은(untracked) 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 포함해 diff를 수행해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">reverse</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff의 비교 방향을 반대로 할지 설정해요.  
    기본적으로 "old → new" 비교가 수행되지만,  
    이 옵션을 활성화하면 "new → old" 순서로 비교돼요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">showBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        diff 결과에 바이너리 파일 정보를 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff 결과를 생성할 때, 변경되지 않은 파일의 이름을 포함할지 설정해요.  
    일반적으로 파일 목록을 출력하는 형식(name-only, name-status, raw)에서는  
    변경되지 않은 파일이 생략돼요.  
    하지만 패치 형식에서는 이 옵션을 활성화해도 포함되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    패치 형식의 diff를 생성할 때, 추적되지 않은(untracked) 파일의 내용을 포함할지 설정해요.  
    이 옵션을 활성화하면 <code>includeUntracked</code>도 자동으로 활성화되지만,  
    <code>recurseUntrackedDirs</code>는 활성화되지 않아요.  
    모든 추적되지 않은 파일의 내용을 포함하려면 <code>recurseUntrackedDirs</code>도 추가해야 해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff에서 <code>binary</code> 플래그를 업데이트하지 않도록 설정해요.  
    이 옵션을 사용하면 diff를 반복적으로 순회할 때  
    파일을 완전히 로드하지 않고도 hunk와 데이터 콜백을 건너뛸 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    작업 디렉터리의 파일이 인덱스와 다르게 변경되었지만,  
    OID(Object ID)가 동일한 경우 인덱스의 stat 정보를 업데이트할지 설정해요.  
    이 옵션을 활성화하지 않으면 diff는 인덱스를 수정하지 않아요.
  </p>
</li>
  </ul>
</li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">두 인덱스 간의 diff 결과를 반환해요.</p>
  </li>
</ul>

## diffIndexToWorkdir {#diffIndexToWorkdir}

리포지토리의 인덱스(index)와 작업 디렉터리(workdir) 간의 차이를 비교(diff)해요.

이 메서드는 `git diff` 명령과 동일한 동작을 해요.  
`diffTreeToWorkdir`과의 차이점에 대한 설명은 해당 메서드의 문서를 참고하세요.  
(`git diff`와 `git diff HEAD`의 차이 및 `git diff <treeish>`를 libgit2에서 구현하는 방법)

```ts
diffIndexToWorkdir(index?: Index | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-type">null | Index</span>
    <br>
    <p class="param-description">변경 전 파일(oldFile) 측에 사용할 인덱스예요.  
  변경 후 파일(newFile) 측에는 작업 디렉터리가 사용돼요.  
  인덱스를 전달하지 않으면 리포지토리의 기존 인덱스를 사용하며,  
  이 경우 diff를 생성하기 전에 인덱스가 변경되었는지 확인하고 디스크에서 새로 고쳐요.</p>
  </li>
    <li class="param-li param-li-root">
  <span class="param-name">options</span><span class="param-type">null | DiffOptions</span>
  <br>
  <p class="param-description">diff 실행 방식을 설정하는 옵션이에요.</p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">contextLines</span><span class="param-type">number</span>
      <br>
      <p class="param-description">
        변경된 부분 주변에서 표시할 동일한 코드 줄 개수를 설정해요. 기본값은 3이에요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        패스스펙(pathspec)을 사용할 때, 기본적으로 와일드카드(`fnmatch`)가 적용돼요.  
        이 옵션을 활성화하면 정확한 문자열 비교로 동작해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        기본적으로 Git은 추적되지 않은 디렉터리를 찾으면 내부 파일을 검사해요.  
        이 옵션을 활성화하면 이러한 검사를 생략하고, 디렉터리를 바로 "추적되지 않음" 상태로 설정해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 바이너리 파일로 간주하고 텍스트 diff를 비활성화해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceText</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 텍스트 파일로 간주하고 바이너리 속성 감지를 비활성화해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">idAbbrev</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    OID(Object ID) 축약 길이를 설정해요.  
    기본값은 <code>core.abbrev</code> 설정값이며, 설정되지 않았을 경우 7이에요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">빈 줄을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">대소문자를 구분하지 않고 diff를 수행할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 권한(mode) 변경을 무시할지 설정해요.  
    활성화하면 실행 권한 변경과 같은 파일 모드 변경 사항이 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    모든 서브모듈을 변경되지 않은 상태로 간주할지 설정해요.  
    활성화하면 diff에서 서브모듈 변경 사항을 무시해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">모든 공백을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        공백 개수 변경을 무시할지 설정해요.  
        (예: 공백 1개 → 2개 변경은 무시되지만, 문자 변경은 감지됨)
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">줄 끝의 공백을 무시할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    Git에서 무시(ignore)된 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 타입이 변경된(typechange) 항목을 diff에 포함할지 설정해요.  
    활성화하면, 예를 들어 파일에서 디렉터리로 변경된 경우 이를 감지할 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    <code>includeTypechange</code>가 활성화된 경우,  
    기본적으로 삭제된 블롭(blob)으로 표시되던 항목을  
    올바르게 타입 변경(typechange) 기록으로 처리해요.  
    이때, <code>newFile</code>의 모드는 트리(tree)로 설정되지만,  
    트리의 SHA 값은 제공되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    변경되지 않은 파일도 diff에 포함할지 설정해요.  
    기본적으로 변경되지 않은 파일은 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에서 추적되지 않은(untracked) 파일로 간주할지 설정해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        추적되지 않은(untracked) 파일을 diff에 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    들여쓰기와 공백을 고려하는 휴리스틱(heuristic) 알고리즘을 사용해요.  
    이를 활성화하면 애매한 diff 구간(hunk)에서도 더 나은 비교 결과를 얻을 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">interhunkLines</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    두 개의 diff 구간(hunk) 사이에 변경되지 않은 줄이  
    이 값보다 많으면 hunk를 하나로 병합해요. 기본값은 0이에요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">maxSize</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    이 크기(바이트 단위)보다 큰 블롭(blob)은 자동으로 바이너리로 처리돼요.  
    음수 값을 설정하면 이 기능을 비활성화할 수 있어요. 기본값은 512MB예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">minimal</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    최소한의 diff를 찾기 위해 추가 연산을 수행할지 설정해요.  
    활성화하면 더 정확한 diff 결과를 얻을 수 있지만, 속도가 느려질 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">newPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    새로운 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"b"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">oldPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    이전 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"a"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
  <br>
  <p class="param-description">
    diff를 적용할 파일 경로나 <code>fnmatch</code> 패턴을 설정해요.  
    지정한 패턴과 일치하는 파일만 diff에 포함돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">patience</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    "patience diff" 알고리즘을 사용할지 설정해요.  
    이 알고리즘은 변경된 줄을 보다 정확하게 매칭하지만, 성능이 느릴 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    무시(ignore)된 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 확인해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    추적되지 않은(untracked) 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 포함해 diff를 수행해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">reverse</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff의 비교 방향을 반대로 할지 설정해요.  
    기본적으로 "old → new" 비교가 수행되지만,  
    이 옵션을 활성화하면 "new → old" 순서로 비교돼요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">showBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        diff 결과에 바이너리 파일 정보를 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff 결과를 생성할 때, 변경되지 않은 파일의 이름을 포함할지 설정해요.  
    일반적으로 파일 목록을 출력하는 형식(name-only, name-status, raw)에서는  
    변경되지 않은 파일이 생략돼요.  
    하지만 패치 형식에서는 이 옵션을 활성화해도 포함되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    패치 형식의 diff를 생성할 때, 추적되지 않은(untracked) 파일의 내용을 포함할지 설정해요.  
    이 옵션을 활성화하면 <code>includeUntracked</code>도 자동으로 활성화되지만,  
    <code>recurseUntrackedDirs</code>는 활성화되지 않아요.  
    모든 추적되지 않은 파일의 내용을 포함하려면 <code>recurseUntrackedDirs</code>도 추가해야 해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff에서 <code>binary</code> 플래그를 업데이트하지 않도록 설정해요.  
    이 옵션을 사용하면 diff를 반복적으로 순회할 때  
    파일을 완전히 로드하지 않고도 hunk와 데이터 콜백을 건너뛸 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    작업 디렉터리의 파일이 인덱스와 다르게 변경되었지만,  
    OID(Object ID)가 동일한 경우 인덱스의 stat 정보를 업데이트할지 설정해요.  
    이 옵션을 활성화하지 않으면 diff는 인덱스를 수정하지 않아요.
  </p>
</li>
  </ul>
</li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">인덱스와 작업 디렉터리 간의 diff 결과를 반환해요.</p>
  </li>
</ul>

## diffTreeToTree {#diffTreeToTree}

두 개의 트리(tree)간의 차이를 비교(diff)해요.

이 메서드는 `git diff <old-tree> <new-tree>` 명령과 동일하게 동작해요.

```ts
diffTreeToTree(
  oldTree?: Tree | null | undefined,
  newTree?: Tree | null | undefined,
  options?: DiffOptions | null | undefined,
): Diff;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">null | Tree</span>
    <br>
    <p class="param-description">변경 전 파일("oldFile") 측에 사용할 트리예요. 전달하지 않으면 빈 트리(empty tree)가 사용돼요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newTree</span><span class="param-type">null | Tree</span>
    <br>
    <p class="param-description">변경 후 파일("newFile") 측에 사용할 트리예요. 전달하지 않으면 빈 트리가 사용돼요.</p>
  </li>
  <li class="param-li param-li-root">
  <span class="param-name">options</span><span class="param-type">null | DiffOptions</span>
  <br>
  <p class="param-description">diff 실행 방식을 설정하는 옵션이에요.</p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">contextLines</span><span class="param-type">number</span>
      <br>
      <p class="param-description">
        변경된 부분 주변에서 표시할 동일한 코드 줄 개수를 설정해요. 기본값은 3이에요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        패스스펙(pathspec)을 사용할 때, 기본적으로 와일드카드(`fnmatch`)가 적용돼요.  
        이 옵션을 활성화하면 정확한 문자열 비교로 동작해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        기본적으로 Git은 추적되지 않은 디렉터리를 찾으면 내부 파일을 검사해요.  
        이 옵션을 활성화하면 이러한 검사를 생략하고, 디렉터리를 바로 "추적되지 않음" 상태로 설정해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 바이너리 파일로 간주하고 텍스트 diff를 비활성화해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceText</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 텍스트 파일로 간주하고 바이너리 속성 감지를 비활성화해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">idAbbrev</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    OID(Object ID) 축약 길이를 설정해요.  
    기본값은 <code>core.abbrev</code> 설정값이며, 설정되지 않았을 경우 7이에요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">빈 줄을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">대소문자를 구분하지 않고 diff를 수행할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 권한(mode) 변경을 무시할지 설정해요.  
    활성화하면 실행 권한 변경과 같은 파일 모드 변경 사항이 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    모든 서브모듈을 변경되지 않은 상태로 간주할지 설정해요.  
    활성화하면 diff에서 서브모듈 변경 사항을 무시해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">모든 공백을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        공백 개수 변경을 무시할지 설정해요.  
        (예: 공백 1개 → 2개 변경은 무시되지만, 문자 변경은 감지됨)
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">줄 끝의 공백을 무시할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    Git에서 무시(ignore)된 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 타입이 변경된(typechange) 항목을 diff에 포함할지 설정해요.  
    활성화하면, 예를 들어 파일에서 디렉터리로 변경된 경우 이를 감지할 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    <code>includeTypechange</code>가 활성화된 경우,  
    기본적으로 삭제된 블롭(blob)으로 표시되던 항목을  
    올바르게 타입 변경(typechange) 기록으로 처리해요.  
    이때, <code>newFile</code>의 모드는 트리(tree)로 설정되지만,  
    트리의 SHA 값은 제공되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    변경되지 않은 파일도 diff에 포함할지 설정해요.  
    기본적으로 변경되지 않은 파일은 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에서 추적되지 않은(untracked) 파일로 간주할지 설정해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        추적되지 않은(untracked) 파일을 diff에 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    들여쓰기와 공백을 고려하는 휴리스틱(heuristic) 알고리즘을 사용해요.  
    이를 활성화하면 애매한 diff 구간(hunk)에서도 더 나은 비교 결과를 얻을 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">interhunkLines</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    두 개의 diff 구간(hunk) 사이에 변경되지 않은 줄이  
    이 값보다 많으면 hunk를 하나로 병합해요. 기본값은 0이에요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">maxSize</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    이 크기(바이트 단위)보다 큰 블롭(blob)은 자동으로 바이너리로 처리돼요.  
    음수 값을 설정하면 이 기능을 비활성화할 수 있어요. 기본값은 512MB예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">minimal</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    최소한의 diff를 찾기 위해 추가 연산을 수행할지 설정해요.  
    활성화하면 더 정확한 diff 결과를 얻을 수 있지만, 속도가 느려질 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">newPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    새로운 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"b"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">oldPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    이전 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"a"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
  <br>
  <p class="param-description">
    diff를 적용할 파일 경로나 <code>fnmatch</code> 패턴을 설정해요.  
    지정한 패턴과 일치하는 파일만 diff에 포함돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">patience</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    "patience diff" 알고리즘을 사용할지 설정해요.  
    이 알고리즘은 변경된 줄을 보다 정확하게 매칭하지만, 성능이 느릴 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    무시(ignore)된 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 확인해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    추적되지 않은(untracked) 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 포함해 diff를 수행해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">reverse</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff의 비교 방향을 반대로 할지 설정해요.  
    기본적으로 "old → new" 비교가 수행되지만,  
    이 옵션을 활성화하면 "new → old" 순서로 비교돼요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">showBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        diff 결과에 바이너리 파일 정보를 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff 결과를 생성할 때, 변경되지 않은 파일의 이름을 포함할지 설정해요.  
    일반적으로 파일 목록을 출력하는 형식(name-only, name-status, raw)에서는  
    변경되지 않은 파일이 생략돼요.  
    하지만 패치 형식에서는 이 옵션을 활성화해도 포함되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    패치 형식의 diff를 생성할 때, 추적되지 않은(untracked) 파일의 내용을 포함할지 설정해요.  
    이 옵션을 활성화하면 <code>includeUntracked</code>도 자동으로 활성화되지만,  
    <code>recurseUntrackedDirs</code>는 활성화되지 않아요.  
    모든 추적되지 않은 파일의 내용을 포함하려면 <code>recurseUntrackedDirs</code>도 추가해야 해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff에서 <code>binary</code> 플래그를 업데이트하지 않도록 설정해요.  
    이 옵션을 사용하면 diff를 반복적으로 순회할 때  
    파일을 완전히 로드하지 않고도 hunk와 데이터 콜백을 건너뛸 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    작업 디렉터리의 파일이 인덱스와 다르게 변경되었지만,  
    OID(Object ID)가 동일한 경우 인덱스의 stat 정보를 업데이트할지 설정해요.  
    이 옵션을 활성화하지 않으면 diff는 인덱스를 수정하지 않아요.
  </p>
</li>
  </ul>
</li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">두 트리 간의 diff 결과를 반환해요. 두 트리를 모두 넘기지 않으면 빈 결과를 반환해요.</p>
  </li>
</ul>

## diffTreeToWorkdir {#diffTreeToWorkdir}

트리(tree)와 작업 디렉터리(working directory) 간의 차이를 비교(diff)해요.

이 메서드는 제공된 트리를 "이전(oldFile)" 파일로,  
작업 디렉터리를 "새로운(newFile)" 파일로 사용해 diff를 수행해요.

이 메서드는 `git diff <treeish>` 또는 `git diff-index <treeish>`와 동일하지 않아요.  
Git 명령어는 인덱스(index) 정보를 사용하지만,  
이 함수는 인덱스 상태와 관계없이 트리와 작업 디렉터리 간의 차이만 반환해요.  
Git 명령어와 동일한 동작을 하려면 `diffTreeToWorkdirWithIndex`를 사용하세요.

예를 들어, 파일을 삭제한 후 다시 작업 디렉터리에 복원하고 수정한 경우를 가정해 봐요.
- `diffTreeToWorkdir`은 해당 파일을 "수정됨(modified)" 상태로 표시해요.
- 하지만 `git diff`는 "삭제됨(deleted)" 상태로 표시해요.  
  (Git은 삭제된 상태를 인덱스에 반영했기 때문)

```ts
diffTreeToWorkdir(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">null | Tree</span>
    <br>
    <p class="param-description">변경 전 파일("oldFile") 측에 사용할 트리예요. 전달하지 않으면 빈 트리가 사용돼요.</p>
  </li>
  <li class="param-li param-li-root">
  <span class="param-name">options</span><span class="param-type">null | DiffOptions</span>
  <br>
  <p class="param-description">diff 실행 방식을 설정하는 옵션이에요.</p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">contextLines</span><span class="param-type">number</span>
      <br>
      <p class="param-description">
        변경된 부분 주변에서 표시할 동일한 코드 줄 개수를 설정해요. 기본값은 3이에요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        패스스펙(pathspec)을 사용할 때, 기본적으로 와일드카드(`fnmatch`)가 적용돼요.  
        이 옵션을 활성화하면 정확한 문자열 비교로 동작해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        기본적으로 Git은 추적되지 않은 디렉터리를 찾으면 내부 파일을 검사해요.  
        이 옵션을 활성화하면 이러한 검사를 생략하고, 디렉터리를 바로 "추적되지 않음" 상태로 설정해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 바이너리 파일로 간주하고 텍스트 diff를 비활성화해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceText</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 텍스트 파일로 간주하고 바이너리 속성 감지를 비활성화해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">idAbbrev</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    OID(Object ID) 축약 길이를 설정해요.  
    기본값은 <code>core.abbrev</code> 설정값이며, 설정되지 않았을 경우 7이에요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">빈 줄을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">대소문자를 구분하지 않고 diff를 수행할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 권한(mode) 변경을 무시할지 설정해요.  
    활성화하면 실행 권한 변경과 같은 파일 모드 변경 사항이 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    모든 서브모듈을 변경되지 않은 상태로 간주할지 설정해요.  
    활성화하면 diff에서 서브모듈 변경 사항을 무시해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">모든 공백을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        공백 개수 변경을 무시할지 설정해요.  
        (예: 공백 1개 → 2개 변경은 무시되지만, 문자 변경은 감지됨)
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">줄 끝의 공백을 무시할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    Git에서 무시(ignore)된 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 타입이 변경된(typechange) 항목을 diff에 포함할지 설정해요.  
    활성화하면, 예를 들어 파일에서 디렉터리로 변경된 경우 이를 감지할 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    <code>includeTypechange</code>가 활성화된 경우,  
    기본적으로 삭제된 블롭(blob)으로 표시되던 항목을  
    올바르게 타입 변경(typechange) 기록으로 처리해요.  
    이때, <code>newFile</code>의 모드는 트리(tree)로 설정되지만,  
    트리의 SHA 값은 제공되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    변경되지 않은 파일도 diff에 포함할지 설정해요.  
    기본적으로 변경되지 않은 파일은 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에서 추적되지 않은(untracked) 파일로 간주할지 설정해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        추적되지 않은(untracked) 파일을 diff에 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    들여쓰기와 공백을 고려하는 휴리스틱(heuristic) 알고리즘을 사용해요.  
    이를 활성화하면 애매한 diff 구간(hunk)에서도 더 나은 비교 결과를 얻을 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">interhunkLines</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    두 개의 diff 구간(hunk) 사이에 변경되지 않은 줄이  
    이 값보다 많으면 hunk를 하나로 병합해요. 기본값은 0이에요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">maxSize</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    이 크기(바이트 단위)보다 큰 블롭(blob)은 자동으로 바이너리로 처리돼요.  
    음수 값을 설정하면 이 기능을 비활성화할 수 있어요. 기본값은 512MB예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">minimal</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    최소한의 diff를 찾기 위해 추가 연산을 수행할지 설정해요.  
    활성화하면 더 정확한 diff 결과를 얻을 수 있지만, 속도가 느려질 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">newPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    새로운 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"b"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">oldPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    이전 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"a"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
  <br>
  <p class="param-description">
    diff를 적용할 파일 경로나 <code>fnmatch</code> 패턴을 설정해요.  
    지정한 패턴과 일치하는 파일만 diff에 포함돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">patience</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    "patience diff" 알고리즘을 사용할지 설정해요.  
    이 알고리즘은 변경된 줄을 보다 정확하게 매칭하지만, 성능이 느릴 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    무시(ignore)된 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 확인해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    추적되지 않은(untracked) 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 포함해 diff를 수행해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">reverse</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff의 비교 방향을 반대로 할지 설정해요.  
    기본적으로 "old → new" 비교가 수행되지만,  
    이 옵션을 활성화하면 "new → old" 순서로 비교돼요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">showBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        diff 결과에 바이너리 파일 정보를 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff 결과를 생성할 때, 변경되지 않은 파일의 이름을 포함할지 설정해요.  
    일반적으로 파일 목록을 출력하는 형식(name-only, name-status, raw)에서는  
    변경되지 않은 파일이 생략돼요.  
    하지만 패치 형식에서는 이 옵션을 활성화해도 포함되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    패치 형식의 diff를 생성할 때, 추적되지 않은(untracked) 파일의 내용을 포함할지 설정해요.  
    이 옵션을 활성화하면 <code>includeUntracked</code>도 자동으로 활성화되지만,  
    <code>recurseUntrackedDirs</code>는 활성화되지 않아요.  
    모든 추적되지 않은 파일의 내용을 포함하려면 <code>recurseUntrackedDirs</code>도 추가해야 해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff에서 <code>binary</code> 플래그를 업데이트하지 않도록 설정해요.  
    이 옵션을 사용하면 diff를 반복적으로 순회할 때  
    파일을 완전히 로드하지 않고도 hunk와 데이터 콜백을 건너뛸 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    작업 디렉터리의 파일이 인덱스와 다르게 변경되었지만,  
    OID(Object ID)가 동일한 경우 인덱스의 stat 정보를 업데이트할지 설정해요.  
    이 옵션을 활성화하지 않으면 diff는 인덱스를 수정하지 않아요.
  </p>
</li>
  </ul>
</li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">트리와 작업 디렉터리 간의 diff 결과를 반환해요.</p>
  </li>
</ul>

## diffTreeToWorkdirWithIndex {#diffTreeToWorkdirWithIndex}

트리(tree)와 작업 디렉터리(working directory) 간의 차이를 비교(diff)하면서 인덱스(index) 데이터를 반영해요.

이 메서드는 `git diff <tree>` 명령어를 모방해 동작해요. 즉,
1. 트리와 인덱스 간의 diff
2. 인덱스와 작업 디렉터리 간의 diff를 수행한 후, 두 결과를 합쳐 하나의 diff로 반환해요.

이를 통해 스테이징된(staged) 삭제나 추적된(tracked) 파일 변경 사항도 포함돼요.

```ts
diffTreeToWorkdirWithIndex(oldTree?: Tree | null | undefined, options?: DiffOptions | null | undefined): Diff;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldTree</span><span class="param-type">null | Tree</span>
    <br>
    <p class="param-description">변경 전 파일("oldFile") 측에 사용할 트리예요. 전달하지 않으면 빈 트리가 사용돼요.</p>
  </li>
  <li class="param-li param-li-root">
  <span class="param-name">options</span><span class="param-type">null | DiffOptions</span>
  <br>
  <p class="param-description">diff 실행 방식을 설정하는 옵션이에요.</p>
  <ul class="param-ul">
    <li class="param-li">
      <span class="param-name">contextLines</span><span class="param-type">number</span>
      <br>
      <p class="param-description">
        변경된 부분 주변에서 표시할 동일한 코드 줄 개수를 설정해요. 기본값은 3이에요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        패스스펙(pathspec)을 사용할 때, 기본적으로 와일드카드(`fnmatch`)가 적용돼요.  
        이 옵션을 활성화하면 정확한 문자열 비교로 동작해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">enableFastUntrackedDirs</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        기본적으로 Git은 추적되지 않은 디렉터리를 찾으면 내부 파일을 검사해요.  
        이 옵션을 활성화하면 이러한 검사를 생략하고, 디렉터리를 바로 "추적되지 않음" 상태로 설정해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 바이너리 파일로 간주하고 텍스트 diff를 비활성화해요.
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">forceText</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        모든 파일을 텍스트 파일로 간주하고 바이너리 속성 감지를 비활성화해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">idAbbrev</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    OID(Object ID) 축약 길이를 설정해요.  
    기본값은 <code>core.abbrev</code> 설정값이며, 설정되지 않았을 경우 7이에요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreBlankLines</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">빈 줄을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreCase</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">대소문자를 구분하지 않고 diff를 수행할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">ignoreFilemode</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 권한(mode) 변경을 무시할지 설정해요.  
    활성화하면 실행 권한 변경과 같은 파일 모드 변경 사항이 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">ignoreSubmodules</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    모든 서브모듈을 변경되지 않은 상태로 간주할지 설정해요.  
    활성화하면 diff에서 서브모듈 변경 사항을 무시해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">모든 공백을 무시하고 diff를 수행할지 설정해요.</p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        공백 개수 변경을 무시할지 설정해요.  
        (예: 공백 1개 → 2개 변경은 무시되지만, 문자 변경은 감지됨)
      </p>
    </li>
    <li class="param-li">
      <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">줄 끝의 공백을 무시할지 설정해요.</p>
    </li>
<li class="param-li">
  <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    Git에서 무시(ignore)된 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechange</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    파일 타입이 변경된(typechange) 항목을 diff에 포함할지 설정해요.  
    활성화하면, 예를 들어 파일에서 디렉터리로 변경된 경우 이를 감지할 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeTypechangeTrees</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    <code>includeTypechange</code>가 활성화된 경우,  
    기본적으로 삭제된 블롭(blob)으로 표시되던 항목을  
    올바르게 타입 변경(typechange) 기록으로 처리해요.  
    이때, <code>newFile</code>의 모드는 트리(tree)로 설정되지만,  
    트리의 SHA 값은 제공되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    변경되지 않은 파일도 diff에 포함할지 설정해요.  
    기본적으로 변경되지 않은 파일은 diff에서 제외돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에 포함할지 설정해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    읽을 수 없는(unreadable) 파일을 diff에서 추적되지 않은(untracked) 파일로 간주할지 설정해요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        추적되지 않은(untracked) 파일을 diff에 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">indentHeuristic</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    들여쓰기와 공백을 고려하는 휴리스틱(heuristic) 알고리즘을 사용해요.  
    이를 활성화하면 애매한 diff 구간(hunk)에서도 더 나은 비교 결과를 얻을 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">interhunkLines</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    두 개의 diff 구간(hunk) 사이에 변경되지 않은 줄이  
    이 값보다 많으면 hunk를 하나로 병합해요. 기본값은 0이에요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">maxSize</span><span class="param-type">number</span>
  <br>
  <p class="param-description">
    이 크기(바이트 단위)보다 큰 블롭(blob)은 자동으로 바이너리로 처리돼요.  
    음수 값을 설정하면 이 기능을 비활성화할 수 있어요. 기본값은 512MB예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">minimal</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    최소한의 diff를 찾기 위해 추가 연산을 수행할지 설정해요.  
    활성화하면 더 정확한 diff 결과를 얻을 수 있지만, 속도가 느려질 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">newPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    새로운 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"b"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">oldPrefix</span><span class="param-type">string</span>
  <br>
  <p class="param-description">
    이전 파일 이름 앞에 붙일 가상 디렉터리 이름을 설정해요.  
    기본값은 <code>"a"</code>예요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
  <br>
  <p class="param-description">
    diff를 적용할 파일 경로나 <code>fnmatch</code> 패턴을 설정해요.  
    지정한 패턴과 일치하는 파일만 diff에 포함돼요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">patience</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    "patience diff" 알고리즘을 사용할지 설정해요.  
    이 알고리즘은 변경된 줄을 보다 정확하게 매칭하지만, 성능이 느릴 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    무시(ignore)된 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 확인해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    추적되지 않은(untracked) 디렉터리를 재귀적으로 탐색할지 설정해요.  
    활성화하면 내부의 파일까지 포함해 diff를 수행해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">reverse</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff의 비교 방향을 반대로 할지 설정해요.  
    기본적으로 "old → new" 비교가 수행되지만,  
    이 옵션을 활성화하면 "new → old" 순서로 비교돼요.
  </p>
</li>
    <li class="param-li">
      <span class="param-name">showBinary</span><span class="param-type">boolean</span>
      <br>
      <p class="param-description">
        diff 결과에 바이너리 파일 정보를 포함할지 설정해요.
      </p>
    </li>
<li class="param-li">
  <span class="param-name">showUnmodified</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff 결과를 생성할 때, 변경되지 않은 파일의 이름을 포함할지 설정해요.  
    일반적으로 파일 목록을 출력하는 형식(name-only, name-status, raw)에서는  
    변경되지 않은 파일이 생략돼요.  
    하지만 패치 형식에서는 이 옵션을 활성화해도 포함되지 않아요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">showUntrackedContent</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    패치 형식의 diff를 생성할 때, 추적되지 않은(untracked) 파일의 내용을 포함할지 설정해요.  
    이 옵션을 활성화하면 <code>includeUntracked</code>도 자동으로 활성화되지만,  
    <code>recurseUntrackedDirs</code>는 활성화되지 않아요.  
    모든 추적되지 않은 파일의 내용을 포함하려면 <code>recurseUntrackedDirs</code>도 추가해야 해요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">skipBinaryCheck</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    diff에서 <code>binary</code> 플래그를 업데이트하지 않도록 설정해요.  
    이 옵션을 사용하면 diff를 반복적으로 순회할 때  
    파일을 완전히 로드하지 않고도 hunk와 데이터 콜백을 건너뛸 수 있어요.
  </p>
</li>
<li class="param-li">
  <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
  <br>
  <p class="param-description">
    작업 디렉터리의 파일이 인덱스와 다르게 변경되었지만,  
    OID(Object ID)가 동일한 경우 인덱스의 stat 정보를 업데이트할지 설정해요.  
    이 옵션을 활성화하지 않으면 diff는 인덱스를 수정하지 않아요.
  </p>
</li>
  </ul>
</li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Diff</span>
    <br>
    <p class="param-description">인덱스 데이터를 반영해 트리와 작업 디렉터리 간의 diff를 생성해요. 이를 통해 스테이징된 삭제, 추적된 파일 등의 변경 사항을 포함할 수 있어요.</p>
  </li>
</ul>

## extractSignature {#extractSignature}

ID로 식별되는 커밋의 서명을 추출해요.

GPG 서명이나 SSH 서명이 들어 있는 `gpgsig` 헤더를 읽어요.

```ts
extractSignature(oid: string): ExtractedSignature | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋의 ID (SHA1)</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ExtractedSignature</span>
    <br>
    <p class="param-description">서명과 서명된 데이터. 커밋에 이 헤더가 없으면 <code>null</code>이에요.<br>이 ID의 커밋이 없을 때도 <code>null</code>이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">signature</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">커밋의 <code>gpgsig</code> 헤더에 있는 서명</p>
      </li>
      <li class="param-li">
        <span class="param-name">signedData</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">커밋의 서명된 데이터</p>
      </li>
    </ul>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const commit = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82');

// 커밋에서 서명 추출
const signatureInfo = repo.extractSignature(commit.id());

if (signatureInfo) {
  console.log('커밋이 서명되었습니다!');
  console.log('서명:', signatureInfo.signature);
  console.log('서명된 데이터:', signatureInfo.signedData);
} else {
  console.log('gpgsig 헤더에 서명이 없습니다');
}
```

## findBranch {#findBranch}

리포지토리에서 주어진 이름으로 브랜치를 찾아요.

```ts
findBranch(name: string, branchType: BranchType): Branch | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">찾을 브랜치 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchType</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">BranchType</span>
    <br>
    <p class="param-description">조회할 브랜치 유형을 설정해요.</p>
    <p class="param-description">- <code>Local</code> : 리모트에 없는 로컬 브랜치에요.<br>- <code>Remote</code> : 리모트를 위한 브랜치에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Branch</span>
    <br>
    <p class="param-description">찾은 브랜치예요. 브랜치가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getBranch</code>와 같은 에러를 던져요. 예: 올바르지 않은 이름</p>
  </li>
</ul>

## findCommit {#findCommit}

리포지토리에서 특정 커밋을 조회해요.

```ts
findCommit(oid: string): Commit | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 커밋의 ID(SHA-1)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Commit</span>
    <br>
    <p class="param-description">주어진 OID에 해당하는 커밋을 반환해요. 커밋이 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getCommit</code>과 같은 에러를 던져요. 예: 올바르지 않은 ID, 손상된 개체</p>
  </li>
</ul>

## findNote {#findNote}

개체에 대한 노트를 읽어요.

`notesRef` 인수는 사용할 기준 참조 이름이고, 기본값은 "refs/notes/commits"예요.

지정된 id는 노트를 읽을 Git 개체의 Oid예요.

```ts
findNote(id: string, options?: FindNoteOptions | null | undefined): Note | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">노트를 읽을 Git 개체의 OID 값</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | FindNoteOptions</span>
    <br>
    <p class="param-description">노트를 찾을 때 사용할 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Note</span>
    <br>
    <p class="param-description">노트 인스턴스. 존재하지 않으면 <code>null</code>을 반환하는 값</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getNote</code>와 같은 에러를 던져요. 예: 올바르지 않은 ID나 <code>notesRef</code>, 노트를 이루는 개체가 없는 경우</p>
  </li>
</ul>

## findObject {#findObject}

리포지토리에서 특정 Git 개체를 조회해요.

```ts
findObject(oid: string): GitObject | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Git object ID(SHA1) to lookup.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | GitObject</span>
    <br>
    <p class="param-description">조회한 Git 개체예요. 개체가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getObject</code>와 같은 에러를 던져요. 예: 올바르지 않은 ID, 손상된 개체</p>
  </li>
</ul>

## findReference {#findReference}

리포지토리에서 특정 레퍼런스를 조회해요.

```ts
findReference(name: string): Reference | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 레퍼런스의 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Reference</span>
    <br>
    <p class="param-description">주어진 이름에 해당하는 레퍼런스를 반환해요. 레퍼런스가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getReference</code>와 같은 에러를 던져요. 예: 올바르지 않은 이름</p>
  </li>
</ul>

### 예제

리포지토리에서 `HEAD` 레퍼런스를 가져와요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const reference = repo.findReference('HEAD');
```

## findRemote {#findRemote}

리포지토리에서 특정 리모트를 찾아요.

```ts
findRemote(name: string): Remote | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 리모트의 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Remote</span>
    <br>
    <p class="param-description">주어진 이름에 해당하는 리모트를 반환해요. 리모트가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getRemote</code>와 같은 에러를 던져요. 예: 올바르지 않은 이름이나 refspec</p>
  </li>
</ul>

## findStatusFile {#findStatusFile}

단일 파일의 파일 상태를 가져와요.

이 메서드는 지정한 파일명의 상태를 가져오려고 시도해요. 해당 이름과 일치하는 파일이 없으면 (HEAD, 인덱스 또는 작업 디렉토리에서) `null`을 반환해요.

이름이 여러 파일과 일치하는 경우 (예: 경로가 디렉토리를 가리키거나, 대소문자를 구분하지 않는 파일 시스템에서 실행 중이고 HEAD에 경로와 일치하는 두 개의 항목이 있는 경우), 올바른 결과를 제공할 수 없기 때문에 `Ambiguous` 에러를 던져요.

이 메서드는 어떤 종류의 이름 변경 감지도 수행하지 않아요. 이름 변경은 대상 집합이 필요하고 경로 필터링 때문에 이름 변경을 올바르게 확인할 충분한 정보가 없어요. 이름 변경 감지와 함께 파일 상태를 확인하려면 전체 `statuses`를 수행하고 관심 있는 경로를 스캔하는 수밖에 없어요.

작업 디렉터리에 없는 skip-worktree 비트가 설정된 파일(스파스 체크아웃 밖의 파일 등)은 git처럼 삭제됐다고 보고하지 않아요.

```ts
findStatusFile(path: string): Status | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">단일 파일 경로</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Status</span>
    <br>
    <p class="param-description">이 단일 파일의 <code>Status</code>. 상태 파일이 존재하지 않으면 <code>null</code>을 반환해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">conflicted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스에 해결하지 않은 병합 충돌이 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">current</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">바뀌지 않은 파일이에요. 이때 나머지 필드는 모두 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignored</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 파일이고 무시 규칙에 걸려요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexDeleted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">삭제가 스테이징됐어요. <code>HEAD</code>에는 있고 인덱스에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexModified</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>HEAD</code>와 내용이나 실행 권한이 다르게 스테이징됐어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexNew</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">새 파일로 스테이징됐어요. 인덱스에는 있고 <code>HEAD</code>에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexRenamed</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">새 경로로 스테이징됐어요. <code>renamesHeadToIndex</code>를 켰을 때만 설정돼요. 켜지 않으면 <code>indexDeleted</code> 항목과 <code>indexNew</code> 항목으로 나뉘어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexTypechange</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>HEAD</code>와 다른 종류로 스테이징됐어요. 예를 들어 파일이 심볼릭 링크로 바뀐 경우예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtDeleted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스에는 있는데 작업 디렉토리에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtModified</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">스테이징하거나 커밋한 뒤에 작업 디렉토리에서 바뀌었어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtNew</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 파일이에요. 작업 디렉토리에는 있고 인덱스에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtRenamed</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">스테이징하지 않고 작업 디렉토리에서 옮겼어요. <code>renamesIndexToWorkdir</code>를 켰을 때만 설정돼요. 켜지 않으면 <code>wtDeleted</code> 항목과 <code>wtNew</code> 항목으로 나뉘어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtTypechange</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리의 파일 종류가 인덱스와 달라요. 예를 들어 파일이 심볼릭 링크로 바뀐 경우예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtUnreadable</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 정보(<code>stat</code>)를 읽을 수 없어요. <code>includeUnreadable</code>을 켰을 때만 설정돼요. 파일 자체에 읽기 권한이 없는 것만으로는 설정되지 않아요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getStatusFile</code>과 같은 에러를 던져요. 예: 파일이 들어 있는 디렉토리를 가리키는 경로</p>
  </li>
</ul>

## findSubmodule {#findSubmodule}

이름 또는 경로로 서브모듈 정보를 조회해요.

서브모듈 이름 또는 경로(보통 동일함)가 주어지면, 서브모듈을 설명하는 구조체를 반환해요.

```ts
findSubmodule(name: string): Submodule | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 이름 또는 경로. 후행 슬래시 허용.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule | null</span>
    <br>
    <p class="param-description">서브모듈. 서브모듈을 찾을 수 없으면 <code>null</code>을 반환해요. 해당 경로에 서브모듈이 아닌 리포지토리가 있을 때도 마찬가지예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getSubmodule</code>과 같은 에러를 던져요. 예: 파싱할 수 없는 <code>.gitmodules</code></p>
  </li>
</ul>

## findTag {#findTag}

리포지토리에서 특정 해시(prefix hash)로 태그를 조회해요.

```ts
findTag(oid: string): Tag | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 태그의 해시(prefix hash)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Tag</span>
    <br>
    <p class="param-description">주어진 해시에 해당하는 태그를 반환해요. 태그가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getTag</code>와 같은 에러를 던져요. 예: 올바르지 않은 ID, 손상된 개체</p>
  </li>
</ul>

## findTree {#findTree}

리포지토리에서 특정 트리 개체를 조회해요.

```ts
findTree(oid: string): Tree | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 트리 개체의 ID(SHA-1)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Tree</span>
    <br>
    <p class="param-description">주어진 OID에 해당하는 트리 개체를 반환해요. 개체가 존재하지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getTree</code>와 같은 에러를 던져요. 예: 올바르지 않은 ID, 손상된 개체</p>
  </li>
</ul>

## findWorktree {#findWorktree}

이름으로 worktree를 찾아요.

```ts
findWorktree(name: string): Worktree | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">찾을 worktree의 이름.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Worktree</span>
    <br>
    <p class="param-description">Worktree 인스턴스. 이 이름의 worktree가 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">worktree가 있지만 열 수 없으면 오류를 던져요.</p>
  </li>
</ul>

## getAnnotatedCommit {#getAnnotatedCommit}

주어진 커밋으로부터 Annotated Commit을 생성해요.

```ts
getAnnotatedCommit(commit: Commit): AnnotatedCommit;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">Annotated Commit을 생성할 커밋</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">커밋으로부터 생성된 Annotated Commit</p>
  </li>
</ul>

## getAnnotatedCommitFromFetchHead {#getAnnotatedCommitFromFetchHead}

`FETCH_HEAD`에서 Annotated Commit을 생성해요.

```ts
getAnnotatedCommitFromFetchHead(
  branchName: string,
  remoteUrl: string,
  id: string,
): AnnotatedCommit;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">원격 브랜치의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">remoteUrl</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">원격의 URL</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">원격 브랜치의 커밋 개체 ID</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description"><code>FETCH_HEAD</code>에서 생성된 Annotated Commit</p>
  </li>
</ul>

## getAnnotatedCommitFromReference {#getAnnotatedCommitFromReference}

주어진 참조에서 주석이 달린 커밋을 생성해요.

```ts
getAnnotatedCommitFromReference(reference: Reference): AnnotatedCommit;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Reference</span>
    <br>
    <p class="param-description">주석이 달린 커밋을 생성할 참조</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">참조에서 생성된 주석이 달린 커밋</p>
  </li>
</ul>

## getAttr {#getAttr}

경로에 대한 git 속성 값을 가져와요.

```ts
getAttr(
  path: string,
  name: string,
  options?: AttrOptions | null | undefined
): boolean | string | Uint8Array | null;
```


### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">속성을 확인할 경로예요. 상대 경로는 리포지토리 루트를 기준으로 해석돼요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 속성 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | AttrOptions</span>
    <br>
    <p class="param-description">속성 조회를 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkFileThenIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리를 확인한 다음 인덱스를 확인해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkIndexOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스만 확인해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkIndexThenFile</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스를 확인한 다음 작업 디렉터리를 확인해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkNoSystem</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">시스템 gitattributes 파일을 사용하지 않아요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string | boolean | Uint8Array&lt;ArrayBufferLike&gt;</span>
    <br>
    <p class="param-description">속성 값의 출력</p>
  </li>
</ul>

## getBranch {#getBranch}

리포지토리에서 주어진 이름으로 브랜치를 조회해요.

```ts
getBranch(name: string, branchType: BranchType): Branch;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">찾을 브랜치 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchType</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">BranchType</span>
    <br>
    <p class="param-description">조회할 브랜치 유형을 설정해요.</p>
    <p class="param-description">- <code>Local</code> : 원격에 없는 로컬 브랜치예요.<br>- <code>Remote</code> : 원격의 브랜치예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Branch</span>
    <br>
    <p class="param-description">찾은 브랜치예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">브랜치가 존재하지 않으면 오류를 발생해요.</p>
  </li>
</ul>

## getCommit {#getCommit}

리포지토리에서 특정 커밋을 조회해요.

```ts
getCommit(oid: string): Commit;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 커밋의 ID(SHA-1)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Commit</span>
    <br>
    <p class="param-description">주어진 OID에 해당하는 커밋을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">커밋이 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## getMergeBase {#getMergeBase}

두 커밋 사이의 병합 베이스를 찾아요

```ts
mergeBase(one: string, two: string): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">one</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋 OID 중 하나</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">two</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">다른 커밋 OID</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">&#39;one&#39;과 &#39;two&#39; 사이의 병합 베이스 OID</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">커밋들에 공통 조상이 없으면 <code>NotFound</code> 에러를 던져요.</p>
  </li>
</ul>

## getMergeBaseMany {#getMergeBaseMany}

커밋 목록이 주어졌을 때 병합 베이스를 찾아요

이것은 [`git merge-base`](https://git-scm.com/docs/git-merge-base#_discussion)와 비슷하게 동작해요.
세 개의 커밋 `a`, `b`, `c`가 주어졌을 때, `getMergeBaseMany([a, b, c])`는
`b`와 `c` 사이의 병합인 가상의 커밋 `m`을 계산해요.

예를 들어, 다음과 같은 토폴로지에서:
```text
       o---o---o---o---C
      /
     /   o---o---o---B
    /   /
---2---1---o---o---o---A
```

`getMergeBaseMany([a, b, c])`의 결과는 1이에요. 이는 `b`와 `c` 사이의
병합 커밋 `m`이 있는 동등한 토폴로지가 다음과 같기 때문이에요:
```text
       o---o---o---o---o
      /                 \
     /   o---o---o---o---M
    /   /
---2---1---o---o---o---A
```

그리고 `getMergeBaseMany([a, m])`의 결과는 1이에요.

---

주어진 모든 커밋 사이의 공통 병합 베이스를 받으려면,
`getMergeBaseOctopus`를 사용하세요.

```ts
getMergeBaseMany(oids: string[]): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">커밋의 OID들</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">첫 번째 커밋과, 나머지 커밋을 모두 병합한 가상의 커밋 사이의 병합 베이스 OID</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">첫 번째 커밋과 나머지 커밋들 사이에 공통 조상이 없으면 <code>NotFound</code> 에러를 던져요.</p>
  </li>
</ul>

## getMergeBaseOctopus {#getMergeBaseOctopus}

옥토퍼스 병합을 준비하기 위해 병합 베이스를 찾아요.

```ts
getMergeBaseOctopus(oids: string[]): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">커밋들의 OID</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">모든 커밋을 고려한 병합 베이스의 OID</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">모든 커밋에 공통된 조상이 없으면 <code>NotFound</code> 에러를 던져요.</p>
  </li>
</ul>

## getMergeBases {#getMergeBases}

두 커밋 사이의 모든 머지 베이스를 찾아요

```ts
getMergeBases(one: string, two: string): string[];
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">one</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋 OID 중 하나</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">two</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">다른 커밋 OID</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">병합 베이스의 OID 목록이에요. 커밋들에 공통 조상이 없으면 빈 배열이에요.</p>
  </li>
</ul>

## getMergeBasesMany {#getMergeBasesMany}

커밋 목록이 주어졌을 때 모든 병합 베이스를 찾아요

커밋이 세 개 이상이면 `getMergeBaseMany`처럼 첫 번째 커밋을 나머지 커밋을 모두 병합한 가상의 커밋과 비교해요. 그래서 병합 베이스가 항상 모든 커밋의 조상인 것은 아니에요.

```ts
getMergeBasesMany(oids: string[]): string[];
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oids</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">커밋의 OID들</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">병합 베이스의 OID 목록이에요. 첫 번째 커밋과 나머지 커밋들 사이에 공통 조상이 없으면 빈 배열이에요.</p>
  </li>
</ul>

## getNote {#getNote}

개체에 대한 노트를 읽어요.

`notesRef` 인수는 사용할 참조의 정식 이름이에요.
기본값은 "refs/notes/commits"예요.

지정된 id는 노트를 읽을 Git 개체의 Oid예요.

```ts
getNote(id: string, options?: FindNoteOptions | null | undefined): Note;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">노트를 읽을 Git 개체의 OID예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | FindNoteOptions</span>
    <br>
    <p class="param-description">노트를 찾기 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Note</span>
    <br>
    <p class="param-description">노트의 인스턴스예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">노트가 존재하지 않으면 에러를 던져요.</p>
  </li>
</ul>

## getObject {#getObject}

리포지토리에서 특정 개체를 조회해요.

```ts
getObject(oid: string): GitObject;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 개체의 ID(SHA-1)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">GitObject</span>
    <br>
    <p class="param-description">주어진 OID에 해당하는 개체를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">개체가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## getReference {#getReference}

리포지토리에서 특정 레퍼런스를 조회해요.

```ts
getReference(name: string): Reference;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 레퍼런스의 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">주어진 이름에 해당하는 레퍼런스를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">레퍼런스가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

### 예제

리포지토리에서 `HEAD` 레퍼런스를 가져와요.

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const reference = repo.getReference('HEAD');
```

## getRemote {#getRemote}

리포지토리에서 특정 리모트를 가져와요.

```ts
getRemote(name: string): Remote;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">가져올 리모트의 이름이에요.</p>P
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Remote</span>
    <br>
    <p class="param-description">주어진 이름에 해당하는 리모트를 반한해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리모트가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## getStatusFile {#getStatusFile}

단일 파일의 파일 상태를 가져와요.

이것은 제공한 파일 이름의 상태를 가져오려고 시도해요. 해당 이름과 일치하는 파일이 없으면 (HEAD, 인덱스 또는 작업 디렉토리에서) NotFound를 반환해요.

이름이 여러 파일과 일치하는 경우 (예를 들어, 경로가 디렉토리를 지정하거나 대소문자를 구분하지 않는 파일 시스템에서 실행 중이고 HEAD에 경로와 일치하는 두 개의 항목이 있는 경우), 올바른 결과를 제공할 수 없으므로 Ambiguous를 반환해요.

이것은 어떤 종류의 이름 변경 감지도 수행하지 않아요. 이름 변경에는 대상 집합이 필요하며 경로 필터링 때문에 이름 변경을 올바르게 확인할 수 있는 충분한 정보가 없어요. 이름 변경 감지와 함께 파일 상태를 확인하려면 전체 `statuses`를 수행하고 관심 있는 경로를 찾아 스캔하는 것 외에는 선택의 여지가 없어요.

작업 디렉터리에 없는 skip-worktree 비트가 설정된 파일(스파스 체크아웃 밖의 파일 등)은 git처럼 삭제됐다고 보고하지 않아요.

```ts
getStatusFile(path: string): Status;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">단일 파일 경로</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Status</span>
    <br>
    <p class="param-description">이 단일 파일의 <code>Status</code></p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">conflicted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스에 해결하지 않은 병합 충돌이 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">current</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">바뀌지 않은 파일이에요. 이때 나머지 필드는 모두 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignored</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 파일이고 무시 규칙에 걸려요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexDeleted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">삭제가 스테이징됐어요. <code>HEAD</code>에는 있고 인덱스에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexModified</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>HEAD</code>와 내용이나 실행 권한이 다르게 스테이징됐어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexNew</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">새 파일로 스테이징됐어요. 인덱스에는 있고 <code>HEAD</code>에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexRenamed</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">새 경로로 스테이징됐어요. <code>renamesHeadToIndex</code>를 켰을 때만 설정돼요. 켜지 않으면 <code>indexDeleted</code> 항목과 <code>indexNew</code> 항목으로 나뉘어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">indexTypechange</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>HEAD</code>와 다른 종류로 스테이징됐어요. 예를 들어 파일이 심볼릭 링크로 바뀐 경우예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtDeleted</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스에는 있는데 작업 디렉토리에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtModified</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">스테이징하거나 커밋한 뒤에 작업 디렉토리에서 바뀌었어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtNew</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 파일이에요. 작업 디렉토리에는 있고 인덱스에는 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtRenamed</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">스테이징하지 않고 작업 디렉토리에서 옮겼어요. <code>renamesIndexToWorkdir</code>를 켰을 때만 설정돼요. 켜지 않으면 <code>wtDeleted</code> 항목과 <code>wtNew</code> 항목으로 나뉘어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtTypechange</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리의 파일 종류가 인덱스와 달라요. 예를 들어 파일이 심볼릭 링크로 바뀐 경우예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">wtUnreadable</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 정보(<code>stat</code>)를 읽을 수 없어요. <code>includeUnreadable</code>을 켰을 때만 설정돼요. 파일 자체에 읽기 권한이 없는 것만으로는 설정되지 않아요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">상태 파일이 존재하지 않으면 오류를 던져요.</p>
  </li>
</ul>

## getSubmodule {#getSubmodule}

이름 또는 경로로 서브모듈 정보를 조회해요.

서브모듈 이름 또는 경로(보통 동일함)가 주어지면,
서브모듈을 설명하는 구조체를 반환해요.

```ts
getSubmodule(name: string): Submodule;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 이름 또는 경로; 후행 슬래시 허용.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule</span>
    <br>
    <p class="param-description">서브모듈.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">서브모듈을 찾을 수 없는 경우.</p>
  </li>
</ul>

## getTag {#getTag}

리포지토리에서 특정 해시(prefix hash)로 태그를 조회해요.

```ts
getTag(oid: string): Tag;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 태그의 해시(prefix hash)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tag</span>
    <br>
    <p class="param-description">주어진 해시에 해당하는 태그를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">태그가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## getTree {#getTree}

리포지토리에서 특정 트리 개체를 조회해요.

```ts
getTree(oid: string): Tree;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 트리 개체의 ID(SHA-1)예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tree</span>
    <br>
    <p class="param-description">주어진 OID에 해당하는 트리를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">트리가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## head {#head}

`HEAD`가 가리키는 레퍼런스를 가져와요.

```ts
head(): Reference;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">레퍼런스</span>
    <br>
    <p class="param-description">
      <code>HEAD</code>가 가리키는 레퍼런스를 반환해요.
    </p>
  </li>
</ul>

## index {#index}

이 리포지토리의 인덱스(Index) 파일을 가져와요.

커스텀 인덱스가 설정되지 않았다면, 기본 인덱스(`.git/index`)가 반환돼요.

```ts
index(): Index;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">리포지토리의 인덱스 파일을 반환해요.</p>
  </li>
</ul>

## isBare {#isBare}

이 리포지토리가 `bare` 리포지토리인지 확인해요.

```ts
isBare(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">리포지토리가 <code>bare</code> 리포지토리이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

이 리포지토리가 비어 있는지 확인해요.

빈 리포지토리는 레퍼런스가 없고 HEAD가 기본 브랜치를 가리켜요. 기본 브랜치는 git 설정의 `init.defaultBranch`이고, 설정이 없으면 `master`예요. 그래서 다른 `initialHead`로 새로 만든 리포지토리는 비어 있지 않다고 나와요.

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">리포지토리가 비어 있으면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## isHeadDetached {#isHeadDetached}

리포지토리 `HEAD`가 분리되었는지 확인해요.

```ts
isHeadDetached(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">리포지토리 <code>HEAD</code>가 분리된 경우 <code>true</code> 반환</p>
  </li>
</ul>

## isPathIgnored {#isPathIgnored}

무시 규칙이 주어진 경로에 적용되는지 테스트해요.

이 함수는 무시 규칙을 확인하여 주어진 파일에 적용되는지 확인해요.
이는 파일이 이미 인덱스에 있거나 리포지토리에 커밋되었는지 여부와 관계없이 파일이 무시될지를 나타내요.

```ts
isPathIgnored(path: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">확인할 경로</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">- 경로가 무시되면 true, 그렇지 않으면 false</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const isIgnored = repo.isPathIgnored("node_modules/some-package");
console.log(`Path is ${isIgnored ? "ignored" : "not ignored"}`);
```

## isShallow {#isShallow}

이 리포지토리가 얕은 클론(shallow clone)인지 확인해요.

```ts
isShallow(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">리포지토리가 얕은 클론이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## isSparseCheckout {#isSparseCheckout}

스파스 체크아웃이 켜져 있는지, 즉 `core.sparseCheckout`이 `true`인지 확인해요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
isSparseCheckout(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">es-git과 git 중 누가 설정했든 스파스 체크아웃이 켜져 있으면 <code>true</code>.</p>
  </li>
</ul>

## isWorktree {#isWorktree}

이 리포지토리가 작업 트리(worktree)인지 확인해요.

```ts
isWorktree(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">리포지토리가 작업 트리이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## mailmap {#mailmap}

이 리포지토리의 mailmap을 가져와요.

```ts
mailmap(): Mailmap | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | Mailmap</span>
    <br>
    <p class="param-description">mailmap이에요. 리포지토리에 매핑이 없으면 항목이 없는 mailmap을 반환해요. libgit2가 mailmap을 만들지 못했을 때만 <code>null</code>이에요.</p>
  </li>
</ul>

## merge {#merge}

주어진 커밋을 HEAD에 병합하고 결과를 작업 디렉토리에 써요. 모든 변경사항은 커밋을 위해 스테이징되고 모든 충돌은 인덱스에 기록돼요. 호출자는 이 작업이 완료된 후 리포지토리의 인덱스를 검사하고, 충돌을 해결하고, 커밋을 준비해야 해요.

git과의 호환성을 위해 리포지토리는 병합 상태가 돼요. 커밋이 완료되면 (또는 사용자가 중단하려는 경우) `cleanupState()`를 호출하여 이 상태를 지워야 해요.

```ts
merge(
  annotatedCommits: AnnotatedCommit[],
  mergeOptions?: MergeOptions | undefined | null,
  checkoutOptions?: CheckoutOptions | undefined | null,
): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">annotatedCommits</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit[]</span>
    <br>
    <p class="param-description">병합할 커밋</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">mergeOptions</span><span class="param-type">null | MergeOptions</span>
    <br>
    <p class="param-description">병합 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">diff3 스타일 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌이 발생하면 충돌 해결을 계속 시도하는 대신 즉시 종료</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">충돌 해결을 위해 선호할 측면 지정</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 이름 변경 감지</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">공백 양의 변경 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">줄 끝의 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">최소 diff를 찾기 위해 추가 시간 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되는 커밋에 여러 병합 베이스가 있는 경우, (여러 병합 베이스를 병합하여) 재귀적 병합 베이스를 구축하지 않고 단순히 첫 번째 베이스를 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">&quot;patience diff&quot; 알고리즘 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">크리스크로스 병합에 직면했을 때 가상 병합 베이스를 구축하기 위해 공통 조상을 병합하는 최대 횟수. 이 제한에 도달하면 다음 조상을 병합하려고 시도하는 대신 단순히 사용. 기본값은 무제한</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 이름이 변경된 것으로 간주할 유사성 (기본값 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">단순화된 diff 파일을 위해 비영숫자 영역 압축</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">생성된 인덱스에 REUC 확장을 쓰지 않음. 지금은 효과가 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">표준 충돌 병합 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">이름 변경을 위해 검사할 최대 유사성 소스 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단됨. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">checkoutOptions</span><span class="param-type">null | CheckoutOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 체크아웃을 취소하는 대신 충돌이 있더라도 안전한 파일 업데이트를 적용. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 공통 조상 측면 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타냄. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌에 대해 일반 병합 파일을 작성해야 하는지 나타냄. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">dirPerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 디렉토리가 생성되는 모드 설정. 기본값은 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타냄</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 처리</p>
      </li>
      <li class="param-li">
        <span class="param-name">dryRun</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">filePerm</span><span class="param-type">number</span>
        <br>
        <p class="param-description">새 파일이 생성되는 모드 설정. 기본값은 blob에 의해 지정된 0644 또는 0755</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">수정된 파일을 잠재적으로 삭제하는 것을 포함하여 작업 디렉토리를 대상과 일치시키기 위해 필요한 모든 조치를 취함</p>
      </li>
      <li class="param-li">
        <span class="param-name">ourLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 우리 측면 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃 중에 무시된 파일을 덮어써야 하는지 나타냄. 기본값은 true</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 경로 추가. 경로는 <code>disablePathspecMatch</code>가 설정되지 않는 한 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴. 경로가 지정되지 않으면 모든 파일이 체크아웃됨. 그렇지 않으면 지정된 경로만 체크아웃됨</p>
      </li>
      <li class="param-li">
        <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">안전 모드에서 존재하지 않는 파일 생성. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">refresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 전에 인덱스와 git 속성을 디스크에서 새로 고쳐야 하는지 나타냄. 기본값은 true</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 무시된 파일 제거. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리에서 추적되지 않은 파일 제거. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">safe</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 안전하게 수행되어야 함을 나타냄. 새 파일 생성은 허용하지만 기존 파일이나 변경사항을 덮어쓰지 않음. 이것이 기본값</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일 건너뛰기. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetDir</span><span class="param-type">string</span>
        <br>
        <p class="param-description">체크아웃할 디렉토리 설정</p>
      </li>
      <li class="param-li">
        <span class="param-name">theirLabel</span><span class="param-type">string</span>
        <br>
        <p class="param-description">충돌의 그들 측면 이름</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 업데이트된 파일의 정보를 인덱스에 쓰는 것을 방지. 기본값은 true</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이미 존재하는 파일의 내용만 업데이트. 설정되면 파일이 생성되거나 삭제되지 않음. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">useOurs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 파일의 스테이지 2 버전(&quot;우리 것&quot;)을 사용하여 충돌을 진행해야 하는지 나타냄. 기본값은 false</p>
      </li>
      <li class="param-li">
        <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">체크아웃이 파일의 스테이지 3 버전(&quot;그들 것&quot;)을 사용하여 충돌을 진행해야 하는지 나타냄. 기본값은 false</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 병합은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## mergeCommits {#mergeCommits}

두 커밋을 병합하여 병합 결과를 반영한 인덱스를 생성해요. 인덱스는 작업 디렉토리에 그대로 쓰거나 체크아웃할 수 있어요. 인덱스를 트리로 변환하려면 호출자가 병합 과정에서 발생한 충돌을 해결해야 해요.

이 인덱스는 리포지토리와 연결되어 있지 않으므로 `index.writeTreeTo(repo)`로 트리를 기록하세요.

```ts
mergeCommits(
  ourCommit: Commit,
  theirCommit: Commit,
  options?: MergeOptions | undefined | null,
): Index;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description"><code>ourCommit</code>에 병합할 커밋</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | MergeOptions</span>
    <br>
    <p class="param-description">병합 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">diff3 스타일 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌이 발생하면 계속 충돌을 해결하려고 시도하는 대신 즉시 종료</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">충돌 해결을 위해 선호할 측면 지정</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 이름 변경 감지</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">공백 양의 변경 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">줄 끝의 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">최소 diff를 찾기 위해 추가 시간 소요</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합되는 커밋에 여러 병합 베이스가 있는 경우, 재귀적 병합 베이스를 구축하지 않고(여러 병합 베이스를 병합하여) 단순히 첫 번째 베이스를 사용해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">&quot;patience diff&quot; 알고리즘 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">크리스크로스 병합에 직면했을 때 가상 병합 베이스를 구축하기 위해 공통 조상을 병합하는 최대 횟수. 이 제한에 도달하면 다음 조상을 병합하려고 시도하는 대신 단순히 사용해요. 기본값은 무제한이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 이름이 변경된 것으로 간주할 유사도 (기본값 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">단순화된 diff 파일을 위해 영숫자가 아닌 영역 압축</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">생성된 인덱스에 REUC 확장을 작성하지 않음. 지금은 효과가 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">표준 충돌 병합 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">이름 변경을 위해 검사할 최대 유사성 소스 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단되어요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">인덱스 결과</p>
  </li>
</ul>

## mergeTrees {#mergeTrees}

두 트리를 병합하여 병합 결과를 반영하는 인덱스를 생성해요. 인덱스는 작업 디렉토리에 그대로 쓰거나 체크아웃할 수 있어요. 인덱스를 트리로 변환하려면 호출자가 병합 과정에서 발생한 충돌을 해결해야 해요.

이 인덱스는 리포지토리와 연결되어 있지 않으므로 `index.writeTreeTo(repo)`로 트리를 기록하세요.

```ts
mergeTrees(
  ancestorTree: Tree,
  ourTree: Tree,
  theirTree: Tree,
  options?: MergeOptions | undefined | null,
): Index;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">ancestorTree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description">공통 조상 트리</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourTree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">theirTree</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Tree</span>
    <br>
    <p class="param-description"><code>ourTree</code>에 병합할 트리</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | MergeOptions</span>
    <br>
    <p class="param-description">병합 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">diff3 스타일 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">충돌이 발생하면 충돌 해결을 계속 시도하는 대신 즉시 종료</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
        <br>
        <p class="param-description">충돌 해결 시 우선할 측 지정</p>
      </li>
      <li class="param-li">
        <span class="param-name">findRenames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 이름 변경 감지</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">공백 양의 변경 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">줄 끝의 공백 무시</p>
      </li>
      <li class="param-li">
        <span class="param-name">minimal</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">최소 diff를 찾기 위해 추가 시간 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">병합하는 커밋에 여러 병합 베이스가 있는 경우, 재귀적 병합 베이스를 구축하지 않고(여러 병합 베이스를 병합하여) 단순히 첫 번째 베이스를 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">patience</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">&quot;patience diff&quot; 알고리즘 사용</p>
      </li>
      <li class="param-li">
        <span class="param-name">recursionLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">교차 병합에 직면했을 때 가상 병합 베이스를 구축하기 위해 공통 조상을 병합하는 최대 횟수. 이 제한에 도달하면 다음 조상을 병합하는 대신 단순히 사용해요. 기본값은 무제한이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 이름이 변경된 것으로 간주할 유사도 (기본값 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">단순화된 diff 파일을 위해 영숫자가 아닌 영역 압축</p>
      </li>
      <li class="param-li">
        <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">생성된 인덱스에 REUC 확장을 쓰지 않음. 지금은 효과가 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">표준 충돌 병합 파일 생성</p>
      </li>
      <li class="param-li">
        <span class="param-name">targetLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">이름 변경을 위해 검사할 최대 유사성 소스 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">인덱스 결과</p>
  </li>
</ul>

## note {#note}

개체에 대한 노트를 추가해요

`notesRef` 인수는 사용할 참조의 정규 이름이에요.
지정하지 않으면 기본값은 "refs/notes/commits"예요. `force`가 지정되면
이전에 존재하던 노트가 덮어써져요.

```ts
note(oid: string, note: string, options?: CreateNoteOptions | null | undefined): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">장식할 Git 개체의 OID 값이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">note</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">해당 개체 OID에 추가할 노트의 내용이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | CreateNoteOptions</span>
    <br>
    <p class="param-description">노트를 생성하기 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 작성자의 서명이에요. 제공되지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">노트 커밋 커미터의 서명이에요. 제공되지 않으면 리포지토리의 기본 서명을 사용해요. 리포지토리에 기본 서명이 설정되어 있지 않으면 오류가 발생해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에 사용되는 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">기존 노트를 덮어쓸지 여부예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">notesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description">사용할 참조의 정규 이름이에요. 기본값은 &quot;refs/notes/commits&quot;예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">노트의 OID 값이에요.</p>
  </li>
</ul>

## noteDefaultRef {#noteDefaultRef}

이 리포지토리의 기본 노트 참조를 가져와요

```ts
noteDefaultRef(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">기본 노트 참조 이름</p>
  </li>
</ul>

## notes {#notes}

이 리포지토리에서 노트용 새 이터레이터를 만들어요.

`notesRef` 인수는 사용할 참조의 표준 이름이고,
기본값은 "refs/notes/commits"예요.

```ts
notes(notesRef?: string | null | undefined): Notes;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">notesRef</span><span class="param-type">null | string</span>
    <br>
    <p class="param-description">사용할 참조의 표준 이름이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Notes</span>
    <br>
    <p class="param-description">모든 노트에 대한 이터레이터예요. 각 항목에는 노트의 ID인 <code>noteId</code>와 노트가 달린 객체의 ID인 <code>annotatedId</code>가 있어요. <code>getNote()</code>에는 <code>annotatedId</code>를 넘기세요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">노트 트리의 일부를 읽을 수 없으면 이터레이터가 오류를 던지고 끝나요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const { annotatedId } of repo.notes()) {
  const note = repo.getNote(annotatedId);
  console.log(annotatedId, note.message());
}
```

## openRebase {#openRebase}

기존에 `rebase()` 호출이나 다른 클라이언트에 의해 시작된 리베이스를 엽니다.

```ts
openRebase(options?: RebaseOptions | undefined | null): Rebase;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RebaseOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션과 병합 옵션처럼 리베이스 동작을 세부적으로 조절하는 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description"><code>Repository::rebase</code>, <code>next()</code> 및 <code>abort()</code> 중 파일이 작성되는 방법을 제어하는 옵션입니다. <code>init</code> 및 <code>next</code>에서는 기본값으로 최소 전략인 <code>GIT_CHECKOUT_SAFE</code>가 설정되며, <code>abort</code>에서는 git 의미론에 맞추기 위해 기본값으로 최소 전략인 <code>GIT_CHECKOUT_FORCE</code>가 설정됩니다. <code>dryRun</code>은 <code>inMemory</code>를 켠 <code>rebase()</code>에서만 쓸 수 있어요. 그 외에는 각 단계에 이전 단계의 파일이 필요해서 <code>InvalidArg</code> 에러를 던져요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서, 취소하지 않고 충돌이 있어도 안전 파일 업데이트를 적용합니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 조상측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타냅니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 일반 병합 파일을 작성해야 하는지 여부를 나타냅니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리가 생성될 때 사용할 모드를 설정합니다. 기본값은 0755입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타냅니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에서 지정한 경로를 경로 명세가 아닌 정확한 파일 경로로 처리합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일이 생성될 때 사용할 모드를 설정합니다. 기본값은 blob에 의해 결정된 0644 또는 0755입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리가 변경된 파일을 폐기할 가능성을 포함하여 목표와 일치하도록 필요한 모든 작업을 수행합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 우리측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃 중에 무시된 파일을 덮어쓸 지 여부를 나타냅니다. 기본값은 true입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 경로를 추가합니다. <code>disablePathspecMatch</code>가 설정되지 않은 경우 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴입니다. 경로가 지정되지 않으면 모든 파일이 체크아웃됩니다. 그렇지 않으면 지정된 경로만 체크아웃됩니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성합니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">커밋 수행 전에 인덱스와 git 속성을 디스크에서 새로고침할지 여부를 나타냅니다. 기본값은 true입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">무시된 파일을 작업 디렉터리에서 제거합니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">추적되지 않은 파일을 작업 디렉터리에서 제거합니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">새 파일을 생성하지만 기존 파일이나 변경 사항을 덮어쓰지 않고 안전하게 체크아웃할지 여부를 나타냅니다. 기본값입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너뜁니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 디렉터리를 설정합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 그들측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃 후 갱신된 파일의 정보를 인덱스에 기록하지 않도록 합니다. 기본값은 true입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트합니다. 설정된 경우 파일이 생성되거나 삭제되지 않습니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 발생 시 파일의 스테이지 2 버전(&quot;ours&quot;)으로 체크아웃을 진행할지 여부를 나타냅니다. 기본값은 false입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 발생 시 파일의 스테이지 3 버전(&quot;theirs&quot;)으로 체크아웃을 진행할지 여부를 나타냅니다. 기본값은 false입니다.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">inMemory</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션은 메모리 내 리베이스를 시작하고 호출자가 리베이스 작업을 단계별로 진행하고 리베이스된 변경 사항을 커밋할 수 있게 하지만 HEAD를 되돌리거나 리포지토리를 리베이스 상태로 업데이트하지 않습니다. 이는 작업 디렉터리(있을 경우)에 영향을 미치지 않습니다. 리베이스를 시작할 때만 적용되므로 이 메서드에서는 효과가 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description"><code>next()</code>를 시행하는 동안 트리를 병합하는 방법을 제어하는 옵션입니다.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일의 파일을 작성합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌이 발생하면 충돌 해결을 시도하지 않고 즉시 종료합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결을 위해 선택할 측을 지정합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경을 감지합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백을 무시합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변화를 무시합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝의 공백을 무시합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 차이를 찾기 위해 추가 시간을 사용합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합된 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합하여 재귀적 병합 베이스를 생성하지 않고, 대신 첫 번째 베이스만 사용합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;Patience diff&quot; 알고리즘을 사용합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">십자형 병합이 있는 경우 가상 병합 베이스를 빌드하기 위해 공통 조상을 병합할 최대 횟수입니다. 이 한도에 도달하면 다음 조상이 병합 시도가 아닌 단순히 사용됩니다. 기본값은 무제한입니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일이 이름이 바뀐 것으로 간주될 유사성(기본값 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">단순화된 차이 파일을 위해 비알파벳 문자 영역을 압축합니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장자를 기록하지 않습니다. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌된 병합 파일을 만듭니다.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경에 대해 검토할 최대 유사성 소스(기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값을 초과하면 부정확한 이름 변경 감지가 중단됩니다. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의합니다.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">quiet</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이 옵션은 이 리베이스를 작업하는 다른 클라이언트가 조용한 리베이스 경험을 제공하도록 명령하며, 이는 애플리케이션별 방식으로 선택할 수 있습니다. 이는 libgit2에 직접적인 영향을 주지 않으며, Git 도구 간의 상호 운용성을 위해 제공됩니다.</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewriteNotesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description"><code>finish()</code>에서 사용되며, 리베이스가 완료될 때 리베이스된 커밋의 노트를 다시 작성하는 데 사용되는 노트 참조 이름입니다. NULL인 경우, 구성 옵션 <code>notes.rewriteRef</code>의 내용이 참고되며, <code>notes.rewrite.rebase</code> 구성 옵션이 false로 설정되지 않는 한 참고됩니다. <code>notes.rewriteRef</code>가 또한 NULL이면, 노트는 다시 작성되지 않습니다.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Rebase</span>
    <br>
    <p class="param-description">단계를 반복하고 적용하기 위한 초기화된 리베이스 핸들입니다.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">기존 리베이스를 찾지 못한 경우 예외를 발생시킵니다.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 리베이스를 이어서 하거나 중단하는 작업은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

## path {#path}

일반 리포지토리의 경우 `.git` 폴더의 경로를 반환하고, `bare` 리포지토리의 경우 리포지토리 자체의 경로를 반환해요.

```ts
path(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">일반 리포지토리의 경우 <code>.git</code> 폴더의 경로를 반환하고, <code>bare</code> 리포지토리의 경우 리포지토리 자체의 경로를 반환해요.</p>
  </li>
</ul>

## pull {#pull}

`git pull`처럼 리모트에서 브랜치를 가져와서 현재 브랜치에 반영해요.

리모트와 브랜치는 현재 브랜치의 업스트림(`branch.<name>.remote`, `branch.<name>.merge`)을 기본값으로 사용해요.
반영 방식은 git 설정(`pull.ff`, `branch.<name>.rebase`, `pull.rebase`)을 따르고, 아무것도 설정되어 있지 않으면
fast-forward만 허용해요.

`pull()`은 로컬 변경사항을 덮어쓰지 않아요. 덮어써야 한다면 브랜치를 옮기기 전에 에러를 던져요. git과 마찬가지로 머지할 때는
스테이징된 변경사항이 없어야 하고, 무시된(ignored) 파일은 보호하지 않아요. pull이 같은 경로에 파일을 쓰면
무시된 파일을 대체하고, 파일 추적을 중단한 커밋을 리베이스가 다시 적용할 때도 마찬가지예요. 단, 추적하지 않거나 무시된 파일이 들어 있는 디렉터리나
체크아웃된 서브모듈을 지워야 한다면 에러를 던져요.

머지가 충돌하면 `MERGE_HEAD`와 인덱스의 충돌을 그대로 남겨요. 리베이스가 충돌하면 리베이스를 진행 중인 상태로 남겨서
`openRebase()`로 이어가거나 중단할 수 있어요. 리베이스는 작업 트리와 인덱스가 깨끗해야 하고, 로컬 커밋만 다시 적용해요.
리모트 추적 브랜치의 reflog로 분기 지점(fork point)을 계산하기 때문에, 업스트림이 다시 쓰거나 버린 커밋은 다시 적용하지 않아요.

작업은 리포지토리를 따로 연 워커 스레드에서 실행돼요. 반환된 Promise가 끝나기 전에는 JavaScript에서 이 리포지토리를 사용하지 마세요.
Promise가 끝나면 이 `Repository`의 인덱스를 다시 읽으므로, 인덱스를 변경했다면 먼저 `Index.write()`로 저장하세요. 저장하지 않은
변경사항이 있으면 `pull()`이 에러를 던져요. 단, 그사이 다른 프로세스가 인덱스 파일을 썼다면 저장하지 않은 변경사항을 찾지
못하고, 그 변경사항은 사라져요. `index.skipHash`를 설정했다면, 이 `Repository`가 인덱스를 읽은 뒤에 다른 프로세스가 인덱스 파일을
썼을 때도 `pull()`이 에러를 던져요. 이때는 먼저 `Index.read(true)`를 호출하세요.

```ts
pull(options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null): Promise<PullResult>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">PullOptions | null</span>
    <br>
    <p class="param-description">pull에 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">branch</span><span class="param-type">string</span>
        <br>
        <p class="param-description">가져와서 반영할 리모트 브랜치예요. <code>main</code>이나 <code>refs/heads/main</code>처럼 써요. <code>remote</code>를 넘기지 않았거나 현재 브랜치에 설정된 리모트와 같으면 현재 브랜치의 <code>branch.&lt;name&gt;.merge</code>를 기본값으로 사용해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">머지 커밋의 작성자와 커미터, 또는 리베이스된 커밋의 커미터예요. 기본값은 리포지토리의 기본 서명(<code>user.name</code> / <code>user.email</code>)이에요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">fetch에 사용할 옵션이에요. (인증 정보, 프록시, depth, 콜백 등)</p>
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
                <p class="param-description">팩 빌드 중 진행 정보를 전달하기 위해 호출할 함수예요. 이 함수는 팩 빌드 작업과 인라인으로 호출되므로 성능에 영향을 줄 수 있어요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushNegotiation</span><span class="param-type">(update: PushUpdate[]) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">리모트에 연결한 뒤, 레퍼런스나 객체를 보내기 전에 한 번 호출돼요. 에러를 던지거나 reject하면 푸시를 막을 수 있어요. 콜백의 인수는 대상에 명령으로 전송될 업데이트를 포함하는 슬라이스예요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushTransferProgress</span><span class="param-type">(current: number, total: number, bytes: number) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">push 전송 진행 상황을 모니터링하는 콜백.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushUpdateReference</span><span class="param-type">(refname: string, status: string | null) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">push 시 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조 이름이고, 두 번째는 서버에서 보낸 상태 메시지예요. 리모트가 참조를 받아들였으면 이미 최신이었던 경우에도 상태가 <code>null</code>이에요. <code>null</code>이 아니면 push가 거부된 거예요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">sidebandProgress</span><span class="param-type">(data: Uint8Array) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">리모트의 텍스트 진행 정보예요. progress 사이드 밴드를 통해 전송된 텍스트가 이 함수로 전달돼요 (이것은 &#39;counting objects&#39; 출력이에요).</p>
              </li>
              <li class="param-li">
                <span class="param-name">transferProgress</span><span class="param-type">(data: RemoteTransferProgress) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">fetch 중 전송 진행 상황과 함께 호출돼요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">updateTips</span><span class="param-type">(refname: string, oldId: string, newId: string) =&gt; void | Promise&lt;void&gt;</span>
                <br>
                <p class="param-description">참조가 로컬에서 업데이트될 때마다 해당 정보와 함께 콜백이 호출돼요.</p>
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
            <p class="param-description">이 fetch 작업에 추가할 HTTP 헤더 목록이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">fetch 깊이로, 각 원격 브랜치의 최신 커밋부터 가져올 커밋 수를 설정해요. 0보다 크면 얕은 리포지토리가 만들어져요(<code>Repository.isShallow()</code> 참고).  0 이하의 값이면 모든 커밋을 가져와요(사실상 깊이 제한을 선언하지 않은 것과 같아요). 이미 얕은 리포지토리를 전체 리포지토리로 바꾸지는 않으므로, 그럴 때는 <code>unshallow</code>를 사용해요.  로컬 전송은 얕은 fetch를 지원하지 않아서 로컬 경로나 <code>file://</code> URL에서는 <code>depth</code>가 실패해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">downloadTags</span><span class="param-type">AutotagOption</span>
            <br>
            <p class="param-description">태그 다운로드 방식을 설정해요.</p>
            <p class="param-description">
              - <code>Unspecified</code> : 리모트 설정을 따름<br>
              - <code>Auto</code> : 다운로드하는 개체에 연결된 태그만 가져옴 (기본값)<br>
              - <code>None</code> : refspec에서 지정된 태그 외에는 가져오지 않음<br>
              - <code>All</code> : 모든 태그를 가져옴
            </p>
          </li>
          <li class="param-li">
            <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
            <br>
            <p class="param-description">리모트 리디렉션(다른 URL로 이동) 허용 여부를 설정해요.</p>
            <p class="param-description">
              - <code>None</code> : 어떤 경우에도 리디렉션을 따르지 않음<br>
              - <code>Initial</code> : 초기 요청(<code>/info/refs</code>)에서만 리디렉션 허용 (기본값)<br>
              - <code>All</code> : 모든 요청에서 리디렉션 허용
            </p>
          </li>
          <li class="param-li">
            <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
            <br>
            <p class="param-description">fetch 작업에서 사용할 프록시 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.</p>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">auto</span><span class="param-type">boolean</span>
                <br>
                <p class="param-description">
                  Git 설정에서 자동으로 프록시를 감지할지 여부를 설정해요.  
                  이 옵션을 사용하면 <code>url</code> 설정을 덮어써요.
                </p>
              </li>
              <li class="param-li">
                <span class="param-name">url</span><span class="param-type">string</span>
                <br>
                <p class="param-description">
                  사용할 프록시의 URL을 명시적으로 지정해요.  
                  이 옵션을 사용하면 <code>auto</code> 설정을 덮어써요.
                </p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">prune</span><span class="param-type">FetchPrune</span>
            <br>
            <p class="param-description">fetch 이후 불필요한 브랜치를 정리(prune)할지 설정해요.</p>
            <p class="param-description">
              - <code>Unspecified</code> : 설정값을 따름<br>
              - <code>On</code> : 정리를 강제 수행<br>
              - <code>Off</code> : 정리를 강제 비활성화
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
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">머지, 또는 리베이스의 각 단계에 사용할 옵션이에요. <code>failOnConflict: true</code>는 지원하지 않고 에러를 던져요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일을 생성할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌이 발생하면 충돌 해결을 계속 시도하지 않고 즉시 종료할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결에서 우선할 쪽</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경을 감지할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝의 공백을 무시할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간을 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되는 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합해 재귀 병합 베이스를 만들지 않고 첫 번째 베이스만 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘을 사용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크로스 크로스 병합에서 가상 병합 베이스를 만들기 위해 공통 조상을 병합하는 최대 횟수. 이 제한에 도달하면 다음 조상은 병합을 시도하지 않고 그대로 사용해요. 기본값은 무제한</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일을 이름 변경으로 간주할 유사도(기본값 50)</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">단순화된 diff 파일을 위해 영숫자가 아닌 구간을 축약할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 기록하지 않을지 여부. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일을 생성할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경을 검사할 유사도 소스의 최대 개수(기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지를 중단해요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">remote</span><span class="param-type">string</span>
        <br>
        <p class="param-description">데이터를 가져올 리모트 이름이에요. 기본값은 현재 브랜치의 <code>branch.&lt;name&gt;.remote</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">strategy</span><span class="param-type">PullStrategy</span>
        <br>
        <p class="param-description">로컬 브랜치에 가져온 브랜치를 반영하는 방식이에요. 생략하면 git과 같은 우선순위로 git 설정을 따라요. <code>pull.ff=only</code>, <code>branch.&lt;name&gt;.rebase</code>, <code>pull.rebase</code>, <code>pull.ff</code> 순서예요. 아무것도 설정되어 있지 않으면 fast-forward만 허용하고, 브랜치가 갈라졌으면 에러를 던져요.</p>
        <p class="param-description"><code>pull()</code>이 로컬 브랜치에 가져온 브랜치를 반영하는 방식이에요.<br><br>- <code>FfOnly</code>: fast-forward만 해요. 브랜치가 갈라졌으면 에러를 던져요.<br>- <code>Merge</code>: 가능하면 fast-forward하고, 아니면 머지 커밋을 만들어요. git 설정에 <code>pull.ff=false</code>가 있으면 fast-forward가 가능해도 머지 커밋을 만들어요.<br>- <code>Rebase</code>: 가능하면 fast-forward하고, 아니면 가져온 브랜치 위에 로컬 커밋을 다시 적용해요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">중단 신호예요. 이미 시작한 병합이나 리베이스는 끝까지 진행돼요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;PullResult&gt;</span>
    <br>
    <p class="param-description"><code>PullResult</code>를 돌려줘요. <code>status</code>는 pull이 한 일이고, <code>head</code>와 <code>previousHead</code>는 pull 이후와 이전에 HEAD가 가리키는 커밋 ID예요. (아직 커밋이 없는 브랜치였다면 <code>previousHead</code>는 없어요)<br><code>fetchHead</code>는 가져온 커밋 ID이고, <code>strategy</code>는 git 설정까지 반영해서 실제로 사용한 방식이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetchHead</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">리모트 브랜치에서 가져온 커밋 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">head</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">pull 이후에 HEAD가 가리키는 커밋 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">previousHead</span><span class="param-type">string</span>
        <br>
        <p class="param-description">pull 이전에 HEAD가 가리키던 커밋 ID예요. 아직 커밋이 없는 브랜치였다면 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">status</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">PullStatus</span>
        <br>
        <p class="param-description"><code>pull()</code>이 한 일이에요.</p>
        <p class="param-description">- <code>UpToDate</code>: 로컬 브랜치에 가져온 커밋이 이미 있어서 바뀐 것이 없어요.<br>- <code>FastForward</code>: 로컬 브랜치를 가져온 커밋으로 옮겼어요. 아직 커밋이 없는 브랜치였다면 새로 만들었어요.<br>- <code>Merge</code>: 머지 커밋을 만들었어요.<br>- <code>Rebase</code>: 로컬 커밋을 가져온 커밋 위에 다시 적용했어요.<br>- <code>Conflict</code>: 충돌 때문에 머지나 리베이스가 멈췄어요. 머지라면 <code>MERGE_HEAD</code>와 인덱스의 충돌이 그대로 남아 있어요. 리베이스라면 진행 중인 상태로 남아 있어서 <code>openRebase()</code>로 이어서 하거나 중단할 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">strategy</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">PullStrategy</span>
        <br>
        <p class="param-description">git 설정까지 반영해서 실제로 사용한 방식이에요.</p>
        <p class="param-description">- <code>FfOnly</code>: fast-forward만 해요. 브랜치가 갈라졌으면 에러를 던져요.<br>- <code>Merge</code>: 가능하면 fast-forward하고, 아니면 머지 커밋을 만들어요. git 설정이 <code>pull.ff=false</code>이면 fast-forward할 수 있어도 머지 커밋을 만들어요.<br>- <code>Rebase</code>: 가능하면 fast-forward하고, 아니면 로컬 커밋을 가져온 브랜치 위에 다시 적용해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">다음 경우에는 로컬 브랜치를 바꾸지 않고 에러를 던져요. bare 리포지토리인 경우, 다른 작업(머지, 리베이스 등)이 진행 중인 경우, 인덱스에 충돌이 있는 경우, 스파스 체크아웃이 켜져 있는 경우,<br>HEAD가 분리되어 있는데 <code>remote</code>나 <code>branch</code>가 없는 경우, 현재 브랜치에 업스트림이 없는 경우, <code>branch</code>가 올바른 브랜치 이름이 아닌 경우,<br><code>mergeOptions.failOnConflict</code>가 <code>true</code>인 경우, <code>pull.rebase</code>가 <code>merges</code>나 <code>interactive</code>인 경우, fetch에 실패한 경우,<br><code>FfOnly</code> 방식에서 브랜치가 갈라진 경우, 커밋하지 않은 변경사항이 있는데 리베이스하려는 경우, 머지해야 하는데 스테이징된 변경사항이 있거나 공통 조상이 없는 경우,<br>로컬 변경사항을 덮어써야 하는 경우, 바꿔야 할 파일이 읽기 전용인 경우,<br><code>&lt;path&gt;.lock</code> 파일이 있어서 충돌을 쓸 수 없는 경우(예: <code>Gemfile</code>의 <code>Gemfile.lock</code>), 인덱스가 잠겨 있거나 인덱스에 저장하지 않은 변경사항이 있는 경우, fetch하는 동안 HEAD나 브랜치가 바뀐 경우,<br><code>fromEnv</code>로 연 리포지토리인 경우, 서명이 필요한데 설정된 서명이 없는 경우예요. 인덱스에 충돌이 있거나 커밋하지 않은 변경사항 때문에 실패했다면 에러는 <code>PullConflictError</code>이고, <code>conflicts</code>에 해당 파일이 들어 있어요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">무언가 바뀐 뒤 이후 단계에서 실패하면 에러를 던지지만 되돌리지는 않아요. 무엇이 남았는지는 에러 메시지에 적혀 있어요.<br>에러로 멈춘 리베이스는 진행 중인 상태로 남으므로 중단해야 하고, 도중에 실패한 체크아웃은 일부 파일이 바뀐 채로 남아요. 머지 커밋을 만들지 못한 머지는 <code>MERGE_HEAD</code>와 머지된 인덱스를 남겨요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

// git 설정에 따라 현재 브랜치의 업스트림을 pull 해요.
const result = await repo.pull();
console.log(result.status); // "FastForward"

// "origin"의 "main"을 리베이스로 pull 해요.
const rebased = await repo.pull({ remote: 'origin', branch: 'main', strategy: 'Rebase' });
if (rebased.status === 'Conflict') {
  // 충돌을 해결한 뒤 리베이스를 이어가거나 중단해요.
  const rebase = repo.openRebase();
  rebase.abort();
}
```

## rebase {#rebase}

`branch`에서 `upstream`에 포함되지 않은 커밋들을 선택해 `onto`로 지정된 새 기준(base) 위에 재적용하는 리베이스 작업을 초기화합니다. 

반환된 `Rebase`를 순회(`for (const op of rebase) { ... }` 또는 `next()` 호출)하여 리베이스를 진행하세요.

```ts
rebase(
  branch?: AnnotatedCommit | undefined | null,
  upstream?: AnnotatedCommit | undefined | null,
  onto?: AnnotatedCommit | undefined | null,
  options?: RebaseOptions | undefined | null,
): Rebase;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">branch</span><span class="param-type">null | AnnotatedCommit</span>
    <br>
    <p class="param-description">리베이스할 브랜치를 나타내는 Annotated Commit이에요. 일반적으로 브랜치의 <code>HEAD</code> 커밋이에요. 생략하면 현재 체크아웃된 브랜치를 사용해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">upstream</span><span class="param-type">null | AnnotatedCommit</span>
    <br>
    <p class="param-description">리베이스할 커밋의 &quot;원래 기반&quot;을 정의하는 Annotated Commit이에요. 생략하면 일반적으로 리포지토리는 브랜치의 구성된 업스트림을 사용하려고 해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">onto</span><span class="param-type">null | AnnotatedCommit</span>
    <br>
    <p class="param-description">선택한 커밋이 적용될 &quot;새 기반&quot;을 지정해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RebaseOptions</span>
    <br>
    <p class="param-description">체크아웃 옵션, 병합 옵션 및 메모리 내 리베이스와 같은 리베이스 동작에 대한 세부적인 제어를 제공해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description"><code>Repository::rebase</code>, <code>next()</code> 및 <code>abort()</code> 중에 파일이 작성되는 방식에 대한 옵션이에요. <code>init</code> 및 <code>next</code>에서는 최소 전략인 <code>GIT_CHECKOUT_SAFE</code>가 기본값이며, <code>abort</code>에서는 Git 의미론을 맞추기 위해 최소 전략 <code>GIT_CHECKOUT_FORCE</code>가 기본값이에요. <code>dryRun</code>은 <code>inMemory</code>를 켠 <code>rebase()</code>에서만 쓸 수 있어요. 그 외에는 각 단계에 이전 단계의 파일이 필요해서 <code>InvalidArg</code> 에러를 던져요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 충돌이 발생하더라도 체크아웃을 취소하는 대신 안전한 파일 업데이트를 적용해요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 조상 쪽 이름이에요</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대한 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타내요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대한 일반 병합 파일을 작성할지 여부를 나타내요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리가 생성될 때 모드를 설정해요. 기본값은 0755에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에서 지정한 경로를 경로 명세가 아닌 정확한 파일 경로로 취급해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일이 생성될 때 모드를 설정해요. 기본값은 blob에 따라 0644 또는 0755에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리를 목표와 일치시키기 위해 수정된 파일을 무시하는 등의 모든 조치를 취해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 측면을 나타내는 우리 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃 중에 무시된 파일이 덮어쓰여질지 여부를 나타내요. 기본값은 true에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 경로를 추가해요. 경로는 <code>disablePathspecMatch</code>가 설정되지 않는 한 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로가 지정되지 않으면 모든 파일이 체크아웃되고, 그렇지 않으면 지정된 경로만 체크아웃돼요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성해요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 전에 인덱스와 Git 속성을 디스크에서 새로 고칠지 여부를 나타내요. 기본값은 true에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 무시된 파일을 제거해요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 추적되지 않는 파일을 제거해요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">새 파일을 생성할 수 있지만 기존 파일이나 변경 사항을 덮어쓰지 않는 안전한 방식으로 체크아웃이 수행되어야 함을 나타내요. 이것이 기본값이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너떠요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 디렉터리를 설정해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 상대 측면을 나타내는 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃이 업데이트된 파일의 정보를 인덱스에 쓰지 않도록 방지해요. 기본값은 true에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트해요. 설정하면 파일이 생성되거나 삭제되지 않아요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 2 버전(&quot;ours&quot;)을 사용하도록 할지 여부를 나타내요. 기본값은 false에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃이 충돌 시 파일의 스테이지 3 버전(&quot;theirs&quot;)을 사용하도록 할지 여부를 나타내요. 기본값은 false에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">inMemory</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이는 메모리 내 리베이스를 시작하여 호출자가 리베이스 작업을 단계적으로 진행하고 리베이스된 변경 사항을 커밋할 수 있게 하지만, HEAD를 전환하거나 리포지토리가 리베이스 상태로 업데이트되지 않도록 해요. 작업 디렉터리(있는 경우)와 간섭하지 않아요. 리베이스를 시작할 때만 적용되므로 <code>openRebase()</code>에서는 효과가 없어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description"><code>next()</code> 동안 트리를 병합하는 방식을 제어하는 옵션이에요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일을 생성해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌이 발생할 경우, 계속해서 충돌 해결을 시도하지 않고 즉시 종료해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결을 위해 선호할 측을 지정해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경을 감지해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백을 무시해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백의 양의 변경을 무시해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">행 끝의 공백을 무시해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소한의 차이를 찾기 위해 추가 시간을 사용해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되는 커밋이 여러 병합 기반을 가지고 있는 경우, 이를 병합하여 재귀적인 병합 기반을 생성하지 않고, 대신 단순히 첫 번째 기반을 사용해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;인내심 있는 차이&quot; 알고리즘을 사용해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크리스크로스 병합을 만났을 때 가상 병합 기반을 구성하기 위해 공통 조상을 병합하는 최대 횟수에요. 이 제한에 도달하면 다음 조상은 병합 시도를 중단하고 단순히 사용돼요. 기본값은 무제한이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일을 이름 변경으로 간주할 유사도 (기본값 50)이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">간소화된 차이 파일을 위해 비 알파벳-숫자 영역을 축소해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 기록하지 않아요. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌된 병합 파일을 생성해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경에 대해 검사할 최대 유사도 소스 (기본 200) 이에요. 이름 변경 후보 (추가 / 삭제 쌍)의 수가 이 값을 초과하면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">quiet</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">다른 클라이언트에게 조용한 리베이스 경험을 제공하도록 지시하여 애플리케이션별 방식으로 이를 제공할 수 있어요. 이는 직접적으로 libgit2에 영향을 미치지 않지만 Git 도구 간의 상호 운용성을 위해 제공돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewriteNotesRef</span><span class="param-type">string</span>
        <br>
        <p class="param-description"><code>finish()</code>에서 사용되며, 리베이스가 끝날 때 리베이스된 커밋의 노트를 재작성하는 데 사용되는 노트 참조의 이름이에요. NULL인 경우 구성 옵션 <code>notes.rewriteRef</code>의 내용이 검토돼요. 구성 옵션 <code>notes.rewrite.rebase</code>가 false로 설정된 경우를 제외하고요. <code>notes.rewriteRef</code>도 NULL인 경우 노트는 재작성되지 않아요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Rebase</span>
    <br>
    <p class="param-description">단계를 반복하고 적용하는 초기화된 리베이스 핸들이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있고 <code>options.inMemory</code>가 <code>true</code>가 아니면 에러를 던져요. 작업 디렉터리에서 하는 리베이스는 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const branchRef = repo.getReference('refs/heads/other');
const upstreamRef = repo.getReference('refs/heads/main');
const branch = repo.getAnnotatedCommitFromReference(branchRef);
const upstream = repo.getAnnotatedCommitFromReference(upstreamRef);

const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };

const rebase = repo.rebase(branch, upstream);
for (const op of rebase) {
  rebase.commit({ committer: sig });
}
rebase.finish(sig);
```

## reflog {#reflog}

이름으로 reflog를 조회해요.

```ts
reflog(name: string): Reflog;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 reflog의 대상이 되는 참조 이름(예: &quot;HEAD&quot;, &quot;refs/heads/main&quot;)</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reflog</span>
    <br>
    <p class="param-description">주어진 참조 이름에 대한 Reflog 인스턴스</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">reflog가 존재하지 않거나 열 수 없으면 오류를 던져요.</p>
  </li>
</ul>

## reflogDelete {#reflogDelete}

reflog을 삭제해요.

```ts
reflogDelete(name: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">삭제할 reflog이 있는 참조의 이름</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">삭제에 실패하면 오류를 던져요.</p>
  </li>
</ul>

## reflogRename {#reflogRename}

reflog의 이름을 변경해요.

```ts
reflogRename(oldName: string, newName: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oldName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">참조의 이전 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">newName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">참조의 새 이름</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름 변경에 실패하면 오류를 던져요.</p>
  </li>
</ul>

## remoteNames {#remoteNames}

리포지토리에 설정된 모든 리모트 목록을 가져와요.

```ts
remoteNames(): string[];
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">이 리포지토리에 설정된 모든 리모트의 이름을 배열로 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
console.log(repo.remoteNames()); // ["origin"]
```

## revert {#revert}

지정된 커밋을 되돌리고, 해당 변경 사항의 역을 HEAD 커밋과 작업 디렉터리에 적용해요.

```ts
revert(
  commit: Commit,
  options?: RevertOptions | undefined | null,
): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">되돌릴 커밋.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RevertOptions | null</span>
    <br>
    <p class="param-description">되돌리기 작업의 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutOptions</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">작업 디렉터리를 업데이트할 때의 체크아웃 동작 옵션.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 충돌이 있을 때 체크아웃을 취소하는 대신 안전한 파일 업데이트를 적용해요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 조상 측 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부를 나타내요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 일반 병합 파일을 작성할지 여부를 나타내요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리를 생성할 때 사용할 모드를 설정해요. 기본값은 0755예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환과 같은 필터를 적용할지 여부를 나타내요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아닌 정확한 파일 경로로 처리해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일을 생성할 때 사용할 모드를 설정해요. 기본값은 blob에 따라 0644 또는 0755예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">수정된 파일을 삭제하는 것을 포함하여 작업 디렉터리를 대상과 일치시키기 위해 필요한 모든 작업을 수행해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 our 측 공통 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">체크아웃 중 무시된 파일을 덮어쓸지 여부를 나타내요. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 경로를 추가해요. <code>disablePathspecMatch</code>가 설정되지 않은 경우 해당 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로가 지정되지 않으면 모든 파일이 체크아웃돼요. 그렇지 않으면 지정된 경로만 체크아웃돼요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성해요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 전에 디스크에서 인덱스와 git 속성을 새로 고칠지 여부를 나타내요. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 무시된 파일을 제거해요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 추적되지 않는 파일을 제거해요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">기존 파일이나 변경 사항을 덮어쓰지 않고 새 파일 생성을 허용하는 안전한 방식으로 체크아웃을 수행할지 여부를 나타내요. 이것이 기본값이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되지 않은 인덱스 항목이 있는 파일을 건너뛰어요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 디렉터리 설정.</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 their 측 공통 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">업데이트된 파일 정보를 인덱스에 쓰는 것을 방지해요. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트해요. 설정된 경우 파일이 생성되거나 삭제되지 않아요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 스테이지 2 버전(&quot;ours&quot;)을 사용하여 체크아웃을 진행할지 여부를 나타내요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 스테이지 3 버전(&quot;theirs&quot;)을 사용하여 체크아웃을 진행할지 여부를 나타내요. 기본값은 false예요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">병합 커밋의 부모 번호(1부터 시작). 병합이 이 부모를 기준으로 만든 변경사항을 되돌려요. main에 병합한 브랜치라면 <code>1</code>이 main이므로, <code>1</code>을 넘기면 브랜치의 변경사항을 되돌려요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">병합 충돌 해결 옵션.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일 생성.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌이 발생하면 충돌 해결을 계속 시도하지 않고 즉시 종료해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결 시 우선할 측 지정.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경 감지.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백 무시.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경 무시.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝의 공백 무시.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간 사용.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되는 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합하여 재귀적 병합 베이스를 구축하는 대신 단순히 첫 번째 베이스를 사용해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘 사용.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">교차 병합 시 가상 병합 베이스를 구축하기 위해 공통 조상을 병합하는 최대 횟수. 이 한도에 도달하면 다음 조상을 병합 시도 없이 그대로 사용해요. 기본값은 무제한이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일 이름 변경으로 간주할 유사도(기본값 50).</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">단순화된 diff 파일을 위해 영숫자가 아닌 영역 압축.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 작성하지 않아요. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일 생성.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경 감지를 위해 검사할 최대 유사도 소스 수(기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">커밋이 병합 커밋이고 mainline이 지정되지 않은 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">되돌리기 작업 중 충돌이 발생한 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 되돌리기는 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const last = repo.head().target()!;
const commit = repo.getCommit(last);

// Revert and update working tree
repo.revert(commit);
repo.cleanupState();

// Revert a merge commit: specify the mainline parent
// repo.revert(mergeCommit, { mainline: 1 });
// repo.cleanupState();
```

## revertCommit {#revertCommit}

주어진 "our" 커밋에 대해 주어진 커밋을 되돌려서 되돌리기 결과를 반영하는 인덱스를 생성해요.

변경 사항을 적용하려면 반환된 인덱스를 디스크에 써야 해요.

```ts
revertCommit(
  revertCommit: Commit,
  ourCommit: Commit,
  options?: RevertCommitOptions | undefined | null,
): Index;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">revertCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">되돌릴 커밋.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ourCommit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
    <p class="param-description">되돌리기의 기준이 되는 커밋 (보통 HEAD).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">RevertCommitOptions | null</span>
    <br>
    <p class="param-description">되돌리기 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">mainline</span><span class="param-type">number</span>
        <br>
        <p class="param-description">병합 커밋의 부모 번호(1부터 시작). 병합이 이 부모를 기준으로 만든 변경사항을 되돌려요. main에 병합한 브랜치라면 <code>1</code>이 main이므로, <code>1</code>을 넘기면 브랜치의 변경사항을 되돌려요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mergeOptions</span><span class="param-type">MergeOptions</span>
        <br>
        <p class="param-description">병합 충돌 해결 옵션.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">diff3Style</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">diff3 스타일 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">failOnConflict</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 발생 시 충돌 해결을 계속 시도하지 않고 즉시 종료 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">fileFavor</span><span class="param-type">FileFavor</span>
            <br>
            <p class="param-description">충돌 해결 시 우선할 측면 지정.</p>
          </li>
          <li class="param-li">
            <span class="param-name">findRenames</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">파일 이름 변경 감지 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">모든 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceChange</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">공백 양의 변경 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ignoreWhitespaceEol</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">줄 끝 공백 무시 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">minimal</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">최소 diff를 찾기 위해 추가 시간 투입 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">noRecursive</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합할 커밋에 여러 병합 베이스가 있는 경우, 여러 병합 베이스를 병합하여 재귀적 병합 베이스를 구성하지 않고 단순히 첫 번째 베이스를 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">patience</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">&quot;patience diff&quot; 알고리즘 사용 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recursionLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">크리스크로스 병합 시 가상 병합 베이스를 구성하기 위해 공통 조상을 병합하는 최대 횟수. 이 한도에 도달하면 다음 조상은 병합 시도 없이 그대로 사용돼요. 기본값은 무제한.</p>
          </li>
          <li class="param-li">
            <span class="param-name">renameThreshold</span><span class="param-type">number</span>
            <br>
            <p class="param-description">파일 이름 변경으로 간주하는 유사도 (기본값 50).</p>
          </li>
          <li class="param-li">
            <span class="param-name">simplifyAlnum</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">간소화된 diff 파일을 위해 영숫자가 아닌 영역 압축 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipReuc</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">생성된 인덱스에 REUC 확장을 쓰지 않을지 여부. 지금은 효과가 없어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">standardStyle</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">표준 충돌 병합 파일 생성 여부.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetLimit</span><span class="param-type">number</span>
            <br>
            <p class="param-description">이름 변경 감지를 위해 검사할 최대 유사도 소스 수 (기본값 200). 이름 변경 후보(추가/삭제 쌍)의 수가 이 값보다 크면 부정확한 이름 변경 감지가 중단돼요. 이 설정은 <code>merge.renameLimit</code> 구성 값을 재정의해요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Index</span>
    <br>
    <p class="param-description">인덱스 결과.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">되돌릴 커밋이 머지인데 <code>mainline</code>을 지정하지 않은 경우예요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const head = repo.head().target()!;
const our = repo.getCommit(head);
const target = repo.getCommit(head);

// Compute a revert index and apply to working tree
const idx = repo.revertCommit(target, our);
repo.checkoutIndex(idx);
```

## revparse {#revparse}

주어진 리비전 표현식을 해석해요.

결과로 변환된 리비전(revspec) 정보를 반환해요.

```ts
revparse(spec: string): Revspec;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">spec</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">해석할 리비전 문자열이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Revspec</span>
    <br>
    <p class="param-description">해석된 리비전 정보를 포함하는 객체예요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">from</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 리비전 스펙에서 시작 지점을 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">리비전 스펙의 해석 모드를 나타내요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">to</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 리비전 스펙에서 끝 지점을 나타내요.</p>
      </li>
    </ul>
  </li>
</ul>

## revparseSingle {#revparseSingle}

주어진 리비전 문자열을 기반으로 단일 개체의 OID를 찾아요.

```ts
revparseSingle(spec: string): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">spec</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">조회할 리비전 문자열이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">조회된 개체의 OID(Object ID)를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">개체가 존재하지 않으면 오류를 발생시켜요.</p>
  </li>
</ul>

## revwalk {#revwalk}

커밋 그래프를 탐색할 수 있는 Revwalk를 생성해요.

```ts
revwalk(): Revwalk;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Revwalk</span>
    <br>
    <p class="param-description">이 리포지토리의 커밋 그래프를 순회하는 Revwalk를 반환해요.</p>
  </li>
</ul>

## setHead {#setHead}

리포지토리 `HEAD`가 지정된 참조를 가리키도록 만들어요.

제공된 참조가 트리나 blob를 가리키는 경우, `HEAD`는 변경되지 않고 오류가 반환돼요.

제공된 참조가 브랜치를 가리키는 경우, `HEAD`는 해당 브랜치를 가리키며 연결된 상태를 유지하거나, 아직 연결되지 않았다면 연결돼요. 브랜치가 아직 존재하지 않더라도 오류는 반환되지 않아요. 그러면 `HEAD`는 아직 생성되지 않은 브랜치에 연결돼요.

그렇지 않으면, `HEAD`는 분리되어 커밋을 직접 가리켜요.

```ts
setHead(refname: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description"><code>HEAD</code>가 가리킬 지정된 참조</p>
  </li>
</ul>

## setHeadDetached {#setHeadDetached}

리포지토리 HEAD가 커밋을 직접 가리키도록 만들어요.

제공된 commitish를 리포지토리에서 찾을 수 없으면, HEAD는 변경되지 않고 오류가 반환돼요.

제공된 commitish를 커밋으로 벗길 수 없으면, HEAD는 변경되지 않고 오류가 반환돼요.

그렇지 않으면, HEAD는 결국 분리되고 벗겨진 커밋을 직접 가리키게 돼요.

```ts
setHeadDetached(commitish: Commit): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commit</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Commit</span>
    <br>
  </li>
</ul>

## setHeadDetachedFromAnnotated {#setHeadDetachedFromAnnotated}

리포지토리 HEAD가 커밋을 직접 가리키도록 만들어요.

제공된 commitish를 리포지토리에서 찾을 수 없으면 HEAD는 변경되지 않고 오류가 반환돼요.
제공된 commitish를 커밋으로 벗길 수 없으면 HEAD는 변경되지 않고 오류가 반환돼요.
그렇지 않으면 HEAD는 결국 분리되어 벗겨진 커밋을 직접 가리키게 돼요.

```ts
setHeadDetachedFromAnnotated(commitish: AnnotatedCommit): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">commitish</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">AnnotatedCommit</span>
    <br>
    <p class="param-description">HEAD가 가리켜야 하는 주석이 달린 커밋</p>
  </li>
</ul>

## sparseCheckoutAdd {#sparseCheckoutAdd}

현재 콘 모드 스파스 체크아웃에 디렉터리를 추가해요.

`git sparse-checkout add <directories>`와 같은 동작이에요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
sparseCheckoutAdd(directories: string[]): SparseCheckoutResult;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">directories</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">추가할 디렉터리. 리포지토리 루트 기준의 상대 경로이고 <code>/</code>로 구분해요.</p>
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
    <p class="param-description">스파스 체크아웃이 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">기존 스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>sparseCheckoutSet()</code>과 같은 이유로 에러를 던져요.</p>
  </li>
</ul>

## sparseCheckoutDisable {#sparseCheckoutDisable}

스파스 체크아웃을 끄고 모든 파일을 체크아웃해요.

`git sparse-checkout disable`과 같은 동작이에요. 모든 인덱스 엔트리의 skip-worktree 비트를 지우고, 제외됐던 파일을
체크아웃하고, `core.sparseCheckout`을 `false`로 설정해요. 패턴 파일은 그대로 남겨 둬요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
sparseCheckoutDisable(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 bare이거나, 인덱스에 해결되지 않은 충돌이 있거나, 체크아웃할 디렉터리의 자리에 파일이 있으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리에 연결된 워크트리가 있는데 <code>extensions.worktreeConfig</code>가 켜져 있지 않으면 에러를 던져요.</p>
  </li>
</ul>

## sparseCheckoutList {#sparseCheckoutList}

현재 콘 모드 스파스 체크아웃의 디렉터리 목록을 가져와요.

`git sparse-checkout list`와 같은 동작이에요. 바로 들어 있는 파일만 암묵적으로 체크아웃되는 상위 디렉터리는 목록에
없어요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
sparseCheckoutList(): string[];
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">전체가 체크아웃된 디렉터리. 정렬돼 있어요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
</ul>

## sparseCheckoutReapply {#sparseCheckoutReapply}

작업 디렉터리와 skip-worktree 비트를 현재 스파스 체크아웃 패턴에 다시 맞춰요.

`git sparse-checkout reapply`와 같은 동작이에요. 로컬 변경 때문에 남겨 둔 파일을, 변경을 커밋하거나 버린 다음 지울 때
사용하세요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
sparseCheckoutReapply(): SparseCheckoutResult;
```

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
    <p class="param-description">스파스 체크아웃이 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 bare이거나, 인덱스에 해결되지 않은 충돌이 있거나, 리베이스가 진행 중이면 에러를 던져요.</p>
  </li>
</ul>

## sparseCheckoutSet {#sparseCheckoutSet}

콘 모드 스파스 체크아웃으로 주어진 디렉터리만 체크아웃해요.

`git sparse-checkout set --cone <directories>`와 같은 동작이고, 같은 상태를 써요. 설정의
`core.sparseCheckout`과 `core.sparseCheckoutCone`, git 디렉터리의 `info/sparse-checkout`, 그리고 콘 밖에
있는 모든 인덱스 엔트리의 skip-worktree 비트예요. 리포지토리 루트에 있는 파일, 주어진 디렉터리의 각 상위 디렉터리에 바로
들어 있는 파일, 주어진 디렉터리 아래의 모든 파일은 체크아웃된 상태로 남아요.

설정은 `extensions.worktreeConfig`가 켜져 있으면 `config.worktree`에, 아니면 리포지토리 설정에 써요. 이 메서드는
확장을 직접 켜지 않아요.

제외되는 파일에 로컬 변경이 있으면 git처럼 작업 디렉터리에 남겨 두고 `keptPaths`로 돌려줘요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

```ts
sparseCheckoutSet(directories: string[]): SparseCheckoutResult;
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

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const { keptPaths } = repo.sparseCheckoutSet(['packages/app', 'packages/shared']);
```

## stashApply {#stashApply}

스태시 목록에서 단일 스태시 상태를 적용해요.

이 메서드는 스태시 항목의 변경 사항을 작업 디렉터리에 적용해요.
`stashPop`과 달리, 적용 후 스태시 목록에서 스태시를 제거하지 않아요.
스태시된 변경 사항이 현재 작업 디렉터리와 충돌하는 경우 충돌이 발생할 수 있어요.

```ts
stashApply(index: number, options?: StashApplyOptions): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">적용할 스태시의 인덱스 (0이 가장 최근).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashApplyOptions | null</span>
    <br>
    <p class="param-description">스태시 적용 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reinstantiateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">스태시에서 인덱스를 재설치할지 여부. true이면 스태시에 기록된 인덱스 상태도 복원돼요. 기본값: false</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스태시 인덱스가 유효하지 않거나 적용 중 충돌이 발생한 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 스태시 적용은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Apply the most recent stash
repo.stashApply(0);

// Apply with options
repo.stashApply(0, { reinstantiateIndex: true });
```

## stashDrop {#stashDrop}

스태시 목록에서 단일 스태시 상태를 제거해요.

이 작업은 스태시 항목을 영구적으로 삭제해요. 스태시는 목록에서 제거되며
복구할 수 없어요. 이후의 모든 스태시는 재인덱싱돼요 (예: stash@{1}을 삭제하면
stash@{2}가 stash@{1}이 돼요).

```ts
stashDrop(index: number): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">삭제할 스태시의 인덱스 (0이 가장 최근 항목).</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스태시 인덱스가 유효하지 않은 경우.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Drop the most recent stash
repo.stashDrop(0);

// Drop the third stash
repo.stashDrop(2);
```

## stashList {#stashList}

리포지토리의 스태시 상태 목록을 가져와요.

리포지토리의 모든 스태시에 접근할 수 있는 StashList 개체를 반환해요.
목록은 가장 최근 스태시가 인덱스 0에 오도록 정렬되어 있어요.

```ts
stashList(): StashList;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashList</span>
    <br>
    <p class="param-description">리포지토리의 모든 스태시 항목에 접근할 수 있는 컨테이너.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

if (!stashList.isEmpty()) {
  console.log(`Found ${stashList.len()} stashes`);
  for (const stash of stashList.iter()) {
    console.log(`${stash.index()}: ${stash.message()}`);
  }
}
```

## stashPop {#stashPop}

스태시 목록에서 단일 스태시 상태를 적용하고, 성공하면 목록에서 제거해요.

이 메서드는 `stashApply`와 `stashDrop`을 하나의 작업으로 결합해요. 스태시를 작업 디렉터리에 적용하고, 성공하면 스태시 목록에서 제거해요.
적용에 실패한 경우(예: 충돌로 인해), 스태시는 목록에 남아 있어요.

```ts
stashPop(index: number, options?: StashApplyOptions): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">팝할 스태시의 인덱스 (0이 가장 최근).</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashApplyOptions | null</span>
    <br>
    <p class="param-description">스태시 적용 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">reinstantiateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">스태시에서 인덱스를 재설치할지 여부. true이면 스태시에 기록된 인덱스 상태도 복원돼요. 기본값: false</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스태시 인덱스가 유효하지 않거나 적용 중 충돌이 발생한 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 스태시 적용은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Pop the most recent stash
repo.stashPop(0);

// Pop with options
repo.stashPop(0, { reinstantiateIndex: true });
```

## stashSave {#stashSave}

로컬 변경 사항을 새 스태시에 저장해요.

이 메서드는 현재 작업 디렉터리와 인덱스 상태를 새 스태시 항목에 저장하여, 변경 사항을 임시로 보관하고 다른 작업을 할 수 있어요. 스태시 후 작업 디렉터리는 HEAD 커밋과 일치하도록 되돌아가요.

```ts
stashSave(options?: StashSaveOptions): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StashSaveOptions | null</span>
    <br>
    <p class="param-description">스태시 저장 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">무시된 파일을 스태시할지 여부. 기본값: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적되지 않은 파일을 스태시할지 여부. 기본값: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">keepIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">스태시 후 인덱스를 유지할지 여부. true이면 스태시 후에도 스테이징된 변경 사항이 인덱스에 남아 있어요. 기본값: false</p>
      </li>
      <li class="param-li">
        <span class="param-name">message</span><span class="param-type">string</span>
        <br>
        <p class="param-description">스태시 상태와 함께 저장되는 설명. 제공하지 않으면 기본 메시지가 생성돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">stasher</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">스태시를 수행하는 사람의 신원. 제공하지 않으면 리포지토리의 기본 서명을 사용해요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">스태시 상태를 담고 있는 커밋의 개체 ID예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스태시할 로컬 변경 사항이 없거나 스태시 작업이 실패한 경우.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있으면 에러를 던져요. 스태시 저장은 스파스 체크아웃을 따르지 않기 때문이에요. 먼저 <code>sparseCheckoutDisable()</code>을 호출하세요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');

// Simple stash
const stashId = repo.stashSave({
  stasher: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  message: 'WIP: implementing new feature'
});

// Stash including untracked files
repo.stashSave({
  stasher: { name: 'Seokju Na', email: 'seokju.me@toss.im' },
  includeUntracked: true
});
```

## state {#state}

현재 리포지토리의 상태를 반환해요.

```ts
state(): RepositoryState;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RepositoryState</span>
    <br>
    <p class="param-description">현재 리포지토리의 상태를 반환해요.</p>
    <p class="param-description">사용 가능한 상태는 다음과 같아요:
      <code>Clean</code>, <code>Merge</code>, <code>Revert</code>, <code>RevertSequence</code>, <code>CherryPick</code>,<br>
      <code>CherryPickSequence</code>, <code>Bisect</code>, <code>Rebase</code>, <code>RebaseInteractive</code>, <code>RebaseMerge</code>,<br>
      <code>ApplyMailbox</code>, <code>ApplyMailboxOrRebase</code>.</p>
  </li>
</ul>

## statuses {#statuses}

파일 상태 정보를 수집하고 반환된 구조체를 채워요.

상태를 필터링하기 위해 옵션에 pathspec이 주어진 경우, 이름 변경 감지(활성화한 경우)의 결과가 정확하지 않을 수 있다는 점에 주의해요. 이름 변경 감지를 올바르게 수행하려면 모든 파일을 고려할 수 있도록 pathspec 없이 호출해야 해요.

작업 디렉터리에 없는 skip-worktree 비트가 설정된 파일(스파스 체크아웃 밖의 파일 등)은 git처럼 삭제됐다고 보고하지 않아요.

```ts
statuses(options?: StatusOptions | null): Statuses;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">StatusOptions | null</span>
    <br>
    <p class="param-description">어떤 파일을 어떻게 알려줄지 정해요. 옵션이 없으면 추적하지 않는 파일과 무시된 파일을 포함해 인덱스와 작업 디렉토리의 상태를 알려주고, 이름 변경은 감지하지 않아요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>pathspecs</code>를 패턴이 아닌 경로 그대로 비교해요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">excludeSubmodules</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">타입이 바뀐 경우가 아니면 서브모듈을 건너뛰어요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeIgnored</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">무시된 파일도 알려줘요. 작업 디렉토리를 비교할 때만 적용돼요. 기본값: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">바뀌지 않은 파일도 알려줘요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadable</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 정보(<code>stat</code>)를 읽을 수 없는 파일을 건너뛰지 않고 <code>wtUnreadable</code>로 알려줘요. 읽기 권한만 없는 파일에는 적용되지 않아요. 그런 파일의 내용을 비교해야 하면 에러가 나요. <code>includeUnreadableAsUntracked</code>와 함께 쓸 수 없어요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUnreadableAsUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 정보(<code>stat</code>)를 읽을 수 없는 파일을 건너뛰지 않고 추적하지 않는 파일(<code>wtNew</code>)로 알려줘요. <code>includeUnreadable</code>과 함께 쓸 수 없어요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">includeUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 파일도 알려줘요. 작업 디렉토리를 비교할 때만 적용돼요. 기본값: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">noRefresh</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스 파일이 이 프로세스 밖에서 바뀌어도 디스크에서 다시 읽지 않아요. <code>updateIndex</code>와 함께 쓸 수 없어요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathspecs</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">이 fnmatch 스타일 패턴 중 하나와 일치하는 경로만 알려줘요. <code>disablePathspecMatch</code>를 켜면 이 경로 중 하나와 같은 경로만 알려줘요. 기본값: 모든 경로.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseIgnoredDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">무시된 디렉토리를 디렉토리 하나로 알려주지 않고 그 안의 파일을 각각 알려줘요. <code>git ls-files -o -i --exclude-standard</code>와 비슷해요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">recurseUntrackedDirs</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">추적하지 않는 디렉토리를 디렉토리 하나(끝에 슬래시가 붙은 경로)로 알려주지 않고 그 안의 파일을 각각 알려줘요. 기본값: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesFromRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">이름 변경을 감지할 때 내용이 다시 쓰인 파일도 고려해요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesHeadToIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">HEAD와 인덱스 사이의 이름 변경을 감지해서 <code>indexRenamed</code>로 알려줘요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesIndexToWorkdir</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">인덱스와 작업 디렉토리 사이의 이름 변경을 감지해서 <code>wtRenamed</code>로 알려줘요. 기본값: <code>false</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">이름 변경 감지를 켰을 때 두 파일을 이름 변경으로 볼 유사도(0~100)예요. <code>0</code>이면 기본값을 써요. 기본값: <code>50</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">show</span><span class="param-type">StatusShow</span>
        <br>
        <p class="param-description">어떤 비교를 알려줄지 정해요. <code>Index</code>(HEAD와 인덱스만), <code>Workdir</code>(인덱스와 작업 디렉토리만), <code>IndexAndWorkdir</code> 중 하나예요. 기본값: <code>IndexAndWorkdir</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">sortCaseInsensitively</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 시스템과 상관없이 대소문자를 구분하지 않고 경로를 정렬해요. <code>sortCaseSensitively</code>와 함께 쓸 수 없어요. 기본값: <code>false</code>(파일 시스템을 따라 정렬해요).</p>
      </li>
      <li class="param-li">
        <span class="param-name">sortCaseSensitively</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">파일 시스템과 상관없이 대소문자를 구분해서 경로를 정렬해요. <code>sortCaseInsensitively</code>와 함께 쓸 수 없어요. 기본값: <code>false</code>(파일 시스템을 따라 정렬해요).</p>
      </li>
      <li class="param-li">
        <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">바뀌지 않은 파일의 최신 stat 정보를 인덱스 파일에 다시 써서 이후 호출을 빠르게 해요. <code>noRefresh</code>와 함께 쓸 수 없어요. 스파스 체크아웃 밖의 파일이 작업 디렉터리에 있으면 효과가 없어요. 기본값: <code>false</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Statuses</span>
    <br>
    <p class="param-description">리포지토리에 대한 상태 정보 목록의 컨테이너</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">함께 쓸 수 없는 두 옵션이 모두 <code>true</code>이거나, <code>renameThreshold</code>가 100보다 크면 에러를 발생시켜요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const statuses = repo.statuses({ includeIgnored: false, renamesHeadToIndex: true });
for (const entry of statuses.iter()) {
  console.log(entry.path(), entry.status());
}
```

## statusShouldIgnore {#statusShouldIgnore}

주어진 파일에 무시 규칙이 적용되는지 테스트해요.

이 함수는 무시 규칙을 확인하여 주어진 파일에 적용되는지 확인해요. 이는 파일이 이미 인덱스에 있거나 리포지토리에 커밋되어 있는지와 관계없이 파일이 무시될지를 나타내요.

이를 이해하는 한 가지 방법은 파일이 포함된 디렉토리에서 "git add ."를 실행했을 때, 해당 파일이 추가될지 아닐지를 생각해보는 거예요.

```ts
statusShouldIgnore(path: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">주어진 파일 경로</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">무시 규칙이 주어진 파일에 적용되면 <code>true</code>를 반환</p>
  </li>
</ul>

## submodule {#submodule}

체크아웃을 위해 새 git 서브모듈을 설정해요.

이 기능은 서브모듈 내용의 fetch와 checkout까지 "git submodule add"를 수행해요. 새 서브모듈을 준비하고, `.gitmodules`에 항목을 만들고, 작업 디렉터리의 지정된 경로에 또는 `.git/modules`에 빈 초기화된 리포지토리를 만든 다음, 작업 디렉터리에서 새 리포지토리로 향하는 gitlink를 만들어요.

"git submodule add"를 완전히 에뮬레이트하려면 이 함수를 호출한 다음, 서브모듈 리포지토리를 `open()`하고 필요에 따라 clone 단계를 수행해요. 마지막으로 `addFinalize()`를 호출해 새 서브모듈과 `.gitmodules`를 인덱스에 추가하는 작업을 마무리해 커밋할 준비를 해요.

```ts
submodule(
  url: string,
  path: string,
  useGitlink?: boolean | null | undefined,
): Submodule;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 원격 URL</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈이 생성되어야 하는 경로</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">useGitlink</span><span class="param-type">null | boolean</span>
    <br>
    <p class="param-description">작업 디렉터리에 작업 디렉터리 내의 리포지토리 대신 <code>.git/modules</code>의 리포지토리를 가리키는 gitlink를 포함할지 여부</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule</span>
    <br>
    <p class="param-description">서브모듈</p>
  </li>
</ul>

## submodules {#submodules}

이 리포지토리의 모든 서브모듈을 로드하고 반환해요.

```ts
submodules(): Submodule[];
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Submodule[]</span>
    <br>
    <p class="param-description">이 리포지토리에 존재하는 모든 서브모듈 목록</p>
  </li>
</ul>

## submoduleSetBranch {#submoduleSetBranch}

구성에서 하위 모듈의 브랜치를 설정해요

이것을 호출한 후, 체크아웃된 하위 모듈 리포지토리에 변경 사항을 기록하기 위해 `Submodule#sync()`를 호출하고 싶을 수 있어요.

```ts
submoduleSetBranch(name: string, branchName: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성할 하위 모듈의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">branchName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">하위 모듈에 사용해야 하는 브랜치</p>
  </li>
</ul>

## submoduleSetIgnore {#submoduleSetIgnore}

구성에서 서브모듈에 대한 무시 규칙을 설정해요.

이 작업은 현재 로드된 어떤 인스턴스에도 영향을 주지 않아요.

```ts
submoduleSetIgnore(name: string, ignore: SubmoduleIgnore): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ignore</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">무시 규칙에 대한 새 값</p>
    <p class="param-description">서브모듈 무시 값<br><br>이 값들은 <code>submodule.$name.ignore</code> 구성 값에 대한 설정을 나타내요.<br>이 구성 값은 서브모듈 상태를 가져올 때 작업 디렉터리를 얼마나 깊게 살펴볼지 알려줘요.</p>
  </li>
</ul>

## submoduleSetUpdate {#submoduleSetUpdate}

구성에서 서브모듈의 업데이트 규칙을 설정해요

이 설정은 기존 인스턴스에는 영향을 주지 않아요.

```ts
submoduleSetUpdate(name: string, update: SubmoduleUpdate): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">update</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleUpdate</span>
    <br>
    <p class="param-description">사용할 새 값</p>
    <p class="param-description">서브모듈 업데이트 값<br><br>이 값들은 이 서브모듈에 대해 <code>git submodule update</code>를 어떻게 처리할지 말하는 <code>submodule.$name.update</code> 구성 값의 설정을 나타내는 값<br>이 값은 보통 &quot;.gitmodules&quot; 파일에 설정되고, 서브모듈이 초기화될 때 &quot;.git/config&quot;로 복사되는 값</p>
  </li>
</ul>

## submoduleSetUrl {#submoduleSetUrl}

구성에서 하위 모듈의 URL을 설정해요.

이것을 호출한 후에는 `Submodule#sync()`를 호출해서 변경 사항을 체크아웃된 하위 모듈 리포지토리에 기록하고 싶을 수도 있어요.

```ts
submoduleSetUrl(name: string, url: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성할 하위 모듈의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">url</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">하위 모듈에 사용해야 하는 URL</p>
  </li>
</ul>

## submoduleStatus {#submoduleStatus}

서브모듈의 상태를 가져와요.

이 함수는 서브모듈을 확인하고 상태를 판단하려고 해요. `SubmoduleStatus` 값들의 조합을 반환해요.

```ts
submoduleStatus(name: string, ignore: SubmoduleIgnore): number;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 이름</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">ignore</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">따를 무시 규칙</p>
    <p class="param-description">서브모듈 ignore 값<br><br>이 값들은 <code>submodule.$name.ignore</code> 설정 값에 대한 설정을 나타내며, 서브모듈 상태를 가져올 때 작업 디렉터리를 얼마나 깊게 확인할지 말해요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description"><code>SubmoduleStatus</code> 값들의 조합</p>
  </li>
</ul>

### 예제

```ts
import { openRepository, submoduleStatusContains, SubmoduleStatus } from 'es-git';

const repo = await openRepository('...');
const status = repo.submoduleStatus('mysubmodule', 'None');

console.log(
  submoduleStatusContains(status, SubmoduleStatus.InHead | SubmoduleStatus.InIndex)
); // true
```

## tagForeach {#tagForeach}

리포지토리에 있는 모든 태그를 순회하며 `callback`을 실행해요.  
콜백 함수는 태그 ID(OID)와 태그 이름을 인자로 받아요.

`tagNames()`와 마찬가지로 이름이 올바른 UTF-8이 아닌 태그와, 없는 태그를 가리키는 심볼릭 참조처럼 객체 ID를 찾을 수 없는 태그는 건너뛰어요.

```ts
tagForeach(callback: (oid: string, name: string) => boolean | 'stop' | null | void): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">callback</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">(oid: string, name: string) =&gt; boolean | &#39;stop&#39; | null | void</span>
    <br>
    <p class="param-description">각 태그에 대해 호출되는 콜백 함수예요. 아무것도 반환하지 않거나 <code>null</code> 또는 <code>true</code>를 반환하면 순회를 계속하고, <code>&#39;stop&#39;</code> 또는 <code>false</code>를 반환하면 순회를 중단해요. 그 외의 값을 반환하면 <code>TypeError</code>가 발생해요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const tags = [];
repo.tagForeach((sha, name) => {
  tags.push([name, sha]);
});

console.log(tags);
// [['aa0040546ed22b8bb33f3bd621e8d10ed849b02c', 'refs/tags/v0'],
//  ['674e3327707fcf32a348ecfc0cb6b93e57398b8c', 'refs/tags/v1'],
//  ['567aa5c6b219312dc7758ab88ebb7a1e5d36d26b', 'refs/tags/v2']]
```

## tagNames {#tagNames}

리포지토리에 있는 모든 태그 목록을 가져와요.

이름이 올바른 UTF-8이 아닌 태그와, 없는 태그를 가리키는 심볼릭 참조처럼 객체 ID를 찾을 수 없는 태그는 목록에서 빠져요.

```ts
tagNames(pattern?: string | null | undefined): string[];
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pattern</span><span class="param-type">null | string</span>
    <br>
    <p class="param-description">선택적으로 <code>fnmatch</code> 패턴을 지정할 수 있어요. 지정하면 해당 패턴과 일치하는 태그만 반환돼요.</p>
  </li>
</ul>

## workdir {#workdir}

현재 리포지토리의 작업 디렉터리 경로를 가져와요.

```ts
workdir(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">리포지토리의 작업 디렉터리 경로를 반환해요. <code>bare</code> 리포지토리인 경우 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## worktree {#worktree}

리포지토리에 새 worktree를 추가해요.

```ts
worktree(name: string, path: string, options?: WorktreeAddOptions | null | undefined): Worktree;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">추가할 worktree의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">worktree가 생성될 경로.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">WorktreeAddOptions | null</span>
    <br>
    <p class="param-description">worktree 추가를 위한 옵션.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkoutExisting</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">활성화하면 worktree 이름과 일치하는 기존 브랜치를 체크아웃해요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">lock</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">활성화하면 새로 추가된 worktree가 잠금 상태가 돼요. 기본값은 <code>false</code>예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">refName</span><span class="param-type">string</span>
        <br>
        <p class="param-description">새 worktree HEAD에 사용할 참조 이름. 기본값은 <code>null</code>이에요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Worktree</span>
    <br>
    <p class="param-description">새 worktree 인스턴스.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">worktree 추가에 실패하면 오류를 발생시켜요 (예: 경로가 이미 존재하거나, 잘못된 참조 이름이거나, 파일 시스템 오류가 있는 경우).</p>
  </li>
</ul>

## worktreeNames {#worktreeNames}

리포지토리의 모든 worktree의 이름을 나열해요.

```ts
worktreeNames(): string[];
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">worktree 이름의 배열.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">worktree 나열이 실패하면 오류를 발생시켜요 (예: 파일 시스템 오류 또는 리포지토리 손상).</p>
  </li>
</ul>
