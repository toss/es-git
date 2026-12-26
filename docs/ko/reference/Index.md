# Index

## addAll {#addAll}

작업 디렉터리 내의 파일과 일치하는 인덱스 항목들을 추가 또는 업데이트해요.

스파스 체크아웃 밖의 파일처럼 skip-worktree 비트가 설정된 엔트리는 건너뛰고, 이 엔트리에 대해서는 `onMatch`를 호출하지 않아요. 추가하면 이런 엔트리가 지워지는 파일도 건너뛰어요. 예를 들어 `docs/a.md`가 제외된 상태의 `docs` 파일이에요.

```ts
addAll(pathspecs: string[], options?: IndexAddAllOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">리포지토리의 작업 디렉터리의 파일들과 매칭될 파일 이름 또는 쉘 glob 패턴의 목록이에요. 매칭되는 각 파일은 인덱스에 추가돼요. (기존 항목은 업데이트되거나, 새 항목이 추가)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | IndexAddAllOptions</span>
    <br>
    <p class="param-description">인덱스 항목을 추가하거나 업데이트하는데 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">checkPathspec</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>git add -A</code>와 동일한 동작을 구현하려면 이 옵션을 설정하세요. <code>force</code>를 사용하지 않는 경우, <code>pathspecs</code> 목록에 무시된 파일의 정확한 경로가 포함돼 있다면 에러를 발생시켜요. <code>pathspecs</code>의 각 항목이 디스크상의 파일과 정확히 일치하는 경우, 그 파일이 무시되지 않았거나 이미 <code>index</code>에 있어야 해요. 이 조건을 충족하지 않으면 에러가 반환돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">disablePathspecMatch</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description"><code>pathspecs</code>는 파일 이름이나 셸 와일드카드 패턴으로, 작업 디렉터리에서 일치하는 파일을 찾아 <code>index</code>에 추가해요(기존 항목을 업데이트하거나 새 항목을 추가). <code>disablePathspecMatch</code> 플래그를 설정하면 와일드카드 패턴을 비활성화하고 정확한 경로 일치 방식으로 동작하게 할 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">기본적으로 무시된 파일은 추가되지 않아요(<code>addPath</code>와 다름). 하지만 파일이 이미 <code>index</code>에 추적되고 있다면 무시된 상태라도 업데이트돼요. <code>force</code> 플래그를 설정하면 무시 규칙을 검사하지 않고 강제로 추가할 수 있어요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">콜백 함수를 제공하면, 작업 디렉터리에서 일치하는 각 항목을 <code>index</code>에 추가하거나 업데이트하기 직전에 실행돼요. 아무것도 반환하지 않거나 <code>null</code> 또는 <code>0</code>을 반환하면 해당 항목이 추가되고, <code>&#39;skip&#39;</code> 또는 양수를 반환하면 건너뛰며, <code>&#39;stop&#39;</code>을 반환하면 해당 항목을 처리하지 않고 스캔을 끝내요. 음수를 반환하면 스캔을 중단하고 에러가 발생해요. 어느 경우든 이미 처리한 항목의 변경은 <code>index</code>에 남아요. 그 외의 값을 반환하면 <code>TypeError</code>가 발생해요. 인자의 <code>pathspec</code>에서는 앞의 <code>./</code>와 끝의 슬래시가 빠질 수 있어요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>bare</code> 인덱스 인스턴스인 경우 오류가 발생해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스를 읽은 뒤에 다른 프로세스가 스파스 체크아웃을 바꿨으면 에러를 던져요. 먼저 <code>read(true)</code>를 호출하세요. 저장하지 않은 변경은 버려져요.</p>
  </li>
</ul>

### 예제

`git add *`를 수행:

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const index = repo.index();
index.addAll(['*']);
index.write();
```

## addPath {#addPath}

디스크상의 파일로부터 인덱스 항목을 추가 또는 업데이트해요.

이 메소드는 gitignore 규칙을 무시하고 파일을 인덱스에 추가하도록 강제해요.

현재 이 파일이 병합 충돌의 결과라면, 더 이상 충돌 상태로 표시되지 않고, 충돌에 관한 데이터는 "resolve undo" (REUC) 영역으로 이동돼요.

