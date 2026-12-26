# Config

## findGlobalConfigPath {#findGlobalConfigPath}

Locate the path to the global configuration file.

The user or global configuration file is usually located in
`$HOME/.gitconfig`.

This method will try to guess the full path to that file, if the file
exists. The returned path may be used on any method call to load
the global configuration file.

This method will not guess the path to the XDG compatible config file
(`.config/git/config`).

```ts
function findGlobalConfigPath(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The path to the global configuration file. Returns <code>null</code> if the file does not exist.</p>
  </li>
</ul>

## findSystemConfigPath {#findSystemConfigPath}

Locate the path to the system configuration file.

If `/etc/gitconfig` doesn't exist, it will look for `%PROGRAMFILES%`.

```ts
function findSystemConfigPath(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The path to the system configuration file. Returns <code>null</code> if the file does not exist.</p>
  </li>
</ul>

## findXdgConfigPath {#findXdgConfigPath}

Locate the path to the global XDG compatible configuration file.

The XDG compatible configuration file is usually located in
`$HOME/.config/git/config`.

```ts
function findXdgConfigPath(): string | null;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The path to the XDG compatible configuration file. Returns <code>null</code> if the file does not exist.</p>
  </li>
</ul>

## openConfig {#openConfig}

Create a new config instance containing a single on-disk file

```ts
function openConfig(path: string): Config;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">path</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Path to config file.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">Config instance representing a git configuration key/value store.</p>
  </li>
</ul>

## openDefaultConfig {#openDefaultConfig}

Open the global, XDG and system configuration files

Utility wrapper that finds the global, XDG and system configuration
files and opens them into a single prioritized config object that can
be used when accessing default config data outside a repository.

```ts
function openDefaultConfig(): Config;
```

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Config</span>
    <br>
    <p class="param-description">Config instance representing a git configuration key/value store.</p>
  </li>
</ul>

## parseConfigBool {#parseConfigBool}

Parse a string as a bool.

```ts
function parseConfigBool(value: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Input value.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">Interprets &quot;true&quot;, &quot;yes&quot;, &quot;on&quot;, 1, or any non-zero number as <code>true</code>.<br>Interprets &quot;false&quot;, &quot;no&quot;, &quot;off&quot;, 0, or an empty string as <code>false</code>.</p>
  </li>
</ul>

## parseConfigI32 {#parseConfigI32}

Parse a string as an i32; handles suffixes like k, M, or G, and
multiplies by the appropriate power of 1024.

```ts
function parseConfigI32(value: string): number;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Input value.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Parsed i32 value.</p>
  </li>
</ul>

## parseConfigI64 {#parseConfigI64}

Parse a string as an i64; handles suffixes like k, M, or G, and
multiplies by the appropriate power of 1024.

```ts
function parseConfigI64(value: string): number;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">Input value.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">Parsed i64 value. Rounded when beyond <code>Number.MAX_SAFE_INTEGER</code>.</p>
  </li>
</ul>

## entries {#entries}

Iterate over all the config variables.

```ts
entries(glob?: string): ConfigEntries;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">glob</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">If <code>glob</code> is provided, then the iterator will only iterate over all variables whose name matches the pattern. The regular expression is applied case-sensitively on the normalized form of the variable name: the section and variable parts are lower-cased. The subsection is left unchanged.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntries</span>
    <br>
    <p class="param-description">An iterator over the <code>ConfigEntry</code> values of a config.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an <code>InvalidUtf8</code> error at an entry whose name or value is not valid UTF-8. To go on with<br>the entries after it, loop over the same iterator again. <code>getBytes()</code> reads such a value.</p>
  </li>
</ul>

### Examples

```ts
import { openDefaultConfig } from 'es-git';

const config = openDefaultConfig();
for (const entry of config.entries()) {
  console.log(entry.name, entry.value);
}
```

## findBool {#findBool}

Find the value of a boolean config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
findBool(name: string): boolean | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean | null</span>
    <br>
    <p class="param-description">The value of a boolean config variable. Returns <code>null</code> if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getBool</code> for any other failure, such as a value that is not a boolean.</p>
  </li>
</ul>

## findBytes {#findBytes}

Find the value of a string config variable as a byte slice.

```ts
findBytes(name: string): Uint8Array | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array&lt;ArrayBufferLike&gt; | null</span>
    <br>
    <p class="param-description">The value of a string config variable as a byte slice. Returns <code>null</code> if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getBytes</code> for any other failure, such as an invalid name.</p>
  </li>
</ul>

## findEntry {#findEntry}

Find the entry for a config variable.

```ts
findEntry(name: string): ConfigEntry | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntry | null</span>
    <br>
    <p class="param-description"><code>ConfigEntry</code> object representing a certain entry owned by a <code>Config</code> instance.<br>Returns <code>null</code> if the variable is not set.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeDepth</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Depth of includes where this variable was found</p>
      </li>
      <li class="param-li">
        <span class="param-name">level</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ConfigLevel</span>
        <br>
        <p class="param-description">The configuration level of this entry.</p>
        <p class="param-description">- <code>ProgramData</code> : System-wide on Windows, for compatibility with portable git.<br>- <code>System</code> : System-wide configuration file. (e.g. <code>/etc/gitconfig</code>)<br>- <code>XDG</code> : XDG-compatible configuration file. (e.g. <code>~/.config/git/config</code>)<br>- <code>Global</code> : User-specific configuration. (e.g. <code>~/.gitconfig</code>)<br>- <code>Local</code> : Repository specific config. (e.g. <code>$PWD/.git/config</code>)<br>- <code>Worktree</code> : Worktree specific configuration file. (e.g. <code>$GIT_DIR/config.worktree</code>)<br>- <code>App</code> : Application specific configuration file.<br>- <code>Highest</code> : Highest level available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The name of this entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">value</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The value of this entry. It is left out if the entry has no value, like <code>key</code> without <code>=</code>.</p>
      </li>
    </ul>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getEntry</code> for any other failure, such as a value that is not valid utf-8.</p>
  </li>
</ul>

## findI32 {#findI32}

Find the value of an integer config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
findI32(name: string): number | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number | null</span>
    <br>
    <p class="param-description">The value of an integer config variable. Returns <code>null</code> if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getI32</code> for any other failure, such as a value that is not a 32-bit integer.</p>
  </li>
</ul>

## findI64 {#findI64}

Find the value of an integer config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
findI64(name: string): number | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number | null</span>
    <br>
    <p class="param-description">The value of an integer config variable. Rounded when beyond<br><code>Number.MAX_SAFE_INTEGER</code>; use <code>getString</code> for the exact value. Returns <code>null</code> if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getI64</code> for any other failure, such as a value that is not an integer.</p>
  </li>
</ul>

## findString {#findString}

Find the value of a string config variable as an owned string.

All config files will be looked into, in the order of their
defined level. A higher level means a higher priority. The
first occurrence of the variable will be returned here.

```ts
findString(name: string): string | null;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string | null</span>
    <br>
    <p class="param-description">The value of a string config variable. Returns <code>null</code> if the variable is not set.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">Throws the same error as <code>getString</code> for any other failure, such as a value that is not valid utf-8.</p>
  </li>
</ul>

## getBool {#getBool}

Get the value of a boolean config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
getBool(name: string): boolean;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">boolean</span>
    <br>
    <p class="param-description">The value of a boolean config variable.</p>
  </li>
</ul>

## getBytes {#getBytes}

Get the value of a string config variable as a byte slice.

```ts
getBytes(name: string): Uint8Array;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Uint8Array</span>
    <br>
    <p class="param-description">The value of a string config variable as a byte slice.</p>
  </li>
</ul>

## getEntry {#getEntry}

Get the entry for a config variable.

```ts
getEntry(name: string): ConfigEntry;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntry</span>
    <br>
    <p class="param-description"><code>ConfigEntry</code> object representing a certain entry owned by a <code>Config</code> instance.</p>
    <ul class="param-ul">
      <li class="param-li">
        <span class="param-name">includeDepth</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
        <br>
        <p class="param-description">Depth of includes where this variable was found</p>
      </li>
      <li class="param-li">
        <span class="param-name">level</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">ConfigLevel</span>
        <br>
        <p class="param-description">The configuration level of this entry.</p>
        <p class="param-description">- <code>ProgramData</code> : System-wide on Windows, for compatibility with portable git.<br>- <code>System</code> : System-wide configuration file. (e.g. <code>/etc/gitconfig</code>)<br>- <code>XDG</code> : XDG-compatible configuration file. (e.g. <code>~/.config/git/config</code>)<br>- <code>Global</code> : User-specific configuration. (e.g. <code>~/.gitconfig</code>)<br>- <code>Local</code> : Repository specific config. (e.g. <code>$PWD/.git/config</code>)<br>- <code>Worktree</code> : Worktree specific configuration file. (e.g. <code>$GIT_DIR/config.worktree</code>)<br>- <code>App</code> : Application specific configuration file.<br>- <code>Highest</code> : Highest level available.</p>
      </li>
      <li class="param-li">
        <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
        <br>
        <p class="param-description">The name of this entry.</p>
      </li>
      <li class="param-li">
        <span class="param-name">value</span><span class="param-type">string</span>
        <br>
        <p class="param-description">The value of this entry. It is left out if the entry has no value, like <code>key</code> without <code>=</code>.</p>
      </li>
    </ul>
  </li>
</ul>

## getI32 {#getI32}

Get the value of an integer config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
getI32(name: string): number;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The value of an integer config variable.</p>
  </li>
</ul>

## getI64 {#getI64}

Get the value of an integer config variable.

All config files will be looked into, in the order of their defined
level. A higher level means a higher priority. The first occurrence of
the variable will be returned here.

```ts
getI64(name: string): number;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">number</span>
    <br>
    <p class="param-description">The value of an integer config variable. Rounded when beyond<br><code>Number.MAX_SAFE_INTEGER</code>; use <code>getString</code> for the exact value.</p>
  </li>
</ul>

## getPath {#getPath}

Get the value of a path config variable.

A leading '~' will be expanded to the global search path (which
defaults to the user's home directory but can be overridden via
[`git_libgit2_opts`][1].

[1]: https://libgit2.org/docs/reference/v1.9.0/common/git_libgit2_opts.html

All config files will be looked into, in the order of their
defined level. A higher level means a higher priority. The
first occurrence of the variable will be returned here.

```ts
getPath(name: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The value of a path config variable.</p>
  </li>
</ul>

## getString {#getString}

Get the value of a string config variable as an owned string.

All config files will be looked into, in the order of their
defined level. A higher level means a higher priority. The
first occurrence of the variable will be returned here.

```ts
getString(name: string): string;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">string</span>
    <br>
    <p class="param-description">The value of a string config variable.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">An error will be returned if the config value is not valid utf-8.</p>
  </li>
</ul>

## multivar {#multivar}

Iterate over the values of a multivar.

```ts
multivar(name: string, regexp?: string): ConfigEntries;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-type">string | null</span>
    <br>
    <p class="param-description">If <code>regexp</code> is provided, then the iterator will only iterate over all values which match the pattern. The regular expression is applied case-sensitively on the value.</p>
  </li>
</ul>

### Returns

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">ConfigEntries</span>
    <br>
    <p class="param-description">An iterator over the <code>ConfigEntry</code> values of a config.</p>
  </li>
</ul>

### Errors

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-type">Error</span>
    <br>
    <p class="param-description">The iterator throws an <code>InvalidUtf8</code> error at a value that is not valid UTF-8. To go on with the values after<br>it, loop over the same iterator again.</p>
  </li>
</ul>

## remove {#remove}

Delete a config variable from the config file with the highest level
(usually the local one).

```ts
remove(name: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
</ul>

## removeMultivar {#removeMultivar}

Remove multivar config variables in the config file with the highest level (usually the
local one).

```ts
removeMultivar(name: string, regexp: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The regular expression is applied case-sensitively on the value.</p>
  </li>
</ul>

## setBool {#setBool}

Set the value of a boolean config variable in the config file with the
highest level (usually the local one).

```ts
setBool(name: string, value: boolean): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">boolean</span>
    <br>
    <p class="param-description">The value of config entry.</p>
  </li>
</ul>

## setI32 {#setI32}

Set the value of an integer config variable in the config file with the
highest level (usually the local one).

```ts
setI32(name: string, value: number): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The value of config entry. A fraction is dropped. Values outside the 32-bit range wrap around without an error; use <code>setI64</code> for them.</p>
  </li>
</ul>

## setI64 {#setI64}

Set the value of an integer config variable in the config file with the
highest level (usually the local one).

```ts
setI64(name: string, value: number): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">number</span>
    <br>
    <p class="param-description">The value of config entry. A fraction is dropped, and <code>NaN</code> and <code>Infinity</code> are stored as 0. Use <code>setString</code> for integers beyond <code>Number.MAX_SAFE_INTEGER</code>.</p>
  </li>
</ul>

## setMultivar {#setMultivar}

Set the value of an multivar config variable in the config file with the
highest level (usually the local one).

```ts
setMultivar(name: string, regexp: string, value: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">regexp</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The regular expression is applied case-sensitively on the value.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The value of config entry.</p>
  </li>
</ul>

## setString {#setString}

Set the value of a string config variable in the config file with the
highest level (usually the local one).

```ts
setString(name: string, value: string): void;
```

### Parameters

<ul class="param-ul">
  <li class="param-li param-li-root">
    <span class="param-name">name</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The name of config entry.</p>
  </li>
  <li class="param-li param-li-root">
    <span class="param-name">value</span><span class="param-required">required</span>&nbsp;·&nbsp;<span class="param-type">string</span>
    <br>
    <p class="param-description">The value of config entry.</p>
  </li>
</ul>
