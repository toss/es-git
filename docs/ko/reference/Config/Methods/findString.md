# findString

문자열 구성 변수의 값을 소유된 문자열로 찾아요.

모든 구성 파일은 정의된 수준의 순서대로 검색해요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

## 시그니처

```ts
class Config {
  findString(name: string): string | null;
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
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">문자열 구성 변수의 값. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getString</code>과 같은 에러를 던져요. 예: UTF-8이 아닌 값</p>
  </li>
</ul>