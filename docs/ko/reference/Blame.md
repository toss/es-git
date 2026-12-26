# Blame

## buffer {#buffer}

메모리 내 버퍼에서 blame 정보를 생성해요

```ts
buffer(buffer: Uint8Array): Blame;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">buffer</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">blame할 파일 내용을 담고 있는 버퍼</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Blame</span>
    <br>
    <p class="param-description">버퍼 내용에 대한 새로운 Blame 개체</p>
  </li>
</ul>

### 예제

```ts
const buffer = Buffer.from('modified content');
const bufferBlame = blame.buffer(buffer);
```

## getHunkByIndex {#getHunkByIndex}

지정된 인덱스에 대한 blame 정보를 가져와요.

```ts
getHunkByIndex(index: number): BlameHunk;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">index</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">가져올 hunk의 인덱스 (0부터 시작)</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunk</span>
    <br>
    <p class="param-description">지정된 인덱스에 대한 blame 정보</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">finalCommitId</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 마지막으로 변경된 커밋의 oid.</p>
      </li>
      <li class="param-li">
        <span class="param-name">finalSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">이 줄이 마지막으로 변경된 커밋의 서명.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">finalStartLineNumber</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 hunk가 시작되는 최종 파일의 1부터 시작하는 줄 번호.</p>
      </li>
      <li class="param-li">
        <span class="param-name">isBoundary</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">hunk가 경계 커밋(파일이 리포지토리에 처음 도입된 커밋)으로 확인된 경우 true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">linesInHunk</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 hunk의 줄 수.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origCommitId</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 처음 작성된 커밋의 oid.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">이 줄이 처음 작성된 커밋의 서명.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">origStartLineNumber</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 hunk가 시작되는 원본 파일의 1부터 시작하는 줄 번호.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 처음 작성된 파일의 경로.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스에서 hunk를 찾을 수 없는 경우</p>
  </li>
</ul>

## getHunkByLine {#getHunkByLine}

지정된 줄에 대한 blame 정보를 가져와요.

```ts
getHunkByLine(line: number): BlameHunk;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">line</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">blame 정보를 가져올 줄 번호 (1부터 시작)</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunk</span>
    <br>
    <p class="param-description">지정된 줄에 대한 blame 정보</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">finalCommitId</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 마지막으로 변경된 커밋의 oid.</p>
      </li>
      <li class="param-li">
        <span class="param-name">finalSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">이 줄이 마지막으로 변경된 커밋의 서명.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">finalStartLineNumber</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">최종 파일에서 이 hunk가 시작하는 1부터 시작하는 줄 번호.</p>
      </li>
      <li class="param-li">
        <span class="param-name">isBoundary</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
        <br>
        <p class="param-description">hunk가 경계 커밋(파일이 리포지토리에 처음 도입된 커밋)으로 확인된 경우 true.</p>
      </li>
      <li class="param-li">
        <span class="param-name">linesInHunk</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 hunk의 줄 수.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origCommitId</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 최초로 작성된 커밋의 oid.</p>
      </li>
      <li class="param-li">
        <span class="param-name">origSignature</span><span class="param-type">Signature</span>
        <br>
        <p class="param-description">이 줄이 최초로 작성된 커밋의 서명.</p>
        <ul class="param-ul">
          <li class="param-li">
            <span class="param-name">email</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이메일.</p>
          </li>
          <li class="param-li">
            <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
            <br>
            <p class="param-description">서명의 이름.</p>
          </li>
          <li class="param-li">
            <span class="param-name">offset</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">UTC 기준 동쪽으로 앞선 시간대 오프셋(분 단위)이에요. 예를 들어 <code>+09:00</code>은 <code>540</code>, <code>-05:00</code>은 <code>-300</code>이에요.</p>
          </li>
          <li class="param-li">
            <span class="param-name">timestamp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
            <br>
            <p class="param-description">Unix epoch(UTC) 기준 초 단위 시간이에요.</p>
          </li>
        </ul>
      </li>
      <li class="param-li">
        <span class="param-name">origStartLineNumber</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">원본 파일에서 이 hunk가 시작하는 1부터 시작하는 줄 번호.</p>
      </li>
      <li class="param-li">
        <span class="param-name">path</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 줄이 최초로 작성된 파일의 경로.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">해당 줄에 대한 hunk를 찾을 수 없는 경우</p>
  </li>
</ul>

## getHunkCount {#getHunkCount}

blame 결과의 hunk 수를 가져와요

```ts
getHunkCount(): number;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">blame 결과의 hunk 수</p>
  </li>
</ul>

## isEmpty {#isEmpty}

blame 결과가 비어 있는지 확인해요

```ts
isEmpty(): boolean;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">blame 결과에 hunk가 없으면 True</p>
  </li>
</ul>

## iter {#iter}

모든 blame 헝크를 이터레이터로 가져와요

```ts
iter(): Generator<BlameHunk>;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunks</span>
    <br>
    <p class="param-description">모든 blame 헝크의 이터레이터</p>
  </li>
</ul>

### 예제

```ts
// for...of 루프 사용
for (const hunk of blame.iter()) {
  console.log(hunk.finalCommitId);
}

// 스프레드 연산자를 사용하여 모든 헝크 수집
const hunks = [...blame.iter()];
```

## iterByLine {#iterByLine}

파일 라인을 반복자로 스캔하여 blame 청크를 수집해요

```ts
iterByLine(): Generator<BlameHunk>;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">BlameHunksByLine</span>
    <br>
    <p class="param-description">라인 스캔으로 수집된 blame 청크의 반복자</p>
  </li>
</ul>

### 예제

```ts
// for...of 루프 사용
for (const hunk of blame.iterByLine()) {
  console.log(hunk.finalCommitId);
}

// 스프레드 연산자를 사용하여 모든 청크 수집
const hunks = [...blame.iterByLine()];
```
