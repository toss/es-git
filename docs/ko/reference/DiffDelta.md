# DiffDelta

## flags {#flags}

```ts
flags(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Delta에 설정된 플래그들을 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { DiffDelta, DiffFlags, diffFlagsContains } from 'es-git';

const delta: DiffDelta;
console.assert(diffFlagsContains(delta.flags(), DiffFlags.Binary | DiffFlags.ValidId));
```

## newFile {#newFile}

Diff에서 "to" 쪽을 나타내는 파일을 반환해요.

어느 쪽을 의미하는지는 diff를 생성하는 데 사용된 함수에 따라 달라지며, 해당 함수 자체의 문서에서 설명돼 있어요.

```ts
newFile(): DiffFile;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffFile</span>
    <br>
    <p class="param-description">Diff에서 &quot;to&quot; 쪽을 나타내는 파일을 반환해요.</p>
  </li>
</ul>

## numFiles {#numFiles}

이 Delta에 포함된 파일의 수를 반환해요.

```ts
numFiles(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Detla에 포함된 파일의 수를 반환해요.</p>
  </li>
</ul>

## oldFile {#oldFile}

Diff에서 "from" 쪽을 나타내는 파일을 반환해요.

어느 쪽을 의미하는지는 diff를 생성하는 데 사용된 함수에 따라 달라지며, 해당 함수 자체의 문서에서 설명돼 있어요.

```ts
oldFile(): DiffFile;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DiffFile</span>
    <br>
    <p class="param-description">Diff에서 &quot;from&quot; 쪽을 나타내는 파일을 반환해요.</p>
  </li>
</ul>

## status {#status}

이 항목의 상태를 반환해요.

```ts
status(): DeltaType;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">DeltaType</span>
    <br>
    <p class="param-description">엔트리의 상태를 반환해요.</p>
    <p class="param-description">- <code>Unmodified</code> : 변화 없음.<br>- <code>Added</code> : 새로 추가됨.<br>- <code>Deleted</code> : 제거됨.<br>- <code>Modified</code> : 변경됨.<br>- <code>Renamed</code> : 이름이 변경됨.<br>- <code>Copied</code> : 이전 엔트리로부터 복사됨.<br>- <code>Ignored</code> : 작업 디렉터리에서 무시됨.<br>- <code>Untracked</code> : 작업 디렉터리에서 추적되지 않음.<br>- <code>Typechange</code> : 타입 변경됨.<br>- <code>Unreadable</code> : 읽을 수 없음.<br>- <code>Conflicted</code> : Index에서 컨플릭 상태</p>
  </li>
</ul>
