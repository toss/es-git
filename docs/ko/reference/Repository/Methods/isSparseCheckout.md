# isSparseCheckout

스파스 체크아웃이 켜져 있는지, 즉 `core.sparseCheckout`이 `true`인지 확인해요.

## 시그니처

```ts
class Repository {
  isSparseCheckout(): boolean;
}
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">es-git과 git 중 누가 설정했든 스파스 체크아웃이 켜져 있으면 <code>true</code>.</p>
  </li>
</ul>