# Oid

## hashFileOid {#hashFileOid}

주어진 파일의 내용을 지정된 Git 개체 타입으로 해시하고, 그 결과에 해당하는 OID(Object ID)를 반환해요.  
이 함수는 해당 개체를 어떤 개체 데이터베이스나 저장소에 저장하지 않아요.

```ts
function hashFileOid(objType: ObjectType, path: string): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">Git 개체 타입이에요.</p>
    <p class="param-description">
      - <code>Any</code> : 모든 종류의 Git 개체<br>
      - <code>Commit</code> : Git 커밋에 해당하는 개체<br>
      - <code>Tree</code> : Git 트리에 해당하는 개체<br>
      - <code>Blob</code> : Git 블롭(blob)에 해당하는 개체<br>
      - <code>Tag</code> : Git 태그에 해당하는 개체
    </p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">해시할 파일의 경로예요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">해시된 문자열을 반환해요.</p>
  </li>
</ul>

## hashObjectOid {#hashObjectOid}

주어진 데이터를 지정된 Git 개체 타입으로 해시하고, 그 결과에 해당하는 OID(Object ID)를 반환해요.  
이 함수는 해당 개체를 어떤 개체 데이터베이스나 저장소에 저장하지 않아요.

```ts
function hashObjectOid(objType: ObjectType, bytes: Uint8Array): string;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">objType</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ObjectType</span>
    <br>
    <p class="param-description">Git 개체 타입이에요.</p>
    <p class="param-description">
      - <code>Any</code> : 모든 종류의 Git 개체<br>
      - <code>Commit</code> : Git 커밋에 해당하는 개체<br>
      - <code>Tree</code> : Git 트리에 해당하는 개체<br>
      - <code>Blob</code> : Git 블롭(blob)에 해당하는 개체<br>
      - <code>Tag</code> : Git 태그에 해당하는 개체
    </p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">bytes</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">해시할 데이터예요.</p>
  </li>
</ul>


### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">해시된 문자열을 반환해요.</p>
  </li>
</ul>

## isValidOid {#isValidOid}

주어진 문자열이 유효한 OID(Object ID)인지 확인해요.

```ts
function isValidOid(value: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">유효한 OID인지 확인할 문자열이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      문자열이 비어 있거나, 객체 ID보다 길거나, 16진수 이외의 문자가 포함되어 있으면 <code>false</code>를 반환해요.
    </p>
  </li>
</ul>

## isZeroOid {#isZeroOid}

주어진 OID(Object ID)가 모두 0으로 이루어져 있는지 확인해요.

```ts
function isZeroOid(value: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">0으로만 구성된 OID인지 확인할 문자열이에요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">
      문자열이 0으로만 이루어져 있으면 <code>true</code>를 반환해요.
    </p>
  </li>
</ul>

### 예제

```ts
import { zeroOid, isZeroOid } from 'es-git';

console.assert(isZeroOid(zeroOid());
```

## zeroOid {#zeroOid}

모두 0으로 이루어진 OID(Object ID) 문자열을 생성해요.

```ts
function zeroOid(): string;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">0으로만 구성된 OID 문자열을 반환해요.</p>
  </li>
</ul>
