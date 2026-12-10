# pull

`git pull`처럼 리모트에서 브랜치를 가져와서 현재 브랜치에 반영해요.

리모트와 브랜치는 현재 브랜치의 업스트림(`branch.<name>.remote`, `branch.<name>.merge`)을 기본값으로 사용해요.
반영 방식은 git 설정(`pull.ff`, `branch.<name>.rebase`, `pull.rebase`)을 따르고, 아무것도 설정되어 있지 않으면
fast-forward만 허용해요.

fast-forward는 로컬 변경사항을 덮어쓰지 않아요. 체크아웃이 변경사항을 덮어써야 한다면 브랜치를 옮기기 전에 에러를 던져요.
머지가 충돌하면 `MERGE_HEAD`와 인덱스의 충돌을 그대로 남겨요. 리베이스가 충돌하면 리베이스를 진행 중인 상태로 남겨서
`openRebase()`로 이어가거나 중단할 수 있어요. 리베이스는 작업 트리와 인덱스가 깨끗해야 하고, 로컬 커밋만 다시 적용해요.
리모트 추적 브랜치의 reflog로 분기 지점(fork point)을 계산하기 때문에, 업스트림이 다시 쓰거나 버린 커밋은 다시 적용하지 않아요.

작업은 리포지토리를 따로 연 워커 스레드에서 실행돼요. 반환된 Promise가 끝나기 전에는 JavaScript에서 이 리포지토리를 사용하지 마세요.
Promise가 끝나면 이 `Repository`의 인덱스를 다시 읽어요.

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
        <span class="param-name">fetch</span><span class="param-type">FetchOptions</span>
        <br>
        <p class="param-description">fetch에 사용할 옵션이에요. (인증 정보, 프록시, depth, 콜백 등)</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">callbacks</span><span class="param-type">RemoteCallbacks</span>
            <br>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">packProgress</span><span class="param-type">(stage: PackBuilderStage, current: number, total: number) =&gt; void</span>
                <br>
                <p class="param-description">팩 빌드 중 진행 정보를 전달하기 위해 호출할 함수예요. 이 함수는 팩 빌드 작업과 인라인으로 호출되므로 성능에 영향을 줄 수 있어요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushNegotiation</span><span class="param-type">(update: PushUpdate[]) =&gt; void</span>
                <br>
                <p class="param-description">협상 단계와 업로드 사이에 한 번 호출되는 콜백이에요. 콜백의 인수는 대상에 명령으로 전송될 업데이트를 포함하는 슬라이스예요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushTransferProgress</span><span class="param-type">(current: number, total: number, bytes: number) =&gt; void</span>
                <br>
                <p class="param-description">push 전송 진행 상황을 모니터링하는 콜백.</p>
              </li>
              <li class="param-li">
                <span class="param-name">pushUpdateReference</span><span class="param-type">(refname: string, status: string | null) =&gt; void</span>
                <br>
                <p class="param-description">push 시 업데이트된 각 참조에 대해 호출되는 콜백을 설정해요. 콜백의 첫 번째 인수는 참조 이름이고, 두 번째는 서버에서 보낸 상태 메시지예요. 상태가 <code>null</code>이 아니면 push가 거부된 것이에요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">sidebandProgress</span><span class="param-type">(data: Uint8Array) =&gt; void</span>
                <br>
                <p class="param-description">리모트의 텍스트 진행 정보예요. progress 사이드 밴드를 통해 전송된 텍스트가 이 함수로 전달돼요 (이것은 &#39;counting objects&#39; 출력이에요).</p>
              </li>
              <li class="param-li">
                <span class="param-name">transferProgress</span><span class="param-type">(data: RemoteTransferProgress) =&gt; void</span>
                <br>
                <p class="param-description">fetch 중 전송 진행 상황과 함께 호출돼요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">updateTips</span><span class="param-type">(refname: string, oldId: string, newId: string) =&gt; void</span>
                <br>
                <p class="param-description">참조가 로컬에서 업데이트될 때마다 해당 정보와 함께 콜백이 호출돼요.</p>
              </li>
            </ul>
          </li>
          <li class="param-li">
            <span class="param-name">credential</span><span class="param-type">Credential</span>
            <br>
            <p class="param-description">libgit2에서 git 자격 증명을 나타내는 인터페이스</p>
          </li>
          <li class="param-li">
            <span class="param-name">customHeaders</span><span class="param-type">string[]</span>
            <br>
            <p class="param-description">이 fetch 작업에 추가 헤더 설정</p>
          </li>
          <li class="param-li">
            <span class="param-name">depth</span><span class="param-type">number</span>
            <br>
            <p class="param-description">fetch 깊이 설정. 0 이하 값은 모든 항목을 가져오라는 의미로 해석돼요(사실상 깊이 제한을 선언하지 않은 것과 같아요).</p>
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
            <span class="param-name">filFavor</span><span class="param-type">FileFavor</span>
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
        <span class="param-name">signature</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">머지 커밋, 또는 리베이스된 커밋의 커미터에 사용할 서명이에요. 기본값은 리포지토리의 기본 서명(<code>user.name</code> / <code>user.email</code>)이에요.</p>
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
            <span class="param-name">timeOptions</span><span class="param-type">SignatureTimeOptions</span>
            <br>
            <ul class="param-ul">
              <li class="param-li">
                <span class="param-name">offset</span><span class="param-type">number</span>
                <br>
                <p class="param-description">시간대 오프셋(분 단위)이에요.</p>
              </li>
              <li class="param-li">
                <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
                <br>
                <p class="param-description">에포크 기준, 초 단위 시간</p>
              </li>
            </ul>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">strategy</span><span class="param-type">PullStrategy</span>
        <br>
        <p class="param-description">로컬 브랜치에 가져온 브랜치를 반영하는 방식이에요. 생략하면 git과 같은 우선순위로 git 설정을 따라요. <code>pull.ff=only</code>, <code>branch.&lt;name&gt;.rebase</code>, <code>pull.rebase</code>, <code>pull.ff</code> 순서예요. 아무것도 설정되어 있지 않으면 fast-forward만 허용하고, 브랜치가 갈라졌으면 에러를 던져요.</p>
        <p class="param-description"><code>pull()</code>이 로컬 브랜치에 가져온 브랜치를 반영하는 방식이에요.<br><br>- <code>ffOnly</code>: fast-forward만 해요. 브랜치가 갈라졌으면 에러를 던져요.<br>- <code>merge</code>: 가능하면 fast-forward하고, 아니면 머지 커밋을 만들어요. git 설정에 <code>pull.ff=false</code>가 있으면 fast-forward가 가능해도 머지 커밋을 만들어요.<br>- <code>rebase</code>: 가능하면 fast-forward하고, 아니면 가져온 브랜치 위에 로컬 커밋을 다시 적용해요.</p>
      </li>
    </ul>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">signal</span><span class="param-type">AbortSignal | null</span>
    <br>
    <p class="param-description">중단 신호예요. 아직 시작하지 않은 pull만 취소할 수 있고, 작업이 시작되면 끝까지 진행해요.</p>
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
    <p class="param-description">다음 경우에는 로컬 브랜치를 바꾸지 않고 에러를 던져요. bare 리포지토리인 경우, 다른 작업(머지, 리베이스 등)이 진행 중인 경우, 인덱스에 충돌이 있는 경우,<br>HEAD가 분리되어 있는데 <code>remote</code>나 <code>branch</code>가 없는 경우, 현재 브랜치에 업스트림이 없는 경우, <code>branch</code>가 올바른 브랜치 이름이 아닌 경우,<br><code>mergeOptions.failOnConflict</code>가 <code>true</code>인 경우, <code>pull.rebase</code>가 <code>merges</code>나 <code>interactive</code>인 경우, fetch에 실패한 경우,<br><code>ffOnly</code> 방식에서 브랜치가 갈라진 경우, 커밋하지 않은 변경사항이 있는데 리베이스하려는 경우, fast-forward가 로컬 변경사항을 덮어써야 하는 경우,<br>서명이 필요한데 설정된 서명이 없는 경우예요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">무언가 바뀐 뒤 이후 단계에서 실패하면 에러를 던지지만 되돌리지는 않아요. 무엇이 남았는지는 에러 메시지에 적혀 있어요.<br>에러로 멈춘 리베이스는 진행 중인 상태로 남고, 머지 커밋을 만들지 못한 머지는 <code>MERGE_HEAD</code>와 머지된 인덱스를 남겨요.</p>
  </li>
</ul>

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('/path/to/repo');

// git 설정에 따라 현재 브랜치의 업스트림을 pull 해요.
const result = await repo.pull();
console.log(result.status); // "fastForward"

// "origin"의 "main"을 리베이스로 pull 해요.
const rebased = await repo.pull({ remote: 'origin', branch: 'main', strategy: 'rebase' });
if (rebased.status === 'conflict') {
  // 충돌을 해결한 뒤 리베이스를 이어가거나 중단해요.
  const rebase = repo.openRebase();
  rebase.abort();
}
```
