# multivar

multivar의 값을 반복해요.

## 시그니처

```ts
class Config {
  multivar(name: string, regexp?: string): ConfigEntries;
}
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description"><code>regexp</code>가 제공되면, 반복자는 패턴과 일치하는 값만 반복해요. 정규 표현식은 값에 적용되고 대소문자를 구분해요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntries</span>
    <br>
    <p class="param-description">구성의 <code>ConfigEntry</code> 값에 대한 반복자.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">올바른 UTF-8이 아닌 값에서 이터레이터가 <code>InvalidUtf8</code> 오류를 던져요. 같은 이터레이터를 다시 순회하면 그다음 값부터 이어져요.</p>
  </li>
</ul>
