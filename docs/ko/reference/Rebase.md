# Rebase

## abort {#abort}

현재 진행 중인 리베이스를 중단하고 리포지토리와 작업 디렉터리를 리베이스가 시작되기 전 상태로 초기화해요.

```ts
abort(): void;
```

## commit {#commit}

현재 패치를 커밋해요. 리베이스 다음 호출에서 적용된 패치 중에 생긴 충돌을 모두 해결해야 해요.

```ts
commit(options: RebaseCommitOptions): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">options</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">RebaseCommitOptions</span>
    <br>
    <p class="param-description">패치를 커밋하기 위한 옵션이에요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">author</span><span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">저자의 서명이에요. 원본 커밋에서 저자를 유지하려면 이 항목을 비워 두면 돼요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에서 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에서 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">committer</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">SignaturePayload</span>
        <br>
        <p class="param-description">커미터의 서명이에요.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에서 이메일이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명에서 이름이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">message</span><span class="param-type">string</span>
        <br>
        <p class="param-description">원본 커밋에서 메시지를 유지하려면 이 항목을 비워 두면 돼요.</p>
      </li>
    </ul>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">생성된 커밋의 커밋 ID에요.</p>
  </li>
</ul>

### 예제

```ts
import { openRepository } from 'es-git';

const repo = await openRepository('.');
const rebase = repo.rebase(...);
const sig = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
for (const op of rebase) {
  rebase.commit({ committer: sig });
}
```

## finish {#finish}

모든 패치가 적용되면 현재 진행 중인 리베이스를 완료해요.

```ts
finish(signature?: SignaturePayload | undefined | null): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">signature</span><span class="param-type">null | SignaturePayload</span>
    <br>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 있는 이메일이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">서명에 있는 이름이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">offset</span><span class="param-type">number</span>
        <br>
        <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요. <code>-899</code>부터 <code>899</code>(<code>-14:59</code>부터 <code>+14:59</code>)까지의 정수여야 해요. <code>timestamp</code>도 생략하면 로컬 시간대의 오프셋을, 그렇지 않으면 <code>0</code>을 기본값으로 써요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">timestamp</span><span class="param-type">number</span>
        <br>
        <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요. <code>0</code>부터 <code>4294967295</code>까지의 정수여야 해요. 기본값은 현재 시각이에요.</p>
      </li>
    </ul>
  </li>
</ul>

## inMemoryIndex {#inMemoryIndex}

마지막 작업에 의해 생성된 인덱스를 가져와요. 이 인덱스는 `next()`의 결과이며, 다음에 `commit()`을 호출할 때 커밋될 것입니다. 이는 커밋을 하기 전에 메모리에서 리베이스 중 충돌을 해결하는 데 유용해요.

이것은 메모리 내 리베이스에만 해당되며, 작업 디렉토리 내에서의 리베이스의 경우 변경사항은 리포지토리의 인덱스에 적용돼요.

```ts
inMemoryIndex(): Index;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">인덱스</span>
    <br>
    <p class="param-description">마지막 작업에 의해 생성된 인덱스.</p>
  </li>
</ul>

## iter {#iter}

남은 리베이스 작업을 수행하는 이터레이터를 반환해요.

각 단계는 `next()`와 똑같이 다음 작업을 적용해요. 이터레이터와 `next()`는 같은 위치를 공유해요.
`Rebase`도 그 자체로 이터러블이라서 `for (const op of rebase)`는 `for (const op of rebase.iter())`와 같아요.

```ts
iter(): RebaseIter;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">RebaseIter</span>
    <br>
    <p class="param-description">리베이스 작업의 이터레이터예요. 작업에 실패하면 에러를 던져요.</p>
  </li>
</ul>

## len {#len}

적용해야 하는 리베이스 작업의 수를 가져와요.

```ts
len(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">리베이스 작업의 수예요.</p>
  </li>
</ul>

## originHeadId {#originHeadId}

병합 리베이스의 원래 `HEAD` ID를 가져와요.

```ts
originHeadId(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">병합 리베이스의 원래 <code>HEAD</code> ID예요.</p>
  </li>
</ul>

## originHeadName {#originHeadName}

병합 리베이스용 원래 `HEAD` 참조 이름을 가져와요.

```ts
originHeadName(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">null | string</span>
    <br>
    <p class="param-description">병합 리베이스용 원래 <code>HEAD</code> 참조 이름이에요.</p>
  </li>
</ul>
