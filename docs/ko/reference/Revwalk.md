# Revwalk

## hide {#hide}

이 메서드를 사용하면 지정한 커밋을 기준으로 그 이전의 커밋들이 탐색 대상에서 제외돼요.

```ts
hide(oid: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Revwalk에서 제외할 커밋의 OID예요.</p>
  </li>
</ul>

## hideGlob {#hideGlob}

주어진 glob 패턴과 일치하는 레퍼런스를 숨겨요.

이 메서드를 사용하면 해당 레퍼런스가 가리키는 OID와 그 조상 커밋들이 Revwalk 결과에서 제외돼요.

```ts
hideGlob(glob: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
      앞에 <code>refs/</code>가 없으면 자동으로 추가되며,  
      <code>?</code>, <code>*</code>, <code>[</code> 문자가 없으면  
      끝에 <code>/*</code>가 자동으로 붙어요.  
      이 glob과 일치하는 레퍼런스 중 커밋을 가리키지 않는 것은 무시돼요.
</p>
  </li>
</ul>

## hideHead {#hideHead}

리포지토리의 `HEAD`를 숨겨요.

이 메서드를 호출하면 `HEAD`가 가리키는 커밋과 그 조상 커밋들이 Revwalk 결과에서 제외돼요.

```ts
hideHead(): this;
```

## hideRef {#hideRef}

주어진 레퍼런스가 가리키는 OID를 숨겨요.

이 메서드를 사용하면 해당 레퍼런스가 가리키는 커밋과 그 조상 커밋들이 Revwalk 결과에서 제외돼요.

```ts
hideRef(reference: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋을 가리키는 레퍼런스 이름이에요.</p>
  </li>
</ul>

## iter {#iter}

이 Revwalk가 순회하는 커밋 ID의 이터레이터를 반환해요.

이터레이터는 이 Revwalk 자체를 진행시켜요. `next()`와 이터레이터는 같은 위치를 공유해요.
`Revwalk`도 그 자체로 이터러블이라서 `for (const oid of revwalk)`는 `for (const oid of revwalk.iter())`와 같아요.

```ts
iter(): RevwalkIter;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RevwalkIter</span>
    <br>
    <p class="param-description">커밋 ID의 이터레이터예요. 순회에 실패하면 에러를 던져요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
for (const oid of repo.revwalk().pushHead()) {
  console.log(oid);
}
```

## push {#push}

탐색을 시작할 커밋을 추가해요.

주어진 OID는 Revwalk가 순회할 리포지토리에 속한 커밋이어야 해요. 이 커밋은 탐색의 시작점으로 사용돼요.  

Revwalk를 시작하려면 최소 하나 이상의 커밋을 `push`해야 해요.

```ts
push(oid: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">oid</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Revwalk에서 탐색할 리포지토리에 속한 커밋의 OID예요.</p>
  </li>
</ul>

## pushGlob {#pushGlob}

주어진 glob 패턴과 일치하는 레퍼런스를 추가해요.

이 메서드를 사용하면 해당 레퍼런스가 가리키는 OID들이 Revwalk의 탐색 시작점으로 추가돼요.

```ts
pushGlob(glob: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">
탐색할 레퍼런스를 지정하는 glob 패턴이에요.  
      <code>refs/</code>로 시작하지 않으면 자동으로 추가되며,  
      <code>?</code>, <code>*</code>, <code>[</code> 문자가 없으면  
      끝에 <code>/*</code>가 자동으로 붙어요.  
      커밋을 가리키지 않는 레퍼런스는 무시돼요.</p>
  </li>
</ul>

## pushHead {#pushHead}

리포지토리의 `HEAD`를 Revwalk의 탐색 시작점으로 추가해요.

```ts
pushHead(): this;
```

## pushRange {#pushRange}

주어진 커밋 범위의 시작점을 숨기고 끝점을 탐색 시작점으로 추가해요.

```ts
pushRange(range: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">range</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description"><code>&lt;commit&gt;..&lt;commit&gt;</code> 형식의 커밋 범위예요.  
      각 <code>&lt;commit&gt;</code>은 <code>revparseSingle</code>에서 사용할 수 있는 형식이어야 해요.  
      왼쪽 커밋은 숨겨지고, 오른쪽 커밋이 Revwalk의 탐색 시작점으로 추가돼요.
</p>
  </li>
</ul>

## pushRef {#pushRef}

주어진 레퍼런스가 가리키는 OID를 추가해요.

```ts
pushRef(reference: string): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">reference</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">커밋을 가리키는 레퍼런스 이름이에요.</p>
  </li>
</ul>

## reset {#reset}

Revwalk를 재구성할 수 있도록 리셋 해요.

Iteration)이 완료되면 Revwalk는 자동으로 리셋 돼요.

```ts
reset(): this;
```

## setSorting {#setSorting}

커밋을 방문할 순서를 설정해요.

```ts
setSorting(sort: number): this;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">sort</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">Revwalk 반복(iteration) 과정에서 사용할 정렬 방식을 지정해요
<br>
- <code>RevwalkSort.None</code> : 리포지토리 내의 내용을 특별한 정렬 없이 방문해요. 이 정렬 방식은 임의적이며, 구현에 따라 다르고 언제든지 변경될 수 있어요. 새로운 Revwalk의 기본값이에요.
<br>
- <code>RevwalkSort.Topological</code> : 리포지토리 내용을 위상(topological) 순서로 정렬해요 (자식이 부모보다 먼저 나와요). 이 정렬 방식은 시간 순서와 함께 사용할 수 있어요.
<br>
- <code>RevwalkSort.Time</code> : 리포지토리 내용을 커밋 시간 순서로 정렬해요. 이 정렬 방식은 위상 순서 정렬과 함께 사용할 수 있어요.
<br>
- <code>RevwalkSort.Reverse</code> : 리포지토리 내용을 역순으로 반복해요. 이 정렬 방식은 다른 정렬 방식들과 함께 사용할 수 있어요.
<br>
</p>
  </li>
</ul>

### 예제

```ts
import { openRepository, RevwalkSort } from 'es-git';

const repo = await openRepository('.');
const revwalk = repo.revwalk();
revwalk.setSorting(RevwalkSort.Time | RevwalkSort.Reverse);
```

## simplifyFirstParent {#simplifyFirstParent}

첫 번째 부모(First Parent)를 기준으로 히스토리를 단순화해요.

각 커밋당 첫 번째 부모 외의 다른 부모들은 큐에 추가되지 않아요.

```ts
simplifyFirstParent(): this;
```
