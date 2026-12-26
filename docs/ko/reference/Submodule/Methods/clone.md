# clone

새로 생성된 서브모듈에 대해 클론 단계를 수행해요.

이 작업은 새로 생성된 서브모듈을 설정하기 위해 필요한 `git clone`을 수행해요.

## 시그니처

```ts
class Submodule {
  clone(
    options?: SubmoduleUpdateOptions | null | undefined,
    signal?: AbortSignal | null | undefined,
  ): Promise<Repository>;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | SubmoduleUpdateOptions</span>
    <br>
    <p class="param-description">사용할 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowFetch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">대상 커밋을 찾을 수 없을 때 서브모듈의 기본 리모트에서 fetch를 허용할지 여부. 기본값: <code>true</code></p>
      </li>
      <li class="param-li">
        <span class="param-name">checkout</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">이 옵션은 checkout 단계에 전달되는 옵션</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 충돌이 있더라도 checkout을 취소하는 대신 안전한 파일 업데이트를 적용할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 조상(ancestor) 측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 일반 merge 파일을 작성할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리를 생성할 때 사용할 모드. 기본값: 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환 같은 필터를 적용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아니라 정확한 파일 경로로 취급할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 여부만 확인하고 실제 변경은 하지 않는 드라이 런으로 checkout을 수행할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일을 생성할 때 사용할 모드. 기본값은 blob에 따라 0644 또는 0755</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">수정된 파일을 폐기할 수 있는 경우를 포함해 작업 디렉터리가 대상과 일치하도록 필요한 모든 동작을 수행할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 ours 측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">checkout 중에 무시된 파일을 덮어쓸지 여부. 기본값: true</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">checkout할 경로 추가. <code>disablePathspecMatch</code>가 설정되지 않았다면 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로를 지정하지 않으면 모든 파일을 checkout해요. 그렇지 않으면 지정된 경로만 checkout해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업을 수행하기 전에 디스크에서 인덱스와 git 속성을 새로고침할지 여부. 기본값: true</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 무시된 파일을 제거할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 추적되지 않은 파일을 제거할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">새 파일은 생성할 수 있지만 기존 파일이나 변경 사항은 덮어쓰지 않도록 안전하게 checkout을 수행할지 여부. 이 값이 기본이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">병합되지 않은 인덱스 엔트리가 있는 파일을 건너뛸지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">checkout할 디렉터리</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌의 공통 theirs 측 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">checkout이 업데이트된 파일 정보를 인덱스에 기록하지 못하게 할지 여부. 기본값: true</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트할지 여부. 설정하면 파일을 생성하거나 삭제하지 않아요. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 스테이지 2 버전(&quot;ours&quot;)을 사용해 checkout을 진행할지 여부. 기본값: false</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 스테이지 3 버전(&quot;theirs&quot;)을 사용해 checkout을 진행할지 여부. 기본값: false</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">콜백을 포함해 fetch를 제어하는 옵션</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
            <br>
            <p class="param-description">작업 중에 호출되는 함수들이에요. 작업은 함수가 반환한 프로미스를 기다려요. 함수가 에러를 던지거나 reject하면 작업이 멈추고 같은 에러로 거부돼요. 다만 <code>certificateCheck</code>의 에러는 <code>GitError</code>의 메시지로 바뀌어요.</p>
            <ul class="param-ul">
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
                <p class="param-description">push 시 업데이트된 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조 이름이고, 두 번째는 서버에서 보낸 상태 메시지예요. 상태가 <code>null</code>이 아니면 push가 거부된 것이에요.</p>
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
            <p class="param-description">이 fetch 작업에 추가 헤더 설정</p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">fetch 깊이로, 각 원격 브랜치의 최신 커밋부터 가져올 커밋 수를 설정해요. 0보다 크면 얕은 리포지토리가 만들어져요(<code>Repository.isShallow()</code> 참고).  0 이하의 값이면 모든 커밋을 가져와요(사실상 깊이 제한을 선언하지 않은 것과 같아요). 이미 얕은 리포지토리를 전체 리포지토리로 바꾸지는 않으므로, 그럴 때는 <code>unshallow</code>를 사용해요.  로컬 전송은 얕은 fetch를 지원하지 않아서 로컬 경로나 <code>file://</code> URL에서는 <code>depth</code>가 실패해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">downloadTags</span><span class="param-type">AutotagOption</span>
            <br>
            <p class="param-description">리모트의 태그에 대해 어떻게 동작할지 설정해요(예: 다운로드 중인 개체에 대한 태그를 자동으로 다운로드하거나, 모두 다운로드). 기본값은 태그 자동 추적이에요.</p>
            <p class="param-description">- <code>Unspecified</code> : 리모트 구성의 설정을 사용<br>- <code>Auto</code> : 이미 다운로드 중인 개체를 가리키는 태그를 서버에 요청<br>- <code>None</code> : refspec을 넘어서는 어떤 태그도 요청하지 않음<br>- <code>All</code> : 모든 태그를 요청</p>
          </li>
          <li class="param-li">
            <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
            <br>
            <p class="param-description">리모트 리디렉션 설정(다른 호스트로의 리디렉션 허용 여부) 설정. 기본적으로 git은 초기 요청(<code>/info/refs</code>)에서는 리디렉션을 따르지만 이후 요청에서는 따르지 않아요.</p>
            <p class="param-description">- <code>None</code> : fetch 또는 push의 어떤 단계에서도 오프사이트 리디렉션을 따르지 않음<br>- <code>Initial</code> : 초기 요청에서만 오프사이트 리디렉션을 허용. 기본값<br>- <code>All</code> : fetch 또는 push의 모든 단계에서 리디렉션을 허용</p>
          </li>
          <li class="param-li">
            <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
            <br>
            <p class="param-description">fetch 작업에 사용할 프록시 옵션 설정</p>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">auto</span><span class="param-type">boolean</span>
                <br>
                <p class="param-description">git 구성에서 프록시를 자동 감지하려고 시도해요. 이전에 지정된 <code>url</code>을 덮어써요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">url</span><span class="param-type">string</span>
                <br>
                <p class="param-description">사용할 프록시의 정확한 URL 지정. 이전에 지정된 <code>auto</code>를 덮어써요.</p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">prune</span><span class="param-type">FetchPrune</span>
            <br>
            <p class="param-description">fetch 이후 prune 수행 여부 설정</p>
            <p class="param-description">- <code>Unspecified</code> : 구성의 설정을 사용<br>- <code>On</code> : prune을 강제로 켬<br>- <code>Off</code> : prune을 강제로 끔</p>
          </li>
          <li class="param-li">
            <span class="param-name">unshallow</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>git fetch --unshallow</code>처럼 얕은 리포지토리에 없는 히스토리를 가져와요. 원격 리포지토리도 얕은 리포지토리라면 원격에 있는 만큼만 가져와요.  이미 열려 있는 <code>Repository</code>에서는 여전히 잘린 히스토리가 보일 수 있어요. 추가된 커밋을 읽으려면 <code>openRepository()</code>로 다시 여세요.  <code>true</code>이면 <code>depth</code>는 무시돼요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">init</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">서브모듈이 아직 초기화되지 않았으면 <code>init()</code>처럼 먼저 초기화해요. <code>clone()</code>에서는 무시해요. 기본값은 <code>false</code>예요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">작업을 취소하기 위한 선택적 AbortSignal</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Promise&lt;Repository&gt;</span>
    <br>
    <p class="param-description">새로 생성된 리포지토리 개체</p>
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
