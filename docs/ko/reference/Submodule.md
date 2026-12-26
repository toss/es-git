# Submodule

## submoduleStatusContains {#submoduleStatusContains}

서브모듈 상태에 지정된 값이 포함되어 있는지 확인해요.

```ts
function submoduleStatusContains(source: number, target: number): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">source</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">소스 상태</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">대상 상태</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">source 상태에 target 상태가 포함되어 있으면 <code>true</code>를 반환</p>
  </li>
</ul>

## addFinalize {#addFinalize}

새 git 서브모듈의 설정을 해결해요.

이 메서드는 add setup을 호출하고 서브모듈의 클론을 완료한 다음, 해당 서브모듈에서 호출해야 해요. 이 메서드는 `.gitmodules` 파일과 새로 클론된 서브모듈을 인덱스에 추가해서 커밋할 준비가 되도록 해요(하지만 실제로 커밋을 수행하지는 않아요).

```ts
addFinalize(): void;
```

## addToIndex {#addToIndex}

현재 서브모듈 HEAD 커밋을 상위 프로젝트의 인덱스에 추가해요.

```ts
addToIndex(writeIndex?: boolean | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">writeIndex</span><span class="param-type">null | boolean</span>
    <br>
    <p class="param-description">true이면 인덱스 파일이 즉시 기록되는 것. 그렇지 않으면 나중에 <code>Index</code>에서 <code>write()</code>를 명시적으로 호출해야 하는 것</p>
  </li>
</ul>

## clone {#clone}

새로 생성된 서브모듈에 대해 클론 단계를 수행해요.

이 작업은 새로 생성된 서브모듈을 설정하기 위해 필요한 `git clone`을 수행해요.

```ts
clone(
  options?: SubmoduleUpdateOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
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
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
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
            <p class="param-description">fetch 작업에 사용할 프록시 옵션 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.</p>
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

## headId {#headId}

현재 `HEAD` 트리에서 서브모듈의 OID를 가져와요.

```ts
headId(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">현재 <code>HEAD</code> 트리에서 서브모듈의 OID</p>
  </li>
</ul>

## ignoreRule {#ignoreRule}

서브모듈에 사용될 ignore 규칙을 가져와요.

```ts
ignoreRule(): SubmoduleIgnore;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SubmoduleIgnore</span>
    <br>
    <p class="param-description">서브모듈에 사용될 ignore 규칙</p>
    <p class="param-description">서브모듈 ignore 값<br><br>이 값들은 <code>submodule.$name.ignore</code> 설정 값에 대한 설정을 나타내며, 서브모듈 상태를 가져올 때 작업 디렉터리를 얼마나 깊게 살펴볼지를 말해요.</p>
  </li>
</ul>

## indexId {#indexId}

인덱스에서 서브모듈의 OID를 가져와요.

```ts
indexId(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">인덱스에서 서브모듈의 OID</p>
  </li>
</ul>

## init {#init}

서브모듈 정보를 ".git/config" 파일로 복사해요.

"git submodule init"과 마찬가지로, 서브모듈에 대한 정보를 ".git/config"에 복사해요. 위의 접근자 함수를 사용해서 메모리 내 git_submodule 개체를 변경하고, .gitmodules에 있는 내용을 덮어쓰면서 config에 무엇이 기록될지 제어할 수 있어요.

기본적으로 기존 항목은 덮어쓰지 않지만, `overwrite` 옵션을 켜면 강제로 업데이트돼요.

```ts
init(
  options?: SubmoduleInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | SubmoduleInitOptions</span>
    <br>
    <p class="param-description">초기화 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">overwrite</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>.git/config</code>에 이미 있는 항목을 덮어쓰고, <code>.gitmodules</code>에 없는 업데이트 규칙은 지워요. 기본값은 <code>false</code>예요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">작업을 취소하기 위한 선택적 AbortSignal</p>
  </li>
</ul>

## name {#name}

하위 모듈의 이름을 가져와요.

```ts
name(): string;
```

## open {#open}

하위 모듈의 리포지토리를 열어요.

이 기능은 하위 모듈이 작업 디렉터리에 체크아웃되어 있는 경우에만 동작해요.

```ts
open(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null</span>
    <br>
    <p class="param-description">옵션을 위해 비워 둔 자리예요. 아직 옵션이 없으므로 시그널을 넘길 때는 <code>null</code>을 넘기세요.</p>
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
    <p class="param-description">리포지토리</p>
  </li>
</ul>

## path {#path}

서브모듈의 경로를 가져와요.

```ts
path(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">서브모듈의 경로</p>
  </li>
</ul>

## reload {#reload}

config, index, `HEAD`에서 서브모듈 정보를 다시 읽어요.

이 서브모듈의 캐시된 서브모듈 정보가 변경되었을 가능성이 있다고 생각된다면, 이를 다시 읽기 위해 호출하세요.

```ts
reload(
  options?: SubmoduleReloadOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | SubmoduleReloadOptions</span>
    <br>
    <p class="param-description">다시 읽기 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">오래된 것처럼 보이지 않더라도 데이터를 다시 읽어요. 기본값은 <code>false</code>예요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">작업을 취소하기 위한 선택적 AbortSignal</p>
  </li>
</ul>

## repoInit {#repoInit}

클론을 준비하기 위해 서브모듈의 서브리포지토리를 설정해요.

이 함수는 원격에서 클론하기 전에, 서브모듈로부터 서브모듈 리포지토리를 초기화하고 설정하는 데 호출할 수 있어요.

```ts
repoInit(
  options?: SubmoduleRepoInitOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<Repository>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | SubmoduleRepoInitOptions</span>
    <br>
    <p class="param-description">리포지토리 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">useGitlink</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉터리에 리포지토리를 직접 두는 대신, <code>.git/modules</code>에 있는 리포지토리를 가리키는 gitlink를 둘지 여부예요. 기본값은 <code>false</code>예요.</p>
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
    <p class="param-description">리포지토리</p>
  </li>
</ul>

## sync {#sync}

서브모듈 원격 정보를 서브모듈 리포지토리에 복사해요.

이 작업은 서브모듈 URL에 대한 정보를 체크아웃된 서브모듈 설정으로 복사하며, "git submodule sync"처럼 동작해요. 이 기능은 서브모듈의 URL을 변경했거나(또는 업스트림 변경 사항을 가져오는 과정에서 변경되었을 수도 있어요) 로컬 리포지토리를 업데이트해야 할 때 유용해요.

```ts
sync(options?: null | undefined, signal?: AbortSignal | null | undefined): Promise<void>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null</span>
    <br>
    <p class="param-description">옵션을 위해 비워 둔 자리예요. 아직 옵션이 없으므로 시그널을 넘길 때는 <code>null</code>을 넘기세요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">null | AbortSignal</span>
    <br>
    <p class="param-description">작업을 취소하기 위한 선택적 AbortSignal</p>
  </li>
</ul>

## update {#update}

서브모듈을 업데이트해요.

이 작업은 누락된 서브모듈을 클론하고, 포함하고 있는 리포지토리의 인덱스에 지정된 커밋으로 서브리포지토리를 체크아웃해요. 서브모듈 리포지토리에 대상 커밋이 포함되어 있지 않으면, options에 제공된 fetch 옵션을 사용해 서브모듈을 fetch해요.

`git submodule update --checkout`처럼 `updateStrategy()`가 무엇을 반환하든 항상 커밋을 체크아웃해요. 값이 `None`인 서브모듈도 업데이트해요.

`options.checkout.dryRun`을 설정해도 리포지토리가 없는 서브모듈의 리포지토리를 만들고, 서브모듈의 HEAD를 옮겨요. 서브모듈의 파일만 그대로 둬요.

```ts
update(
  options?: SubmoduleUpdateOptions | null | undefined,
  signal?: AbortSignal | null | undefined,
): Promise<void>;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | SubmoduleUpdateOptions</span>
    <br>
    <p class="param-description">업데이트를 위한 구성 옵션</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">allowFetch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">대상 커밋을 찾지 못했을 때 서브모듈의 기본 원격에서 fetch하는 것을 허용할지 여부. 기본값: <code>true</code>.</p>
      </li>
      <li class="param-li">
        <span class="param-name">checkout</span><span class="param-type">CheckoutOptions</span>
        <br>
        <p class="param-description">이 옵션들은 checkout 단계에 전달되는 옵션</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">allowConflicts</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 충돌이 있더라도 checkout을 취소하는 대신 안전한 파일 업데이트를 적용할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">ancestorLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 조상(ancestor) 측의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleDiff3</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 diff3 형식 파일에 공통 조상 데이터를 포함할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">conflictStyleMerge</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌에 대해 일반 merge 파일을 작성할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">dirPerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 디렉터리를 생성할 때 사용할 모드 설정. 기본값은 0755예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">disableFilters</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">CRLF 변환 같은 필터를 적용할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description"><code>path</code>에 지정된 경로를 pathspec이 아니라 정확한 파일 경로로 처리할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">dryRun</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리의 파일을 바꾸지 않아요. <code>merge()</code>, <code>cherrypick()</code>, <code>revert()</code>는 이 옵션을 켜도 리포지토리를 바꿔요. <code>updateIndex</code>가 <code>false</code>이거나 <code>skipUnmerged</code>가 <code>true</code>인 경우가 아니면 체크아웃하는 경로의 충돌을 인덱스에 기록하고, <code>cleanupState()</code>를 호출하기 전까지 <code>state()</code>가 달라져요. 작업 디렉터리, 인덱스, 상태를 바꾸지 않고 결과만 계산하려면 <code>mergeCommits()</code>, <code>cherrypickCommit()</code>, <code>revertCommit()</code>을 사용하세요. 이때도 객체는 쓸 수 있어요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">filePerm</span><span class="param-type">number</span>
            <br>
            <p class="param-description">새 파일을 생성할 때 사용할 모드 설정. 기본값은 blob에 따라 0644 또는 0755예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">force</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">수정된 파일을 버릴 수도 있도록 작업 디렉터리를 대상과 일치시키기 위해 필요한 모든 작업을 수행할지 여부</p>
          </li>
          <li class="param-li">
            <span class="param-name">ourLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 우리(ours) 측의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">overwriteIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">checkout 중에 무시된 파일을 덮어쓸지 여부. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">path</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 경로 추가. <code>disablePathspecMatch</code>가 설정되지 않으면 경로는 &lt;a href=&quot;https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec&quot;&gt;pathspec&lt;/a&gt; 패턴이에요. 경로를 지정하지 않으면 모든 파일을 체크아웃해요. 그렇지 않으면 지정된 경로들만 체크아웃해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">recreateMissing</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">안전 모드에서 존재하지 않는 파일을 생성할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">refresh</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업을 수행하기 전에 디스크에서 인덱스와 git 속성을 새로 고칠지 여부. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeIgnored</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 무시된 파일을 제거할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">removeUntracked</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">작업 디렉터리에서 추적되지 않는 파일을 제거할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">safe</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">새 파일 생성은 허용하되 기존 파일이나 변경 사항은 덮어쓰지 않는 안전한 방식으로 checkout을 수행할지 여부. 이것이 기본값이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">skipUnmerged</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">인덱스 항목이 병합되지 않은 파일을 건너뛸지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">targetDir</span><span class="param-type">string</span>
            <br>
            <p class="param-description">체크아웃할 디렉터리 설정</p>
          </li>
          <li class="param-li">
            <span class="param-name">theirLabel</span><span class="param-type">string</span>
            <br>
            <p class="param-description">충돌에서 공통 그들(theirs) 측의 이름</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateIndex</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">checkout이 업데이트된 파일 정보을 인덱스에 기록하지 못하게 할지 여부. 기본값은 true예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">updateOnly</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">이미 존재하는 파일의 내용만 업데이트할지 여부. 설정하면 파일이 생성되거나 삭제되지 않아요. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useOurs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 stage 2 버전(&quot;ours&quot;)을 사용해 checkout을 진행할지 여부. 기본값은 false예요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">useTheirs</span><span class="param-type">boolean</span>
            <br>
            <p class="param-description">충돌 시 파일의 stage 3 버전(&quot;theirs&quot;)을 사용해 checkout을 진행할지 여부. 기본값은 false예요.</p>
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
            <p class="param-description">이 fetch 작업에 대한 추가 헤더 설정</p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">fetch 깊이로, 각 원격 브랜치의 최신 커밋부터 가져올 커밋 수를 설정해요. 0보다 크면 얕은 리포지토리가 만들어져요(<code>Repository.isShallow()</code> 참고).  0 이하의 값이면 모든 커밋을 가져와요(사실상 깊이 제한을 선언하지 않은 것과 같아요). 이미 얕은 리포지토리를 전체 리포지토리로 바꾸지는 않으므로, 그럴 때는 <code>unshallow</code>를 사용해요.  로컬 전송은 얕은 fetch를 지원하지 않아서 로컬 경로나 <code>file://</code> URL에서는 <code>depth</code>가 실패해요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">downloadTags</span><span class="param-type">AutotagOption</span>
            <br>
            <p class="param-description">원격의 태그에 대해 어떻게 동작할지 설정해요. 예를 들어 다운로드 중인 개체에 대한 태그를 자동으로 다운로드할지, 또는 전부 다운로드할지 등을 정해요. 기본값은 태그를 자동으로 따라가는 거예요.</p>
            <p class="param-description">- <code>Unspecified</code> : 원격 구성의 설정을 사용<br>- <code>Auto</code> : 이미 다운로드 중인 개체를 가리키는 태그를 서버에 요청<br>- <code>None</code> : refspecs를 넘는 어떤 태그도 요청하지 않음<br>- <code>All</code> : 모든 태그를 요청</p>
          </li>
          <li class="param-li">
            <span class="param-name">followRedirects</span><span class="param-type">RemoteRedirect</span>
            <br>
            <p class="param-description">원격 리다이렉션 설정. 다른 호스트로의 리다이렉트를 허용할지 여부예요. 기본적으로 git은 초기 요청(<code>/info/refs</code>)에서는 리다이렉트를 따르지만, 이후 요청에서는 따르지 않아요.</p>
            <p class="param-description">- <code>None</code> : fetch 또는 push의 어떤 단계에서도 사이트 외부 리다이렉트를 따르지 않음<br>- <code>Initial</code> : 초기 요청에서만 사이트 외부 리다이렉트를 허용. 이것이 기본값이에요.<br>- <code>All</code> : fetch 또는 push의 어떤 단계에서도 리다이렉트를 허용</p>
          </li>
          <li class="param-li">
            <span class="param-name">proxy</span><span class="param-type">ProxyOptions</span>
            <br>
            <p class="param-description">fetch 작업에 사용할 프록시 옵션 설정이에요. <code>https://</code> 리모트에 사용해요. <code>http://</code> 리모트에는 Windows에서만 사용하고, 다른 운영체제에서는 프록시를 거치지 않고 리모트에 직접 연결해요.</p>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">auto</span><span class="param-type">boolean</span>
                <br>
                <p class="param-description">git 구성에서 프록시를 자동 감지해 보세요. 이 설정은 이전에 지정한 <code>url</code>을 덮어써요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">url</span><span class="param-type">string</span>
                <br>
                <p class="param-description">사용할 프록시의 정확한 URL을 지정해요. 이 설정은 이전에 지정한 <code>auto</code>를 덮어써요.</p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">prune</span><span class="param-type">FetchPrune</span>
            <br>
            <p class="param-description">fetch 후 prune을 수행할지 여부 설정</p>
            <p class="param-description">- <code>Unspecified</code> : 구성의 설정을 사용.<br>- <code>On</code> : prune을 강제로 켬.<br>- <code>Off</code> : prune을 강제로 끔</p>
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

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>options.fetch.credential</code>에 <code>type</code>별 필수 필드(<code>SSHKeyFromPath</code>의 <code>privateKeyPath</code>, <code>SSHKey</code>의 <code>privateKey</code>, <code>Plain</code>의 <code>password</code>, <code>Username</code>의 <code>username</code>)가 없으면 <code>InvalidArg</code> 오류가 발생해요. 인증이 필요 없는 리모트에도 적용돼요. update 작업이 실패해도 오류가 발생해요. 서브모듈에 스파스 체크아웃이 켜져 있고 업데이트가 그 밖의 파일을 쓰게 되면, 파일을 바꾸지 않고 <code>code</code>가 <code>SparseCheckout</code>인 오류가 발생해요. <code>options.checkout.force</code>나 <code>options.checkout.recreateMissing</code>을 켜면 항상 그래요.</p>
  </li>
</ul>

## updateStrategy {#updateStrategy}

서브모듈에 사용될 업데이트 규칙을 가져와요.

```ts
updateStrategy(): SubmoduleUpdate;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">SubmoduleUpdate</span>
    <br>
    <p class="param-description">서브모듈에 사용될 업데이트 규칙</p>
    <p class="param-description">서브모듈 업데이트 값<br><br>이 값들은 <code>submodule.$name.update</code> 구성 값에 대한 설정을 나타내며, 이 구성 값은 이 서브모듈에 대해 <code>git submodule update</code>를 어떻게 처리할지 말해요. 값은 보통 &quot;.gitmodules&quot; 파일에 설정되고, 서브모듈이 초기화될 때 &quot;.git/config&quot;로 복사돼요.</p>
  </li>
</ul>

## url {#url}

서브모듈의 URL을 가져와요.

```ts
url(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">서브모듈의 URL. URL이 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## workdirId {#workdirId}

현재 작업 디렉터리의 서브모듈에 대한 OID를 가져와요.

이 메서드는 체크아웃된 서브모듈에서 `HEAD`를 조회하는 것에 해당하는 OID를 반환해요. 인덱스에 보류 중인 변경 사항이 있거나 다른 어떤 것이 있더라도, 이 메서드는 그런 상태를 알아차리지 못해요.

```ts
workdirId(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">현재 작업 디렉터리의 서브모듈에 대한 OID</p>
  </li>
</ul>
