# Getting Started

es-git is a modern Git library built for Node.js with blazing-fast installation and rock-solid stability, powered by N-API.

With its simple interface, you can easily integrate complex Git operations, and it supports TypeScript types for fast and reliable development.

## Why es-git?

There was no good option for handling Git in a Node.js environment. Usually, when you have to handle Git, there are two options:

#### Using `child_process` to execute git command

Since it spawns a child process, it tends to be slow, and parsing stdout to retrieve the results can be quite painful.

#### Using `nodegit`

Nodegit also uses libgit2 like es-git, but since it builds using `node-gyp`, if there is no prebuilt for the Node.js version you are currently using, you will need to build the source code locally.

Depending on the architecture or the presence of required dependencies during the build process, the build may fail, making Nodegit a challenge to install from the start. 

---

`es-git` can be a good choice for using Git in Node.js.

#### 🚀 Ease of Use 

Access complex Git features through simple APIs. Additionally, it supports TypeScript types for fast and reliable development.

#### ⚡ High-Performance Git

es-git provides native modules built on libgit2, offering high performance. It can be up to 100 times faster than executing Git commands via `child_process`.

#### 🔧 Hassle-Free Installation

Since es-git makes prebuilt native modules with [napi.rs](https://napi.rs/) instead of `node-gyp`, there's no need to build native modules locally when installing the package. This means you won’t face installation failures due to build errors.

#### 💻 Cross-Platform

It is compatible with all Windows/macOS/Linux operating systems.

## Installation

`es-git` supports Node.js 20 or later. To install `es-git`, run one of the following commands:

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

## Bundling for multiple platforms

`es-git` ships its native binary in one npm package per platform (`es-git-darwin-arm64`, `es-git-linux-x64-gnu`, and so on). They are listed as `optionalDependencies` of `es-git`, and each one declares `os` and `cpu` (and `libc` on Linux), so your package manager installs only the one that matches the current machine. At runtime `es-git` loads the matching binary from `node_modules`, so no code change is needed.

If you build an application on one machine and run it on others (for example an Electron app, a container image for another architecture, or a CLI you distribute), install the packages for every platform you target:

| Package | Platform |
| --- | --- |
| `es-git-darwin-arm64`, `es-git-darwin-x64` | macOS (Apple Silicon, Intel) |
| `es-git-win32-x64-msvc`, `es-git-win32-arm64-msvc` | Windows (x64, ARM64) |
| `es-git-linux-x64-gnu`, `es-git-linux-arm64-gnu` | Linux with glibc |
| `es-git-linux-x64-musl`, `es-git-linux-arm64-musl` | Linux with musl (Alpine) |
| `es-git-android-arm64`, `es-git-android-arm-eabi` | Android |

Every platform package is published with the same version as `es-git`. Keep them on the same version.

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
# --os, --cpu and --libc take a single value, so they install one platform.
npm install --os=linux --cpu=x64 --libc=musl

# For several platforms, add the packages as dependencies (same version as es-git)
# and skip the platform check. --force also turns off other npm safety checks.
npm install --force es-git-darwin-arm64 es-git-linux-x64-gnu es-git-win32-x64-msvc
```

:::

With pnpm and yarn, run a normal install after changing the config; the lockfile then holds every platform you listed. With npm, `npm ci` needs `--force` too once the lockfile contains packages for other platforms.

### Electron

When a native `.node` file is inside an `app.asar` archive, Electron copies it to a temporary file before loading it. Unpack `.node` files when packaging to avoid that (for Electron Forge, `@electron-forge/plugin-auto-unpack-natives`). Keep `es-git` external to your JavaScript bundle so that it can find its platform package in `node_modules`.

To load a binary from a specific location instead, set `NAPI_RS_NATIVE_LIBRARY_PATH` to the path of the `.node` file before importing `es-git`.

## Links

For more information, check the link below:

- [Compatibility](./usage/compatibility.md)
- [GitHub](https://github.com/toss/es-git)
