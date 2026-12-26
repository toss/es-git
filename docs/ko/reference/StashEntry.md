# StashEntry

## id {#id}

이 스태시 항목의 id (SHA1)를 가져와요.

각 스태시는 커밋 개체로 저장되며, 이 메서드는 커밋 SHA를 반환해요.

```ts
id(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">스태시 커밋의 ID예요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();
const stash = stashList.get(0);
console.log(stash?.id()); // e.g., "a1b2c3d4e5f6..."
```

## index {#index}

이 스태시 항목의 인덱스를 가져와요.

인덱스는 스태시 스택에서 이 스태시의 위치를 나타내며, 0이 가장 최근 스태시예요.

```ts
index(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">이 스태시 항목의 인덱스 (0부터 시작하며, 0이 가장 최근).</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();
const stash = stashList.get(0);
console.log(stash?.index()); // 0
```

## message {#message}

이 스태시 항목의 메시지를 가져와요.

스태시가 생성될 때 연결된 메시지를 반환해요. 사용자 지정 메시지가 제공되지 않은 경우 Git에서 생성한 기본 메시지를 반환해요.

```ts
message(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">스태시 메시지, 또는 사용할 수 없는 경우 null. 올바른 UTF-8이 아닌 바이트는 U+FFFD로 바뀌어요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('./path/to/repo');
const stashList = repo.stashList();
const stash = stashList.get(0);
console.log(stash?.message()); // e.g., "WIP on main: abc1234 fix: typo"
```
