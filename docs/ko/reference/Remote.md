# Remote

## defaultBranch {#defaultBranch}

리모트의 기본 브랜치를 가져와요.

리모트에 연결해서 기본 브랜치를 물어봐요. 데이터를 가져오지는 않아요.

```ts
defaultBranch(
  options?: DefaultBranchOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<string>;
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
        <p class="param-description">데이터를 전송하지 않으므로 <code>certificateCheck</code>처럼 연결에 관한 콜백만 호출돼요. 콜백 목록은 <a href="#fetch"><code>fetch()</code></a>와 같아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
        <br>
        <p class="param-description">인증에 사용할 credential, 또는 credential을 반환하는 함수예요. <a href="#fetch"><code>fetch()</code></a>의 <code>credential</code>과 같아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
        <br>
        <p class="param-description">연결에 사용할 프록시 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.</p>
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
    <p class="param-description"><code>options.credential</code>에 <code>type</code>별 필수 필드가 없으면 <code>InvalidArg</code> 오류가 발생해요. 연결에 실패해도 오류가 발생해요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

const branch = await remote.defaultBranch();
console.log(branch); // "refs/heads/main"

// 인증이 필요한 리모트에서 가져와요.
await remote.defaultBranch({ credential: { type: 'Plain', password: '<personal access token>' } });
```

## fetch {#fetch}

새 데이터를 다운로드하고 리모트 추적 브랜치를 업데이트해요.

이 메서드는 리모트에 연결하고 데이터를 다운로드한 후, 연결을 종료하고  
리모트 추적 브랜치를 업데이트하는 편리한 기능을 제공해요.

반환된 Promise가 끝날 때까지 리포지토리의 설정을 바꾸지 마세요. 다른 스레드에서 설정을 읽기 때문에, 동시에 바꾸면 프로세스가 비정상
종료될 수 있어요.

```ts
fetch(
  refspecs: string[],
  options?: FetchRemoteOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<FetchResult>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refspecs</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">리모트에서 가져올 레퍼런스 사양(refspecs)이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | FetchRemoteOptions</span>
    <br>
    <p class="param-description">리모트에서 데이터를 가져올 때 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">다양한 fetch 작업을 위한 옵션이에요.</p>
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
        <span class="param-name">reflogMsg</span><span class="param-type">string</span>
        <br>
        <p class="param-description">reflog에 남길 메시지예요.</p>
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
    <span class="param-type">Promise&lt;FetchResult&gt;</span>
    <br>
    <p class="param-description">fetch가 만들거나 옮기거나 삭제한 로컬 레퍼런스를 반환해요. 태그도 포함돼요. 바뀐 것이 없거나 <code>FETCH_HEAD</code>만 썼다면 <code>references</code>는 빈 배열이에요. 이름이 올바른 UTF-8이 아닌 레퍼런스는 들어 있지 않아요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">references</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">FetchReferenceResult[]</span>
        <br>
        <p class="param-description">변경된 레퍼런스마다 하나씩 들어 있어요. <code>refname</code>은 로컬 레퍼런스 이름이에요. <code>oldId</code>는 fetch 이전에 가리키던 ID이고, 새로 만들었으면 <code>null</code>이에요. <code>newId</code>는 fetch 이후에 가리키는 ID이고, 삭제했으면 <code>null</code>이에요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options.fetch.credential</code>에 <code>type</code>별 필수 필드(<code>SSHKeyFromPath</code>의 <code>privateKeyPath</code>, <code>SSHKey</code>의 <code>privateKey</code>, <code>Plain</code>의 <code>password</code>, <code>Username</code>의 <code>username</code>)가 없으면 <code>InvalidArg</code> 오류가 발생해요. 인증이 필요 없는 리모트에도 적용돼요. fetch 작업이 실패해도 오류가 발생해요. <code>updateTips</code> 콜백을 넘기면 이름이 올바른 UTF-8이 아닌 레퍼런스가 바뀔 때도 실패해요. 오류가 나기 전에 업데이트된 레퍼런스는 그대로 남아요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// "main" 브랜치 데이터를 가져와요.
await remote.fetch(['main']);

// 빈 배열을 전달하면, 리모트에 설정된 기본 refspec을 사용해 데이터를 가져와요.
await remote.fetch([]);
```

fetch가 무엇을 바꿨는지 확인해요.

```ts
const { references } = await remote.fetch([], { fetch: { prune: 'On' } });
const created = references.filter(({ oldId }) => oldId == null);
const deleted = references.filter(({ newId }) => newId == null);
```

리모트가 인증을 요청할 때 credential을 골라요.

```ts
await remote.fetch(['main'], {
  fetch: {
    credential: ({ url, usernameFromUrl, allowedTypes }) => {
      if (allowedTypes.includes('SSHKeyFromAgent')) {
        return { type: 'SSHKeyFromAgent', username: usernameFromUrl ?? 'git' };
      }
      // `null`을 반환하면 인증을 포기해요.
      return { type: 'Plain', password: tokenFor(new URL(url).host) };
    },
  },
});
```

