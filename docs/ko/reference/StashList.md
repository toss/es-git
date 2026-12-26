# StashList

## get {#get}

지정된 인덱스에 있는 스태시 항목을 이 목록에서 가져와요.

```ts
get(index: number): StashEntry | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">가져올 스태시 항목의 인덱스 (0부터 시작하며, 0이 가장 최근 항목).</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashEntry | null</span>
    <br>
    <p class="param-description">지정된 인덱스에 있는 이 목록의 스태시 항목, 또는 인덱스가 범위를 벗어난 경우 <code>null</code>.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

// 가장 최근 스태시 가져오기
const stash = stashList.get(0);
if (stash) {
  console.log(stash.message());
}
```

## isEmpty {#isEmpty}

스태시 목록이 비어 있는지 확인해요.

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">이 리포지토리에 스태시 항목이 없으면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

if (stashList.isEmpty()) {
  console.log('No stashes found');
} else {
  console.log(`Found ${stashList.len()} stashes`);
}
```

## iter {#iter}

이 목록의 스태시 항목에 대한 이터레이터를 반환해요.

이터레이터는 가장 최근 항목(인덱스 0)부터 가장 오래된 항목 순으로 스태시 항목을 생성해요.

```ts
iter(): StashListIter;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">StashListIter</span>
    <br>
    <p class="param-description">StashEntry 객체를 생성하는 이터레이터.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();

// 스태시 목록 순회
for (const stash of stashList.iter()) {
  console.log(`${stash.index()}: ${stash.message()}`);
}
```

## len {#len}

이 목록에서 스태시 항목의 수를 가져와요.

```ts
len(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">리포지토리에 스태시가 없으면 0을 반환해요.</p>
  </li>
</ul>
