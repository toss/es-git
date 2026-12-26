# StatusEntry

## headToIndex {#headToIndex}

`HEAD`의 파일과 인덱스의 파일 간의 차이점에 대한 자세한 정보에 접근해요.

```ts
headToIndex(): DiffDelta | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffDelta | null</span>
    <br>
    <p class="param-description"><code>HEAD</code>의 파일과 인덱스의 파일 간의 차이점.</p>
  </li>
</ul>

## indexToWorkdir {#indexToWorkdir}

인덱스의 파일과 작업 디렉터리의 파일 간의 차이점에 대한 자세한 정보에 액세스해요.

```ts
indexToWorkdir(): DiffDelta | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffDelta | null</span>
    <br>
    <p class="param-description">인덱스의 파일과 작업 디렉터리의 파일 간의 차이점.</p>
  </li>
</ul>

## path {#path}

이 항목의 경로 이름을 문자열로 접근해요.

```ts
path(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">이 항목의 경로.</p>
  </li>
</ul>

## status {#status}

이 파일의 상태에 액세스해요.

```ts
status(): Status;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Status</span>
    <br>
    <p class="param-description">이 항목의 상태 데이터.</p>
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