## name {#name}

리모트의 이름을 가져와요.

```ts
name(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">리모트에 이름이 지정되지 않았으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름이 유효한 UTF-8 문자열이 아니면 오류를 발생시켜요.</p>
  </li>
</ul>

## prune {#prune}

리모트에서 더 이상 존재하지 않는 추적 레퍼런스를 정리해요.

이 `Remote`가 마지막으로 연결했을 때 리모트에 있던 레퍼런스와 비교하므로 먼저 `fetch([])`를 호출하세요. 시그널이나 콜백의 에러
때문에 호출이 중간에 멈춘 뒤에도 다시 호출해야 해요.

```ts
prune(options?: PruneOptions | null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | PruneOptions</span>
    <br>
    <p class="param-description">리모트 정리(prune) 작업을 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">credential</span><span class="param-type">Credential | ((args: CredentialCallbackArgs) =&gt; Credential | Promise&lt;Credential | null | undefined&gt; | null | undefined)</span>
        <br>
        <p class="param-description">인증에 사용할 credential, 또는 credential을 반환하는 함수예요.  prune은 마지막으로 리모트에 연결했을 때의 레퍼런스와 비교할 뿐 다시 연결하지 않으므로, 현재는 사용되지 않아요.</p>
        <p class="param-description">libgit2에서 Git 인증 정보를 나타내는 인터페이스예요.<br><br><code>SSHKeyFromPath</code>에는 <code>privateKeyPath</code>, <code>SSHKey</code>에는 <code>privateKey</code>, <code>Plain</code>에는 <code>password</code>, <code>Username</code>에는 <code>username</code>이 필요해요. 빈 비밀번호도 허용해요. 다른 유형에서 사용자 이름의 기본값은 <code>&quot;git&quot;</code>이고, <code>CredentialHelper</code>는 URL에 들어 있는 사용자 이름을 사용해요. 공개 키와 패스프레이즈는 선택 사항이에요.<br><br>인증 정보는 연결 전에 검증하며, 인증이 필요 없는 공개 또는 로컬 리모트에도 적용돼요. 인증이 필요하지 않으면 <code>credential</code>을 생략하세요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">요청을 중단할 때 사용할 <code>AbortSignal</code> 객체예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options.credential</code>에 <code>type</code>별 필수 필드(<code>SSHKeyFromPath</code>의 <code>privateKeyPath</code>, <code>SSHKey</code>의 <code>privateKey</code>, <code>Plain</code>의 <code>password</code>, <code>Username</code>의 <code>username</code>)가 없으면 <code>InvalidArg</code> 오류가 발생해요. 인증이 필요 없는 리모트에도 적용돼요. prune 작업이 실패해도 오류가 발생해요.</p>
  </li>
</ul>

## push {#push}

로컬 변경 사항을 리모트로 푸시(push)해요.

이 메서드는 푸시를 수행하는 모든 단계를 실행해요.  
만약 refspecs를 전달하지 않으면, 리모트에 설정된 기본 refspec이 사용돼요.

반환된 Promise가 끝날 때까지 리포지토리의 설정을 바꾸지 마세요. 다른 스레드에서 설정을 읽기 때문에, 동시에 바꾸면 프로세스가 비정상
종료될 수 있어요.

```ts
push(
  refspecs: string[],
  options?: PushOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<PushResult>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refspecs</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">리모트로 푸시할 refspec 목록이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | PushOptions</span>
    <br>
    <p class="param-description">푸시 작업을 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowRejected</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>true</code>이면 리모트가 일부 레퍼런스를 거부해도 resolve돼요. 레퍼런스별 <code>status</code>는 호출한 쪽에서 확인해야 해요. 기본값은 <code>false</code>예요.</p>
      </li>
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
            <p class="param-description">팩 빌드 중 진행 정보를 전달하기 위해 호출할 함수예요. 팩 빌드 작업과 인라인으로 호출되므로 성능에 영향을 줄 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushNegotiation</span><span class="param-type">(update: PushUpdate[]) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">리모트에 연결한 뒤, 레퍼런스나 객체를 보내기 전에 한 번 호출돼요. 에러를 던지거나 reject하면 푸시를 막을 수 있어요. 콜백에 전달되는 인수는 대상에 명령으로 전송될 업데이트를 포함하는 슬라이스예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushTransferProgress</span><span class="param-type">(current: number, total: number, bytes: number) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">푸시 전송 진행 상황을 모니터링하는 콜백.</p>
          </li>
          <li class="param-li">
            <span class="param-name">pushUpdateReference</span><span class="param-type">(refname: string, status: string | null) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">푸시 시 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조 이름이고, 두 번째는 서버가 보낸 상태 메시지예요. 리모트가 참조를 받아들였으면 이미 최신이었던 경우에도 상태가 <code>null</code>이에요. <code>null</code>이 아니면 푸시가 거부된 거예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">sidebandProgress</span><span class="param-type">(data: Uint8Array) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">원격으로부터의 텍스트 진행 정보예요. 진행 사이드 밴드를 통해 전송된 텍스트가 이 함수에 전달돼요 (이는 &#39;counting objects&#39; 출력이에요).</p>
          </li>
          <li class="param-li">
            <span class="param-name">transferProgress</span><span class="param-type">(data: RemoteTransferProgress) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">페치 중 전송 진행 상황과 함께 호출돼요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateTips</span><span class="param-type">(refname: string, oldId: string, newId: string) =&gt; void | Promise&lt;void&gt;</span>
            <br>
            <p class="param-description">로컬에서 참조가 업데이트될 때마다 해당 정보와 함께 콜백이 호출돼요.</p>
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
        <p class="param-description">이 푸시 작업에 추가할 HTTP 헤더 목록이에요.</p>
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
        <span class="param-name">pbParallelism</span><span class="param-type">number</span>
        <br>
        <p class="param-description">
          푸시할 데이터를 패킹할 때 사용할 병렬 작업 수를 설정해요.  
          0이면 자동으로 적절한 개수를 선택하며, 기본값은 1이에요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
        <br>
        <p class="param-description">푸시 작업에서 사용할 프록시 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.</p>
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
        <span class="param-name">remoteOptions</span><span class="param-type">string[]</span>
        <br>
        <p class="param-description">리모트에 전달할 추가 푸시 옵션이에요.</p>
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
    <span class="param-type">Promise&lt;PushResult&gt;</span>
    <br>
    <p class="param-description">리모트가 각 레퍼런스를 어떻게 처리했는지 반환해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">references</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">PushReferenceResult[]</span>
        <br>
        <p class="param-description">리모트가 결과를 알려준 레퍼런스마다 하나씩 들어 있어요. <code>refname</code>은 리모트의 레퍼런스 이름이고, <code>status</code>는 리모트가 받아들였으면 이미 최신이었던 경우에도 <code>null</code>이고, 거부됐으면 리모트가 보낸 이유예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options.credential</code>에 <code>type</code>별 필수 필드(<code>SSHKeyFromPath</code>의 <code>privateKeyPath</code>, <code>SSHKey</code>의 <code>privateKey</code>, <code>Plain</code>의 <code>password</code>, <code>Username</code>의 <code>username</code>)가 없으면 <code>InvalidArg</code> 오류가 발생해요. 인증이 필요 없는 리모트에도 적용돼요. push 작업이 실패해도 오류가 발생해요. 리모트가 레퍼런스를 하나라도 거부하고(예: hook) <code>options.allowRejected</code>가 <code>true</code>가 아니면 <code>PushRejectedError</code>가 발생하고, <code>references</code>에 거부된 레퍼런스가 들어 있어요. 이때도 다른 레퍼런스는 이미 업데이트됐을 수 있어요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// 로컬 "main" 브랜치를 리모트 "other" 브랜치로 푸시해요.
await remote.push(['refs/heads/main:refs/heads/other']);

// 인증 정보를 포함해서 푸시해요.
await remote.push(['refs/heads/main:refs/heads/other'], {
  credential: {
    type: 'Plain',
    password: '<personal access token>',
  },
});
```

리모트가 거부한 레퍼런스를 확인해요.

```ts
const { references } = await remote.push(['refs/heads/main', 'refs/heads/topic'], { allowRejected: true });
const rejected = references.filter(({ status }) => status != null);
```

## pushUrl {#pushUrl}

리모트의 푸시(push) URL을 가져와요.

```ts
pushUrl(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">푸시 URL이 설정되지 않았으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">URL이 유효한 UTF-8 문자열이 아니면 오류를 발생시켜요.</p>
  </li>
</ul>

## refspecs {#refspecs}

모든 refspec 목록을 가져와요.

유효한 UTF-8 형식이 아닌 `src` 또는 `dst` 값을 가진 refspec은 필터링돼요.

```ts
refspecs(): Refspec[];
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Refspec[]</span>
    <br>
    <p class="param-description">모든 refspec 목록을 반환해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">direction</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Direction</span>
        <br>
        <p class="param-description">- <code>Fetch</code> : 가져오는(fetch) 방향이에요.<br>- <code>Push</code> : 푸시하는(push) 방향이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dst</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">대상(destination) 지정자예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">강제 업데이트 여부예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">src</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">원본(source) 지정자예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');
const remote = repo.getRemote('origin');

// 리모트에 설정된 refspec 목록을 가져와요.
const refspecs = remote.refspecs();
console.log(refspecs[0]);
// "+refs/heads/*:refs/remotes/origin/*" refspec 예시
// {
//   "direction": "Fetch",
//   "src": "refs/heads/*",
//   "dst": "refs/remotes/origin/*",
//   "force": true
// }
```

## url {#url}

리모트의 URL을 가져와요.

```ts
url(): string;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">URL이 유효한 UTF-8 문자열이 아니면 오류를 발생시켜요.</p>
  </li>
</ul>
