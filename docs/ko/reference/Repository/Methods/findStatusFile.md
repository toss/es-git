# findStatusFile

단일 파일의 파일 상태를 가져와요.

이 메서드는 지정한 파일명의 상태를 가져오려고 시도해요. 해당 이름과 일치하는 파일이 없으면 (HEAD, 인덱스 또는 작업 디렉토리에서) `null`을 반환해요.

이름이 여러 파일과 일치하는 경우 (예: 경로가 디렉토리를 가리키거나, 대소문자를 구분하지 않는 파일 시스템에서 실행 중이고 HEAD에 경로와 일치하는 두 개의 항목이 있는 경우), 올바른 결과를 제공할 수 없기 때문에 `Ambiguous` 에러를 던져요.

이 메서드는 어떤 종류의 이름 변경 감지도 수행하지 않아요. 이름 변경은 대상 집합이 필요하고 경로 필터링 때문에 이름 변경을 올바르게 확인할 충분한 정보가 없어요. 이름 변경 감지와 함께 파일 상태를 확인하려면 전체 `statuses`를 수행하고 관심 있는 경로를 스캔하는 수밖에 없어요.

작업 디렉터리에 없는 skip-worktree 비트가 설정된 파일(스파스 체크아웃 밖의 파일 등)은 git처럼 삭제됐다고 보고하지 않아요.

## 시그니처

```ts
class Repository {
  findStatusFile(path: string): Status | null;
}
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