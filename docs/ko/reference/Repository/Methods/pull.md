# pull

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

## 시그니처

```ts
class Repository {
  pull(options?: PullOptions | undefined | null, signal?: AbortSignal | undefined | null): Promise<PullResult>;
}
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
            <p class="param-description">fetch 작업에서 사용할 프록시 설정이에요.</p>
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
            <p class="param-description">생성된 인덱스에 REUC 확장을 기록하지 않을지 여부</p>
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

## 예제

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
