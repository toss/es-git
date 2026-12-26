# statuses

파일 상태 정보를 수집하고 반환된 구조체를 채워요.

상태를 필터링하기 위해 옵션에 pathspec이 주어진 경우, 이름 변경 감지(활성화한 경우)의 결과가 정확하지 않을 수 있다는 점에 주의해요. 이름 변경 감지를 올바르게 수행하려면 모든 파일을 고려할 수 있도록 pathspec 없이 호출해야 해요.

작업 디렉터리에 없는 skip-worktree 비트가 설정된 파일(스파스 체크아웃 밖의 파일 등)은 git처럼 삭제됐다고 보고하지 않아요.

## 시그니처

```ts
class Repository {
  statuses(options?: StatusOptions | null): Statuses;
}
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

## 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const statuses = repo.statuses({ includeIgnored: false, renamesHeadToIndex: true });
for (const entry of statuses.iter()) {
  console.log(entry.path(), entry.status());
}
```
