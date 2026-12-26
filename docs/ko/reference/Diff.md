# Diff

## diffFlagsContains {#diffFlagsContains}

diff 플래그가 특정 플래그를 포함하는지 확인해요.

```ts
function diffFlagsContains(source: number, target: number): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">source</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">소스 플래그.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">target</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">대상 플래그.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">소스 플래그가 대상 플래그를 포함한다면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';

const delta: DiffDelta;
console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
```

## deltas {#deltas}

```ts
deltas(): Deltas;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Deltas</span>
    <br>
    <p class="param-description">이 diff 내에 포함된 delta들을 순회할 수 있는 iterator를 반환해요.</p>
  </li>
</ul>

## findSimilar {#findSimilar}

diff 파일 내에서 파일 리네임, 복사 등을 반영하도록 변환해요.

이 메서드는 diff 파일 내 기존 항목들을 파일 리네임이나 복사처럼 보이는 항목들로 교체해요. 요청에 따라, 변경량이 임계치보다 큰 수정 파일은 추가/삭제 쌍으로 분리할 수도 있어요.

```ts
findSimilar(options?: DiffFindOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DiffFindOptions</span>
    <br>
    <p class="param-description">diff를 찾기 위한 옵션들을 지정해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">all</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 탐색 기능을 활성화해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">크게 수정된 항목들을 실제로 삭제/추가 쌍으로 분리해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewritesForRenamesOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">리네임에 기여하는 경우에만 수정 분할을 수행해요. 보통 <code>breakRewrites</code>와 <code>rewrites</code> 기능은 수정된 파일의 자기 유사도를 측정하여 큰 변경이 있을 경우 삭제/추가 쌍으로 분리한 후, 해당 쌍의 항목들을 리네임 혹은 복사 후보로 검토해요. 만약 이 플래그를 함께 사용했을 때 분리된 쌍이 실제 리네임이나 복사로 사용되지 않으면, 수정 기록이 분리되지 않은 일반 수정 항목으로 복원돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">breakRewriteThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">수정 분할 기준 유사도 (기본값: 60)</p>
      </li>
      <li class="param-li">
        <span class="param-name">copies</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">복사 여부를 탐색해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">copiesFromUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">변경되지 않은 항목을 복사 원본으로 사용할지 결정해요. 이 기능을 제대로 사용하려면 초기 diff 생성 시 <code>includeUnmodified</code> 옵션을 사용해야 해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">copyThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 복사로 인식할 기준 유사도 (기본값: 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">dontIgnoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 데이터를 포함하여 유사도를 측정해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">exactMatchOnly</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">SHA 비교만으로 유사도를 측정해요. 빠르고 간단해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">forUntracked</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">작업 디렉토리의 추적되지 않은 항목들에 대해 리네임/복사를 탐색해요. 이를 올바르게 사용하려면 초기 diff 생성 시 <code>includeUntracked</code> 옵션을 함께 사용해야 해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreLeadingWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">앞쪽 공백을 무시하며 유사도를 측정해요(기본값).</p>
      </li>
      <li class="param-li">
        <span class="param-name">ignoreWhitespace</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">모든 공백을 무시하며 유사도를 측정해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">removeUnmodified</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">findSimilar 실행 후 변경되지 않은 델타들을 제거해요. <code>copiesFromUnmodified</code>를 사용하여 <code>--find-copies-harder</code>와 유사한 동작을 하려면, 초기 diff 생성 시 <code>includeUnmodified</code> 옵션을 사용해야 해요. 만약 최종 결과에서 변경되지 않은 항목들을 제외하고 싶다면 이 플래그를 활성화하세요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameFromRewriteThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">정 항목이 리네임 원본이 되기 위한 유사도 기준 (기본값: 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameLimit</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 당 탐색할 최대 리네임 원본 후보 수 (git-diff의 <code>-l</code> 옵션이나 <code>diff.renameLimit</code> 설정과 유사하며 기본값은 200입니다.)</p>
      </li>
      <li class="param-li">
        <span class="param-name">renames</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">리네임을 탐색해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renamesFromRewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">수정된 항목의 옛날 쪽을 리네임 후보로 고려해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">renameThreshold</span><span class="param-type">number</span>
        <br>
        <p class="param-description">파일 리네임으로 고려할 유사도 기준 (기본값: 50)</p>
      </li>
      <li class="param-li">
        <span class="param-name">rewrites</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">중요한 수정 사항을 표시하여 분리해요.</p>
      </li>
    </ul>
  </li>
</ul>

## isSortedIcase {#isSortedIcase}

Delta들이 대소문자 구분 또는 무시하여 정렬되었는지 확인해요.

```ts
isSortedIcase(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">대소문자 구분 또는 무시하여 정렬되었다면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## merge {#merge}

하나의 diff를 다른 diff에 병합해요.

이 메소드는 "from" 리스트의 항목들을 "self" 리스트에 병합해, 두 리스트 중 어느 한쪽에 나타나는 모든 항목들이 포함된 결과 diff를 만들어요.
만약 항목이 두 리스트 모두에 존재한다면, 해당 항목은 "onto" 리스트의 구버전과 "from" 리스트의 신버전이 병합된 것처럼 나타나요
(단, 해당 항목에 중간에 대기 중인 DELETE가 있으면 삭제된 것으로 표시돼요).

```ts
merge(diff: Diff): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">diff</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Diff</span>
    <br>
    <p class="param-description">병합할 다른 Diff예요.</p>
  </li>
</ul>

## print {#print}

포맷된 텍스트 출력을 생성하며 diff를 순회해요.

출력은 `git diff`를 따릅니다. `Patch`와 `PatchId` 포맷에서는 각 본문 줄 앞에 origin이 붙어요. 추가 줄은 `+`, 삭제 줄은 `-`, 컨텍스트 줄은 공백 한 칸이에요. 파일 헤더, hunk 헤더(`@@ ... @@`), binary 안내, `\ No newline at end of file` 마커는 그대로 출력돼요.

Latin-1이나 Shift-JIS 파일의 내용처럼 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌어요. 빠지는 줄은 없지만 원래 바이트는 사라지기 때문에, 이런 패치는 적용되지 않을 수 있어요.

```ts
print(options?: DiffPrintOptions | null | undefined): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | DiffPrintOptions</span>
    <br>
    <p class="param-description">출력에 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">format</span><span class="param-type">DiffFormat</span>
        <br>
        <p class="param-description">출력 포맷을 지정해요.<br>- <code>Patch</code>: 전체 <code>git diff</code> (기본)<br>- <code>PatchHeader</code> : 패치의 헤더만 출력<br>- <code>Raw</code> : <code>git diff --raw</code>와 동일하게 패치의 헤더 출력<br>- <code>NameOnly</code> : <code>git diff --name-only</code>와 동일한 출력<br>- <code>NameStatus</code> : <code>git diff --name-status</code>와 동일한 출력<br>- <code>PatchId</code> : <code>git patch-id</code>에서 사용하는 <code>git diff</code> 출력</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">포맷팅된 출력 값을 반환해요. 기본 <code>Patch</code> 포맷이면 <code>git diff</code>와 같은 unified patch예요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">diff를 생성할 수 없으면 에러를 발생시켜요. 예를 들어 diff를 만든 뒤에 파일이 바뀌거나 삭제된 경우예요.</p>
  </li>
</ul>

### 예제

```ts
const diff = repo.diffIndexToWorkdir();
console.log(diff.print());
// diff --git a/A b/A
// index f70f10e..784f93d 100644
// --- a/A
// +++ b/A
// @@ -1 +1 @@
// -A
// +A modified
```

## stats {#stats}

모든 패치에 대한 diff 통계 정보를 집계해요.

```ts
stats(): DiffStats;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffStats</span>
    <br>
    <p class="param-description">모든 패치에 대한 diff 통계를 반환해요.</p>
  </li>
</ul>
