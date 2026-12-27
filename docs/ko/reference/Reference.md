# Reference

## isValidReferenceName {#isValidReferenceName}

레퍼런스 이름이 올바른 형식인지 확인해요.

검사는 `normalizeReferenceName` 함수에서 `ReferenceFormat.AllowOnelevel` 옵션을 사용한 것과 동일하게 수행돼요.  
다만, 이 함수는 레퍼런스 이름을 정규화(normalization)하지 않아요.

```ts
function isValidReferenceName(refname: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">유효한 레퍼런스 이름인지 확인할 문자열이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      레퍼런스 이름이 올바르면 <code>true</code>를 반환해요.
    </p>
  </li>
</ul>

### 예제

```ts
import { isValidReferenceName } from 'es-git';

console.assert(isValidReferenceName("HEAD"));
console.assert(isValidReferenceName("refs/heads/main"));

// But:
console.assert(!isValidReferenceName("main"));
console.assert(!isValidReferenceName("refs/heads/*"));
console.assert(!isValidReferenceName("foo//bar"));
```

## normalizeReferenceName {#normalizeReferenceName}

레퍼런스 이름을 정규화하고 유효성을 검사해요.

이 함수는 레퍼런스 이름에서 인접한 슬래시(`/`)가 여러 개 연속되면 하나의 슬래시로 변환해요.  
또한, 다음 규칙에 따라 이름의 유효성을 검사해요.

1. `ReferenceFormat.AllowOnelevel`이 주어진 경우
   - 이름에는 대문자와 밑줄(`_`)만 포함될 수 있어요.
   - 반드시 문자로 시작하고 문자로 끝나야 해요. (예: `"HEAD"`, `"ORIG_HEAD"`)

2. `ReferenceFormat.RefspecShorthand`이 `ReferenceFormat.AllowOnelevel`과 함께 사용된 경우
   - 단일 단어로 된 브랜치 이름(예: `"main"`)도 허용돼요.
   - 단, `refs/` 접두사가 없고, `/`가 포함되지 않아야 해요.

3. `ReferenceFormat.RefspecPattern`이 주어진 경우
   - 경로 요소 전체나 일부를 대신하는 `*`가 한 번 포함될 수 있어요.
   - 예: `"foo/*/bar"`, `"foo/bar*"`

4. `"refs/"`로 시작하는 이름은 대부분 허용돼요.
   - 다만, `~`, `^`, `:`, `\`, `?`, `[`, `*`와 같은 문자와 `".."`, `"@{"`와 같은 문자열은 사용할 수 없어요.
   - 이러한 문자는 `revparse`(Git의 참조 파싱)에서 특별한 의미를 가지기 때문이에요.

```ts
function normalizeReferenceName(refname: string, format?: number | null | undefined): string | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">refname</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">정규화할 레퍼런스 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">format</span><span class="param-type">null | number</span>
    <br>
    <p class="param-description">정규화에 사용할 레퍼런스 포맷 플래그예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">
      레퍼런스가 유효하면 정규화된 형태로 반환해요.  
      유효하지 않으면 <code>null</code>을 반환해요.
    </p>
  </li>
</ul>

### 예제

```ts
import { normalizeReferenceName, ReferenceFormat } from 'es-git';

console.assert(
  normalizeReferenceName('foo//bar'),
  'foo/bar'
);
console.assert(
  normalizeReferenceName(
    'HEAD',
    ReferenceFormat.AllowOnelevel
  ),
  'HEAD'
);
console.assert(
  normalizeReferenceName(
    'refs/heads/*',
    ReferenceFormat.RefspecPattern
  ),
  'refs/heads/*'
);
console.assert(
  normalizeReferenceName(
    'main',
    ReferenceFormat.AllowOnelevel | ReferenceFormat.RefspecShorthand
  ),
  'main'
);
```

## delete {#delete}

레퍼런스를 삭제해요.

이 메서드는 직접 레퍼런스(direct reference)와 심볼릭 레퍼런스(symbolic reference) 모두에서 작동하며,  
레퍼런스는 즉시 디스크에서 제거돼요.

```ts
delete(): void;
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">레퍼런스를 조회한 이후 변경되었으면 이 메서드는 오류를 발생시켜요.</p>
  </li>
</ul>

## isBranch {#isBranch}

레퍼런스가 로컬 브랜치인지 확인해요.

```ts
isBranch(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      레퍼런스가 로컬 브랜치이면 <code>true</code>를 반환해요.
    </p>
  </li>
</ul>

## isNote {#isNote}

레퍼런스가 노트인지 확인해요.

```ts
isNote(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">레퍼런스가 노트이면 <code>true</code>를 반환해요.</p>
  </li>
</ul>

## isRemote {#isRemote}

레퍼런스가 리모트 추적 브랜치(remote tracking branch)인지 확인해요.

```ts
isRemote(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      레퍼런스가 리모트 추적 브랜치이면 <code>true</code>를 반환해요.
    </p>
  </li>
</ul>

## isTag {#isTag}

레퍼런스가 태그인지 확인해요.

```ts
isTag(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      레퍼런스가 태그이면 <code>true</code>를 반환해요.
    </p>
  </li>
</ul>

## name {#name}

레퍼런스의 전체 이름을 가져와요.

```ts
name(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">레퍼런스의 전체 이름이에요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름이 유효한 UTF-8 문자열이 아니면 오류를 발생시켜요.</p>
  </li>
</ul>

## peelToTree {#peelToTree}

레퍼런스를 트리까지 재귀적으로 펼쳐요.

```ts
peelToTree(): Tree;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Tree</span>
    <br>
    <p class="param-description">레퍼런스를 펼쳐 얻은 <code>Tree</code>를 반환해요.</p>
  </li>
</ul>

## rename {#rename}

기존 레퍼런스의 이름을 변경해요.

이 메서드는 직접 레퍼런스(direct reference)와 심볼릭 레퍼런스(symbolic reference) 모두에서 작동해요.

```ts
rename(newName: string, options?: RenameReferenceOptions | null | undefined): Reference;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">newName</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">변경할 레퍼런스의 새 이름이에요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-type">null | RenameReferenceOptions</span>
    <br>
    <p class="param-description">레퍼런스 이름 변경 시 사용할 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">force</span><span class="param-type">boolean</span>
        <br>
        <p class="param-description">
          <code>force</code> 플래그가 활성화되지 않았고, 같은 이름의 레퍼런스가 이미 존재하면 이름 변경이 실패해요.
        </p>
      </li>
      <li class="param-li">
        <span class="param-name">logMessage</span><span class="param-type">string</span>
        <br>
        <p class="param-description">변경 기록에 남길 메시지예요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">이름이 변경된 레퍼런스를 반환해요.</p>
  </li>
</ul>

## resolve {#resolve}

심볼릭 레퍼런스를 직접 레퍼런스로 변환해요.

이 메서드는 심볼릭 레퍼런스를 반복적으로 펼쳐(OID가 가리키는 대상을 따라감)  
직접 레퍼런스로 변환할 때까지 실행돼요.

만약 직접 레퍼런스를 인자로 전달하면, 해당 레퍼런스의 복사본을 반환해요.

```ts
resolve(): Reference;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Reference</span>
    <br>
    <p class="param-description">변환된 직접 레퍼런스를 반환해요.</p>
  </li>
</ul>

## shorthand {#shorthand}

레퍼런스의 축약된 이름을 가져와요.

이 메서드는 레퍼런스 이름을 사람이 읽기 쉬운 형태로 변환해요.  
적절한 축약형이 없으면 전체 이름을 반환해요.

```ts
shorthand(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">레퍼런스의 전체 축약형을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">유효한 UTF-8 문자열이 아니면 오류를 발생시켜요.</p>
  </li>
</ul>

## symbolicTarget {#symbolicTarget}

심볼릭 레퍼런스가 가리키는 레퍼런스의 전체 이름을 가져와요.

이 메서드는 레퍼런스가 심볼릭일 때만 사용할 수 있어요.

```ts
symbolicTarget(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">심볼릭 레퍼런스가 가리키는 레퍼런스의 전체 이름을 반환해요.</p>
  </li>
</ul>

## target {#target}

직접 레퍼런스가 가리키는 OID(Object ID)를 가져와요.

이 메서드는 직접 레퍼런스(개체 ID를 가리키는 레퍼런스)에서만 사용할 수 있어요.  
심볼릭 레퍼런스에서는 사용할 수 없어요.


```ts
target(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">직접 레퍼런스가 가리키는 OID를 반환해요.</p>
  </li>
</ul>

## targetPeel {#targetPeel}

이 레퍼런스가 가리키는 OID(Object ID)를 펼쳐서 반환해요.

annotated 태그를 가리키고, git이 압축한(`git pack-refs`) 레퍼런스에만 있어요. 새로 만든 태그에서도 `null`이니 `Tag`의 `peel()`을 사용하세요.

```ts
targetPeel(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">이 레퍼런스의 펼쳐진 OID를 반환해요.</p>
  </li>
</ul>

## type {#type}

레퍼런스의 타입을 가져와요.

```ts
type(): ReferenceType | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | ReferenceType</span>
    <br>
    <p class="param-description">
      타입을 알 수 없으면 <code>null</code>을 반환해요.
    </p>
    <p class="param-description">
      - <code>Direct</code> : 개체 ID를 가리키는 직접 레퍼런스예요.<br>
      - <code>Symbolic</code> : 다른 레퍼런스를 가리키는 심볼릭 레퍼런스예요.
    </p>
  </li>
</ul>
