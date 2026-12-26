# 시작하기

es-git은 N-API를 기반으로 구축되어 설치 속도가 매우 빠르고 안정성이 뛰어난 Node.js용 최신 Git 라이브러리예요.

간편한 인터페이스로 복잡한 Git 작업도 쉽게 통합할 수 있으며, TypeScript 타입을 지원해서 빠르고 안정적인 개발이 가능해요.

## es-git을 사용해야하는 이유

Node.js에서 Git을 다루는데 있어 좋은 선택지가 없었어요. 보통, Git을 다룰 때 2가지 옵션이 있어요.

#### `child_process`를 사용해서 git 커맨드 실행하기

자식 프로세스를 spawn하기 때문에 느리고 stdout을 파싱해서 결과를 가져오는 과정은 꽤 고통스러워요.

#### `nodegit` 사용하기

Nodegit도 es-git과 마찬가지로 libgit2를 사용하지만, `node-gyp`를 이용해 빌드하기 때문에, 만약 현재 사용중인 Node.js 버전에 해당하는 사전 빌드된 네이티브 모듈이 없으면 로컬에서 소스 코드를 직접 빌드해야해요.

빌드 과정에서 사용중인 아키텍처 혹은 설치된 의존성 유무에 따라 빌드가 실패하기 때문에 nodegit은 설치부터 힘든 경우가 많아요.

---

`es-git`은 Node.js에서 Git을 사용하는 데 있어 좋은 선택지가 될 수 있어요.

#### 🚀 쉬운 사용

복잡한 Git 기능을 쉬운 API를 이용해 사용할 수 있어요. 또한, TypeScript 타입을 지원해 빠르고 안정적인 개발이 가능해요.

#### ⚡ 고성능 Git

es-git은 `libgit2`를 기반으로 네이티브 모듈을 제공하기 때문에 높은 성능을 가지고 있어요. `child_process`로 git 커맨드 실행하는 것 대비 최대 100배 정도 빨라요.

#### 🔧 고통없는 설치

es-git은 `node-gyp`를 사용하지 않고 [napi.rs](https://napi.rs/)를 사용해 사전 빌드된 네이티브 모듈을 설치해요. 사용자 환경에서 빌드하지 않기 때문에 빌드 실패로 설치조차 안되는 경험을 안해도 돼요.

#### 💻 크로스 플랫폼

Windows/macOS/Linux 운영체제 모두 호환해요.

## 설치

`es-git`은 Node.js 20 이상 버전을 지원해요. `es-git`을 설치하려면 다음 명령어를 실행하세요.

::: code-group

```sh [npm]
npm install es-git
```

```sh [pnpm]
pnpm add es-git
```

```sh [yarn]
yarn add es-git
```

```sh [bun]
bun add es-git
```

:::

## 여러 플랫폼용으로 번들하기

`es-git`은 플랫폼마다 네이티브 바이너리를 별도의 npm 패키지(`es-git-darwin-arm64`, `es-git-linux-x64-gnu` 등)로 배포해요. 이 패키지들은 `es-git`의 `optionalDependencies`에 들어 있고, 각 패키지가 `os`, `cpu`(Linux는 `libc`도)를 선언하기 때문에 패키지 매니저는 현재 머신에 맞는 패키지 하나만 설치해요. 실행할 때는 `es-git`이 `node_modules`에서 알맞은 바이너리를 찾아 로드하므로 코드를 바꿀 필요는 없어요.

한 머신에서 빌드해서 다른 머신에서 실행하는 경우(예: Electron 앱, 다른 아키텍처용 컨테이너 이미지, 배포하는 CLI)에는 대상 플랫폼의 패키지를 모두 설치해야 해요.

| 패키지 | 플랫폼 |
| --- | --- |
| `es-git-darwin-arm64`, `es-git-darwin-x64` | macOS (Apple Silicon, Intel) |
| `es-git-win32-x64-msvc`, `es-git-win32-arm64-msvc` | Windows (x64, ARM64) |
| `es-git-linux-x64-gnu`, `es-git-linux-arm64-gnu` | glibc 기반 Linux |
| `es-git-linux-x64-musl`, `es-git-linux-arm64-musl` | musl 기반 Linux (Alpine) |
| `es-git-android-arm64`, `es-git-android-arm-eabi` | Android |

모든 플랫폼 패키지는 `es-git`과 같은 버전으로 배포돼요. 버전을 맞춰서 사용하세요.

::: code-group

```yaml [pnpm]
# pnpm-workspace.yaml
supportedArchitectures:
  os: [darwin, linux, win32]
  cpu: [x64, arm64]
  libc: [glibc, musl]
```

```yaml [yarn]
# .yarnrc.yml
supportedArchitectures:
  os: [darwin, linux, win32]
  cpu: [x64, arm64]
  libc: [glibc, musl]
```

```sh [npm]
# --os, --cpu, --libc 플래그는 값을 하나만 받기 때문에 한 플랫폼만 설치할 수 있어요.
npm install --os=linux --cpu=x64 --libc=musl

# 여러 플랫폼을 설치하려면 패키지를 의존성으로 직접 추가하고(es-git과 같은 버전)
# 플랫폼 검사를 건너뛰어요. --force는 npm의 다른 안전 검사도 함께 꺼요.
npm install --force es-git-darwin-arm64 es-git-linux-x64-gnu es-git-win32-x64-msvc
```

:::

pnpm과 yarn은 설정을 바꾼 뒤 평소처럼 설치하면 돼요. 잠금 파일에 지정한 플랫폼이 모두 기록돼요. npm은 잠금 파일에 다른 플랫폼 패키지가 들어간 뒤로는 `npm ci`에도 `--force`가 필요해요.

### Electron

`.node` 파일이 `app.asar` 아카이브 안에 있으면 Electron은 로드하기 전에 임시 파일로 복사해요. 패키징할 때 `.node` 파일을 asar 밖으로 풀어 두면 이 과정을 피할 수 있어요(Electron Forge라면 `@electron-forge/plugin-auto-unpack-natives`). `es-git`은 JavaScript 번들에 포함하지 말고 external로 두어야 `node_modules`에서 플랫폼 패키지를 찾을 수 있어요.

특정 위치의 바이너리를 쓰고 싶다면 `es-git`을 import하기 전에 `NAPI_RS_NATIVE_LIBRARY_PATH`에 `.node` 파일 경로를 지정하세요.

## 링크

더 많은 정보는 아래 링크에서 확인하세요.

- [호환성](./usage/compatibility.md)
- [GitHub](https://github.com/toss/es-git)
