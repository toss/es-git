# sparseCheckoutDisable

스파스 체크아웃을 끄고 모든 파일을 체크아웃해요.

`git sparse-checkout disable`과 같은 동작이에요. 모든 인덱스 엔트리의 skip-worktree 비트를 지우고, 제외됐던 파일을
체크아웃하고, `core.sparseCheckout`을 `false`로 설정해요. 패턴 파일은 그대로 남겨 둬요.

실험 기능: 이 API는 마이너 릴리스에서 바뀔 수 있어요.

## 시그니처

```ts
class Repository {
  sparseCheckoutDisable(): void;
}
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리가 bare이거나, 인덱스에 해결되지 않은 충돌이 있거나, 체크아웃할 디렉터리의 자리에 파일이 있으면 에러를 던져요.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">리포지토리에 연결된 워크트리가 있는데 <code>extensions.worktreeConfig</code>가 켜져 있지 않으면 에러를 던져요.</p>
  </li>
</ul>