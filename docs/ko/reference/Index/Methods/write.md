# write

메모리 내의 기존 인덱스 개체를 원자적 파일 잠금을 사용하여 디스크에 다시 기록해요.

## 시그니처

```ts
class Index {
  write(): void;
}
```

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">인덱스를 읽은 뒤에 다른 프로세스가 스파스 체크아웃을 바꿨으면, 그 변경을 되돌리지 않도록 에러를 던져요. 먼저 <code>read(true)</code>를 호출하세요. 저장하지 않은 변경은 버려져요.</p>
  </li>
</ul>