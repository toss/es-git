# findBytes

문자열 구성 변수의 값을 바이트 슬라이스로 찾아요.

## 시그니처

```ts
class Config {
  findBytes(name: string): Uint8Array | null;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array&lt;ArrayBufferLike&gt; | null</span>
    <br>
    <p class="param-description">바이트 슬라이스로 나타낸 문자열 구성 변수의 값. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getBytes</code>와 같은 에러를 던져요. 예: 올바르지 않은 이름</p>
  </li>
</ul>