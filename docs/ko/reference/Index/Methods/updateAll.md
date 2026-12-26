# updateAll

작업 디렉터리와 일치하도록 모든 인덱스 항목들을 업데이트해요.

기존의 인덱스 항목들을 스캔하여 작업 디렉터리와 동기화하고, 해당 작업 디렉터리 파일이 더 이상 존재하지 않으면 삭제하며, 그렇지 않으면 정보를 업데이트해요 (필요한 경우 파일의 최신 버전을 ODB에 추가하는 것도 포함돼요).

스파스 체크아웃 밖의 파일처럼 skip-worktree 비트가 설정된 엔트리는 건너뛰고, 이 엔트리에 대해서는 `onMatch`를 호출하지 않아요.

## 시그니처

```ts
class Index {
  updateAll(pathspecs: string[], options?: IndexUpdateAllOptions | null | undefined): void;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">리포지토리의 작업 디렉터리의 파일들과 매칭될 파일 이름 또는 쉘 glob 패턴의 목록이에요. 매칭되는 각 파일은 인덱스에 추가돼요. (기존 항목은 업데이트되거나, 새 항목이 추가)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | IndexUpdateAllOptions</span>
    <br>
    <p class="param-description">인덱스 항목을 업데이트하는데 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">콜백 함수를 제공하면, <code>index</code>에서 일치하는 각 항목을 업데이트하기 직전에(작업 디렉터리 상태에 따라 갱신하거나 제거해요) 실행돼요. 아무것도 반환하지 않거나 <code>null</code> 또는 <code>0</code>을 반환하면 해당 항목이 업데이트되고, <code>&#39;skip&#39;</code> 또는 양수를 반환하면 건너뛰며, <code>&#39;stop&#39;</code>을 반환하면 해당 항목을 처리하지 않고 스캔을 끝내요. 음수를 반환하면 스캔을 중단하고 에러가 발생해요. 어느 경우든 이미 처리한 항목의 변경은 <code>index</code>에 남아요. 그 외의 값을 반환하면 <code>TypeError</code>가 발생해요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>bare</code> 인덱스 인스턴스에서는 오류를 발생시켜요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스를 읽은 뒤에 다른 프로세스가 스파스 체크아웃을 바꿨으면 에러를 던져요. 먼저 <code>read(true)</code>를 호출하세요. 저장하지 않은 변경은 버려져요.</p>
  </li>
</ul>
