# sparseCheckoutList

현재 콘 모드 스파스 체크아웃의 디렉터리 목록을 가져와요.

`git sparse-checkout list`와 같은 동작이에요. 바로 들어 있는 파일만 암묵적으로 체크아웃되는 상위 디렉터리는 목록에
없어요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

## 시그니처

```ts
class Repository {
  sparseCheckoutList(): string[];
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string[]</span>
    <br>
    <p class="param-description">전체가 체크아웃된 디렉터리. 정렬돼 있어요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 켜져 있지 않으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">스파스 체크아웃이 콘 모드가 아니면 &quot;non-cone sparse checkout is not supported&quot; 에러를 던져요.</p>
  </li>
</ul>