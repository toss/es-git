# Config

## findGlobalConfigPath {#findGlobalConfigPath}

전역 구성 파일의 경로를 찾아요.

사용자 또는 전역 구성 파일은 보통 `$HOME/.gitconfig`에 위치해요.

이 메서드는 파일이 존재하는 경우 해당 파일의 전체 경로를 추측하려고 시도해요. 반환된 경로는 전역 구성 파일을 로드하기 위한 모든 메서드 호출에 사용될 수 있어요.

이 메서드는 XDG 호환 구성 파일(`.config/git/config`)의 경로를 추측하지 않아요.

```ts
function findGlobalConfigPath(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">전역 구성 파일의 경로. 파일이 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## findSystemConfigPath {#findSystemConfigPath}

시스템 구성 파일의 경로를 찾아요.

`/etc/gitconfig`가 존재하지 않으면 `%PROGRAMFILES%`를 찾아요.

```ts
function findSystemConfigPath(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">시스템 구성 파일의 경로. 파일이 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## findXdgConfigPath {#findXdgConfigPath}

전역 XDG 호환 구성 파일의 경로를 찾아요.

XDG 호환 구성 파일은 보통 `$HOME/.config/git/config`에 위치해요.

```ts
function findXdgConfigPath(): string | null;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">XDG 호환 구성 파일의 경로. 파일이 없으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

## openConfig {#openConfig}

단일 온디스크 파일을 포함하는 새 구성 인스턴스를 만들어요.

```ts
function openConfig(path: string): Config;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 파일 경로.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">git 구성 키/값 저장소를 나타내는 Config 인스턴스.</p>
  </li>
</ul>

## openDefaultConfig {#openDefaultConfig}

전역, XDG 및 시스템 구성 파일 열기

전역, XDG 및 시스템 구성 파일을 찾아 리포지토리 외부에서 기본 구성 데이터에 액세스할 때 사용할 수 있는 단일 우선 순위 구성 개체로 열어주는 유틸리티 래퍼예요.

```ts
function openDefaultConfig(): Config;
```

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">git 구성 키/값 저장소를 나타내는 Config 인스턴스.</p>
  </li>
</ul>

## parseConfigBool {#parseConfigBool}

문자열을 bool로 파싱해요.

```ts
function parseConfigBool(value: string): boolean;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">입력 값.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">&quot;true&quot;, &quot;yes&quot;, &quot;on&quot;, 1, 또는 0이 아닌 숫자를 <code>true</code>로 해석해요.<br>&quot;false&quot;, &quot;no&quot;, &quot;off&quot;, 0, 또는 빈 문자열을 <code>false</code>로 해석해요.</p>
  </li>
</ul>

## parseConfigI32 {#parseConfigI32}

문자열을 i32로 파싱해요; k, M, G와 같은 접미사를 처리하고,
적절한 1024의 거듭제곱을 곱해요.

```ts
function parseConfigI32(value: string): number;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">입력 값.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">파싱된 i32 값.</p>
  </li>
</ul>

## parseConfigI64 {#parseConfigI64}

문자열을 i64로 파싱해요; k, M, G와 같은 접미사를 처리하고 1024의 적절한 거듭제곱을 곱해요.

```ts
function parseConfigI64(value: string): number;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">입력 값.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">파싱된 i64 값. <code>Number.MAX_SAFE_INTEGER</code>를 벗어나면 반올림돼요.</p>
  </li>
</ul>

## entries {#entries}

모든 config 변수를 반복해요.

```ts
entries(glob?: string): ConfigEntries;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description"><code>glob</code>이 제공되면, 이터레이터는 이름이 패턴과 일치하는 변수만 반복해요. 정규 표현식은 변수 이름의 정규화된 형태에 대해 대소문자를 구분하여 적용돼요: 섹션과 변수 부분은 소문자로 변환돼요. 하위 섹션은 변경되지 않아요.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntries</span>
    <br>
    <p class="param-description">config의 <code>ConfigEntry</code> 값에 대한 이터레이터.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">이름이나 값이 올바른 UTF-8이 아닌 항목에서 이터레이터가 <code>InvalidUtf8</code> 오류를 던져요. 같은 이터레이터를 다시 순회하면 그다음 항목부터 이어져요. 이런 값은 <code>getBytes()</code>로 읽을 수 있어요.</p>
  </li>
</ul>

### 예제

```ts
import { openDefaultConfig } from 'es-git';

const config = openDefaultConfig();
for (const entry of config.entries()) {
  console.log(entry.name, entry.value);
}
```

## findBool {#findBool}

부울 구성 변수의 값을 찾아요.

모든 구성 파일은 정의된 수준의 순서대로 조회돼요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
findBool(name: string): boolean | null;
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
    <span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">부울 구성 변수의 값. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getBool</code>과 같은 에러를 던져요. 예: 불리언이 아닌 값</p>
  </li>
</ul>

## findBytes {#findBytes}

문자열 구성 변수의 값을 바이트 슬라이스로 찾아요.

```ts
findBytes(name: string): Uint8Array | null;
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

## findEntry {#findEntry}

구성 변수의 항목을 찾아요.

```ts
findEntry(name: string): ConfigEntry | null;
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
    <span class="param-type">ConfigEntry | null</span>
    <br>
    <p class="param-description"><code>Config</code> 인스턴스가 소유한 특정 항목을 나타내는 <code>ConfigEntry</code> 개체. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeDepth</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 변수가 발견된 include의 깊이.</p>
      </li>
      <li class="param-li">
        <span class="param-name">level</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ConfigLevel</span>
        <br>
        <p class="param-description">이 항목의 구성 수준.</p>
        <p class="param-description">- <code>ProgramData</code> : 이식 가능한 git과의 호환성을 위해 Windows에서 시스템 전체에 적용돼요.<br>- <code>System</code> : 시스템 전체 구성 파일이에요. (예: <code>/etc/gitconfig</code>)<br>- <code>XDG</code> : XDG 호환 구성 파일이에요. (예: <code>~/.config/git/config</code>)<br>- <code>Global</code> : 사용자별 구성이에요. (예: <code>~/.gitconfig</code>)<br>- <code>Local</code> : 리포지토리별 구성이에요. (예: <code>$PWD/.git/config</code>)<br>- <code>Worktree</code> : 워크트리별 구성 파일이에요. (예: <code>$GIT_DIR/config.worktree</code>)<br>- <code>App</code> : 애플리케이션별 구성 파일이에요.<br>- <code>Highest</code> : 사용 가능한 가장 높은 수준이에요.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 항목의 이름.</p>
      </li>
      <li class="param-li">
        <span class="param-name">value</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 항목의 값. <code>key</code>처럼 <code>=</code> 없이 이름만 있는 항목이면 생략돼요.</p>
      </li>
    </ul>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getEntry</code>와 같은 에러를 던져요. 예: UTF-8이 아닌 값</p>
  </li>
</ul>

## findI32 {#findI32}

정수 구성 변수의 값을 찾아요.

모든 구성 파일은 정의된 수준의 순서대로 조회돼요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 발생이 여기에 반환돼요.

```ts
findI32(name: string): number | null;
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
    <span class="param-type">number | null</span>
    <br>
    <p class="param-description">정수 구성 변수의 값. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getI32</code>와 같은 에러를 던져요. 예: 32비트 정수가 아닌 값</p>
  </li>
</ul>

## findI64 {#findI64}

정수 config 변수의 값을 찾아요.

모든 config 파일은 정의된 수준의 순서대로 조회돼요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
findI64(name: string): number | null;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">config 항목의 이름.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number | null</span>
    <br>
    <p class="param-description">정수 config 변수의 값. <code>Number.MAX_SAFE_INTEGER</code>를 벗어나면 반올림돼요. 정확한 값은 <code>getString</code>으로 읽으세요. 변수가 설정되어 있지 않으면 <code>null</code>을 반환해요.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">그 밖의 이유로 실패하면 <code>getI64</code>와 같은 에러를 던져요. 예: 정수가 아닌 값</p>
  </li>
</ul>

## findString {#findString}

문자열 구성 변수의 값을 소유된 문자열로 찾아요.

모든 구성 파일은 정의된 수준의 순서대로 검색해요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
findString(name: string): string | null;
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

## getBool {#getBool}

부울 구성 변수의 값을 가져와요.

모든 구성 파일은 정의된 수준의 순서대로 조회돼요. 수준이 높을수록 우선순위가 높아요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
getBool(name: string): boolean;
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
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">부울 구성 변수의 값.</p>
  </li>
</ul>

## getBytes {#getBytes}

문자열 config 변수의 값을 바이트 슬라이스로 가져와요.

```ts
getBytes(name: string): Uint8Array;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">config 항목의 이름.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">바이트 슬라이스로 표현된 문자열 config 변수의 값.</p>
  </li>
</ul>

## getEntry {#getEntry}

구성 변수의 항목을 가져와요.

```ts
getEntry(name: string): ConfigEntry;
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
    <span class="param-type">ConfigEntry</span>
    <br>
    <p class="param-description"><code>Config</code> 인스턴스가 소유한 특정 항목을 나타내는 <code>ConfigEntry</code> 객체.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeDepth</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">이 변수가 발견된 포함 깊이.</p>
      </li>
      <li class="param-li">
        <span class="param-name">level</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">ConfigLevel</span>
        <br>
        <p class="param-description">이 항목의 구성 수준.</p>
        <p class="param-description">- <code>ProgramData</code> : 이식 가능한 git과의 호환성을 위해 Windows에서 시스템 전체에 적용돼요.<br>- <code>System</code> : 시스템 전체 구성 파일. (예: <code>/etc/gitconfig</code>)<br>- <code>XDG</code> : XDG 호환 구성 파일. (예: <code>~/.config/git/config</code>)<br>- <code>Global</code> : 사용자별 구성. (예: <code>~/.gitconfig</code>)<br>- <code>Local</code> : 리포지토리별 구성. (예: <code>$PWD/.git/config</code>)<br>- <code>Worktree</code> : 작업 트리별 구성 파일. (예: <code>$GIT_DIR/config.worktree</code>)<br>- <code>App</code> : 애플리케이션별 구성 파일.<br>- <code>Highest</code> : 사용 가능한 최고 수준.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">이 항목의 이름.</p>
      </li>
      <li class="param-li">
        <span class="param-name">value</span><span class="param-type">string</span>
        <br>
        <p class="param-description">이 항목의 값. <code>key</code>처럼 <code>=</code> 없이 이름만 있는 항목이면 생략돼요.</p>
      </li>
    </ul>
  </li>
</ul>

## getI32 {#getI32}

정수 설정 변수의 값을 가져와요.

모든 설정 파일은 정의된 수준의 순서대로 조회돼요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
getI32(name: string): number;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정 항목의 이름.</p>
  </li>
</ul>

### 반환 값

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">정수 설정 변수의 값.</p>
  </li>
</ul>

## getI64 {#getI64}

정수 구성 변수의 값을 가져와요.

모든 구성 파일은 정의된 수준의 순서대로 조회돼요. 높은 수준일수록 높은 우선순위를 가져요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
getI64(name: string): number;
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
    <span class="param-type">number</span>
    <br>
    <p class="param-description">정수 구성 변수의 값. <code>Number.MAX_SAFE_INTEGER</code>를 벗어나면 반올림돼요. 정확한 값은 <code>getString</code>으로 읽으세요.</p>
  </li>
</ul>

## getPath {#getPath}

경로 구성 변수의 값을 가져와요.

선행 '~'는 전역 검색 경로로 확장돼요 (기본값은 사용자의 홈 디렉토리이지만 [`git_libgit2_opts`][1]를 통해 재정의할 수 있어요).

[1]: https://libgit2.org/docs/reference/v1.9.0/common/git_libgit2_opts.html

모든 구성 파일은 정의된 수준의 순서대로 검색돼요. 수준이 높을수록 우선순위가 높아요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
getPath(name: string): string;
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
    <span class="param-type">string</span>
    <br>
    <p class="param-description">경로 구성 변수의 값.</p>
  </li>
</ul>

## getString {#getString}

문자열 구성 변수의 값을 소유 문자열로 가져와요.

모든 구성 파일은 정의된 수준 순서대로 조회돼요. 높은 수준은 높은 우선순위를 의미해요. 변수의 첫 번째 항목이 여기에 반환돼요.

```ts
getString(name: string): string;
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
    <span class="param-type">string</span>
    <br>
    <p class="param-description">문자열 구성 변수의 값.</p>
  </li>
</ul>

### 에러

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">구성 값이 유효한 utf-8이 아닌 경우 오류가 반환돼요.</p>
  </li>
</ul>

## multivar {#multivar}

multivar의 값을 반복해요.

```ts
multivar(name: string, regexp?: string): ConfigEntries;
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

## remove {#remove}

가장 높은 수준의 구성 파일(보통 로컬 파일)에서 구성 변수를 삭제해요.

```ts
remove(name: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
</ul>

## removeMultivar {#removeMultivar}

가장 높은 수준(보통 로컬)의 설정 파일에서 multivar 설정 변수를 제거해요.

```ts
removeMultivar(name: string, regexp: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">값에 대해 대소문자를 구분하여 적용되는 정규 표현식.</p>
  </li>
</ul>

## setBool {#setBool}

가장 높은 수준(보통 로컬)의 설정 파일에서 boolean 설정 변수의 값을 설정해요.

```ts
setBool(name: string, value: boolean): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
    <br>
    <p class="param-description">설정 항목의 값.</p>
  </li>
</ul>

## setI32 {#setI32}

가장 높은 수준(보통 로컬)의 구성 파일에서 정수 구성 변수의 값을 설정해요.

```ts
setI32(name: string, value: number): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">구성 항목의 값. 소수점 아래는 버려요. 32비트 범위를 벗어난 값은 에러 없이 다른 값으로 저장되니 <code>setI64</code>를 쓰세요.</p>
  </li>
</ul>

## setI64 {#setI64}

가장 높은 수준(보통 로컬)의 구성 파일에서 정수 구성 변수의 값을 설정해요.

```ts
setI64(name: string, value: number): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">구성 항목의 값. 소수점 아래는 버리고, <code>NaN</code>과 <code>Infinity</code>는 0으로 저장해요. <code>Number.MAX_SAFE_INTEGER</code>를 벗어난 정수는 <code>setString</code>으로 쓰세요.</p>
  </li>
</ul>

## setMultivar {#setMultivar}

가장 높은 수준(보통 로컬)의 구성 파일에서 multivar 구성 변수의 값을 설정해요.

```ts
setMultivar(name: string, regexp: string, value: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">값에 대해 대소문자를 구분하여 적용되는 정규 표현식.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">구성 항목의 값.</p>
  </li>
</ul>

## setString {#setString}

가장 높은 수준(보통 로컬)의 설정 파일에서 문자열 설정 변수의 값을 설정해요.

```ts
setString(name: string, value: string): void;
```

### 파라미터

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정 항목의 이름.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">필수</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">설정 항목의 값.</p>
  </li>
</ul>