```ts
addPath(path: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">파일 경로는 리포지토리의 작업 폴더에 상대적이어야 하며 읽을 수 있어야 해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description"><code>bare</code> 인덱스 인스턴스에서는 이 메소드가 실패할 거예요.</p>
  </li>
</ul>

## count {#count}

현재 인덱스에 있는 항목들의 개수를 가져와요.

```ts
count(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">현재 인덱스에 있는 항목들의 개수를 반환해요.</p>
  </li>
</ul>

## entries {#entries}

이 인덱스에 있는 항목들을 순회할 수 있는 iterator를 가져와요.

```ts
entries(): IndexEntries;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">IndexEntries</span>
    <br>
    <p class="param-description">이 인덱스에 있는 항목들을 순회할 수 있는 iterator를 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">시각을 <code>Date</code>로 나타낼 수 없는 항목에서 이터레이터가 <code>InvalidTime</code> 오류를 던져요. 같은 이터레이터를 다시 순회하면 그다음 항목부터 이어져요.</p>
  </li>
</ul>

## getByPath {#getByPath}

경로를 기준으로 인덱스 내의 항목 중 하나를 가져와요.

```ts
getByPath(path: string, stage?: IndexStage | null | undefined): IndexEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">가져올 항목의 경로를 지정해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">stage</span><span class="param-type">null | IndexStage</span>
    <br>
    <p class="param-description">가져올 인덱스 항목의 스테이지를 설정해요.</p>
    <p class="param-description">- <code>Any</code> : 모든 인덱스 스테이지와 일치. <code>getByPath()</code>는 경로의 첫 번째 항목을 반환하고, <code>removePath()</code>는 모두 제거해요.<br>- <code>Normal</code> : 인덱스에 정상적으로 스테이징된 파일.<br>- <code>Ancestor</code> : 충돌 시 조상 측 파일.<br>- <code>Ours</code> : 충돌 시 &quot;우리&quot; 측 파일.<br>- <code>Theirs</code> : 충돌 시 &quot;상대&quot; 측 파일.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | IndexEntry</span>
    <br>
    <p class="param-description">Index entry for the path.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">ctime</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">파일 메타데이터가 마지막으로 바뀐 시각이에요. 인덱스에 기록된 값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">dev</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">장치 번호예요. 32비트까지만 저장해요. es-git은 일반 파일에 0을 기록하고, git은 파일이 있는 장치의 번호를 기록해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">fileSize</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">바이트 단위 크기예요. 32비트까지만 저장해서 4 GiB 이상인 파일은 값이 맞지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flags</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">비트 필드예요. <code>(flags &amp; 0x3000) &gt;&gt; 12</code>는 충돌 스테이지예요. 0은 일반, 1은 공통 조상, 2는 ours, 3은 theirs예요. <code>0x8000</code>은 <code>git update-index --assume-unchanged</code>로 설정돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">flagsExtended</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">비트 필드예요. <code>0x4000</code>은 <code>git update-index --skip-worktree</code>로, <code>0x2000</code>은 <code>git add --intent-to-add</code>로 설정돼요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">gid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 소유자의 그룹 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">id</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">스테이징된 blob의 ID(SHA1)예요. 서브모듈이면 커밋 ID예요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">ino</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">inode 번호예요. 32비트까지만 저장해요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mode</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 종류와 권한이에요. <code>0o100644</code>(파일), <code>0o100755</code>(실행 파일), <code>0o120000</code>(심볼릭 링크), <code>0o160000</code>(서브모듈) 중 하나예요. 다른 권한 비트는 저장하지 않아요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">mtime</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Date</span>
        <br>
        <p class="param-description">파일 내용이 마지막으로 바뀐 시각이에요. 인덱스에 기록된 값이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 인덱스 항목의 경로예요. 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌므로 서로 다른 항목의 <code>path</code>가 같을 수 있어요. 이런 항목은 <code>pathBytes</code>로 구분하세요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">pathBytes</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
        <br>
        <p class="param-description">인덱스에 저장된 그대로의 경로예요. 현재 운영 체제와 관계없이 디렉터리 구분자는 ASCII 슬래시(<code>0x2F</code>)를 사용합니다. 문자열 끝을 나타내는 NUL 문자나 내부에 포함된 NUL 문자는 없으며, 경로 끝에 슬래시가 붙지 않습니다. 대부분의 경우 경로는 유효한 UTF-8이지만, 항상 그렇지는 않습니다. 경로 저장 형식에 대한 자세한 내용은 <a href="https://github.com/git/git/blob/a08a83db2bf27f015bec9a435f6d73e223c21c5e/Documentation/technical/index-format.txt#L107-L124">Git 문서</a>를 참고하세요. 또한, <code>libgit2</code>는 해당 문서에서 설명하는 접두사 압축(prefix compression)을 자동으로 처리합니다.</p>
      </li>
      <li class="param-li">
        <span class="param-name">uid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">파일 소유자의 사용자 ID예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">항목의 시각을 <code>Date</code>로 나타낼 수 없으면 <code>InvalidTime</code> 오류가 발생해요.</p>
  </li>
</ul>

## hasConflicts {#hasConflicts}

이 인덱스에 충돌이 있는지 확인해요.

```ts
hasConflicts(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">충돌이 포함되어 있으면 <code>true</code>, 그렇지 않으면 <code>false</code>를 반환해요.</p>
  </li>
</ul>

## isEmpty {#isEmpty}

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">인덱스에 항목이 하나도 없으면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## path {#path}

디스크상의 인덱스 파일 전체 경로를 가져와요.

```ts
path(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">만약 인메모리 인덱스라면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## read {#read}

하드 디스크에서 읽어 메모리 내에 존재하는 인덱스 개체의 내용을 업데이트해요.

```ts
read(force?: boolean | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">force</span><span class="param-type">null | boolean</span>
    <br>
    <p class="param-description">만약 <code>true</code>로 설정되면, 메모리상의 변경 사항을 모두 버리고 항상 디스크상의 인덱스 데이터를 다시 로드하는 강제 읽기를 수행해요. 디스크상에 version 데이터가 없으면 인덱스는 초기화돼요. <code>false</code>면, 마지막 로드 이후에 디스크상의 데이터가 변경되었을 경우에만 인덱스 데이터를 재로딩하는 소프트 읽기를 수행해요. 메모리상의 순수 데이터는 그대로 유지돼요. 주의할 점은, 디스크에 변경 사항이 있을 경우 메모리상의 기록되지 않은 변경 사항은 버려진다는 거예요.</p>
  </li>
</ul>

## removeAll {#removeAll}

일치하는 모든 인덱스 항목들을 제거해요.

스파스 체크아웃 밖의 파일처럼 skip-worktree 비트가 설정된 엔트리는 건너뛰고, 이 엔트리에 대해서는 `onMatch`를 호출하지 않아요.

```ts
removeAll(pathspecs: string[], options?: IndexRemoveAllOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">pathspecs</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string[]</span>
    <br>
    <p class="param-description">리포지토리의 작업 디렉터리의 파일들과 매칭될 파일 이름 또는 쉘 glob 패턴의 목록이에요. 매칭되는 각 파일은 인덱스에 추가돼요. (기존 항목은 업데이트되거나, 새 항목이 추가)</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | IndexRemoveAllOptions</span>
    <br>
    <p class="param-description">인덱스 항목을 제거할 때 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">onMatch</span><span class="param-type">(args: IndexOnMatchCallbackArgs) =&gt; number | &#39;skip&#39; | &#39;stop&#39; | null | void</span>
        <br>
        <p class="param-description">콜백 함수를 제공하면, <code>index</code>에서 일치하는 각 항목을 제거하기 직전에 실행돼요. 아무것도 반환하지 않거나 <code>null</code> 또는 <code>0</code>을 반환하면 해당 항목이 제거되고, <code>&#39;skip&#39;</code> 또는 양수를 반환하면 건너뛰며, <code>&#39;stop&#39;</code>을 반환하면 해당 항목을 처리하지 않고 스캔을 끝내요. 음수를 반환하면 스캔을 중단하고 에러가 발생해요. 어느 경우든 이미 처리한 항목의 변경은 <code>index</code>에 남아요. 그 외의 값을 반환하면 <code>TypeError</code>가 발생해요. 인자의 <code>pathspec</code>에서는 앞의 <code>./</code>와 끝의 슬래시가 빠질 수 있어요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스를 읽은 뒤에 다른 프로세스가 스파스 체크아웃을 바꿨으면 에러를 던져요. 먼저 <code>read(true)</code>를 호출하세요. 저장하지 않은 변경은 버려져요.</p>
  </li>
</ul>

## removePath {#removePath}

디스크상의 파일에 해당하는 인덱스 항목을 제거해요.

만약 이 파일이 현재 병합 충돌의 결과라면, 더 이상 충돌 상태로 표시되지 않아요. 충돌에 관한 데이터는 "resolve undo" (REUC) 섹션으로 이동돼요.

```ts
removePath(path: string, options?: IndexRemoveOptions | null | undefined): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">파일 경로는 리포지토리의 작업 폴더에 상대적이어야 하며 읽을 수 있어야 해요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | IndexRemoveOptions</span>
    <br>
    <p class="param-description">인덱스 항목을 제거할 때 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">stage</span><span class="param-type">IndexStage</span>
        <br>
        <p class="param-description">- <code>Any</code> : 모든 인덱스 스테이지와 일치. <code>getByPath()</code>는 경로의 첫 번째 항목을 반환하고, <code>removePath()</code>는 모두 제거해요.<br>- <code>Normal</code> : 인덱스에 정상적으로 스테이징된 파일.<br>- <code>Ancestor</code> : 충돌 시 조상 측 파일.<br>- <code>Ours</code> : 충돌 시 &quot;우리&quot; 측 파일.<br>- <code>Theirs</code> : 충돌 시 &quot;상대&quot; 측 파일.</p>
      </li>
    </ul>
  </li>
</ul>

## setVersion {#setVersion}

디스크에 기록된 인덱스 버전을 설정해요.

```ts
setVersion(version: number): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">version</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">유효한 값은 2, 3 또는 4예요. 만약 2가 주어지면, 인덱스를 정확하게 표현하기 위해 필요한 경우 git_index_write가 버전 3의 인덱스를 기록할 수도 있어요.</p>
  </li>
</ul>

## updateAll {#updateAll}

작업 디렉터리와 일치하도록 모든 인덱스 항목들을 업데이트해요.

기존의 인덱스 항목들을 스캔하여 작업 디렉터리와 동기화하고, 해당 작업 디렉터리 파일이 더 이상 존재하지 않으면 삭제하며, 그렇지 않으면 정보를 업데이트해요 (필요한 경우 파일의 최신 버전을 ODB에 추가하는 것도 포함돼요).

스파스 체크아웃 밖의 파일처럼 skip-worktree 비트가 설정된 엔트리는 건너뛰고, 이 엔트리에 대해서는 `onMatch`를 호출하지 않아요.

```ts
updateAll(pathspecs: string[], options?: IndexUpdateAllOptions | null | undefined): void;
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
        <p class="param-description">콜백 함수를 제공하면, <code>index</code>에서 일치하는 각 항목을 업데이트하기 직전에(작업 디렉터리 상태에 따라 갱신하거나 제거해요) 실행돼요. 아무것도 반환하지 않거나 <code>null</code> 또는 <code>0</code>을 반환하면 해당 항목이 업데이트되고, <code>&#39;skip&#39;</code> 또는 양수를 반환하면 건너뛰며, <code>&#39;stop&#39;</code>을 반환하면 해당 항목을 처리하지 않고 스캔을 끝내요. 음수를 반환하면 스캔을 중단하고 에러가 발생해요. 어느 경우든 이미 처리한 항목의 변경은 <code>index</code>에 남아요. 그 외의 값을 반환하면 <code>TypeError</code>가 발생해요. 인자의 <code>pathspec</code>에서는 앞의 <code>./</code>와 끝의 슬래시가 빠질 수 있어요.</p>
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

## version {#version}

디스크에 기록된 인데스 버전을 가져와요.

```ts
version(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">유효한 반환 값은 2, 3 또는 4예요. 만약 3이 반환된다면, 확장 데이터가 필요 없을 경우 버전 2의 인덱스가 기록될 수도 있어요.</p>
  </li>
</ul>

## write {#write}

메모리 내의 기존 인덱스 개체를 원자적 파일 잠금을 사용하여 디스크에 다시 기록해요.

```ts
write(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스를 읽은 뒤에 다른 프로세스가 스파스 체크아웃을 바꿨으면, 그 변경을 되돌리지 않도록 에러를 던져요. 먼저 <code>read(true)</code>를 호출하세요. 저장하지 않은 변경은 버려져요.</p>
  </li>
</ul>

## writeTree {#writeTree}

인덱스를 트리 형태로 기록해요.

이 메소드는 인덱스를 검색하여 현재 상태를 디스크에 기록해요; 인덱스에 저장된 각 서브트리에 대해 재귀적으로 트리 개체를 생성하지만, 최종적으로는 루트 트리의 OID만 반환해요. 이 OID는 예를 들어 커밋을 생성할 때 사용될 수 있어요.

인덱스 인스턴스는 bare이면 안 되며, 기존 리포지토리와 연결되어 있어야 해요. `mergeTrees()`나 `mergeCommits()`의 결과 같은 메모리 내 인덱스에는 `writeTreeTo()`를 사용하세요.

인덱스에는 충돌 상태인 파일이 없어야 해요.

```ts
writeTree(): string;
```

## writeTreeTo {#writeTreeTo}

인덱스를 지정한 리포지토리에 트리로 기록해요.

트리 개체를 `repo`에 기록한다는 점을 빼면 `writeTree()`와 같아요. 인덱스가 리포지토리와 연결되어 있지 않아도 되므로, `mergeTrees()`나 `mergeCommits()`의 결과 같은 메모리 내 인덱스에도 사용할 수 있어요.

인덱스에는 충돌 상태인 파일이 없어야 해요.

```ts
writeTreeTo(repo: Repository): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">repo</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Repository</span>
    <br>
    <p class="param-description">트리 개체를 기록할 리포지토리</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">루트 트리의 개체 ID(SHA1)</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스에 충돌이 있으면 오류를 발생시켜요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const ours = repo.getCommit(repo.revparseSingle('main'));
const theirs = repo.getCommit(repo.revparseSingle('feature'));

const index = repo.mergeCommits(ours, theirs);
if (!index.hasConflicts()) {
  const tree = repo.getTree(index.writeTreeTo(repo));
}
```
