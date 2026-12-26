# Compatibility

This page says what your code can rely on from es-git 1.0 on, and what can change without a new major version.

## Versions

es-git follows [semantic versioning](https://semver.org). A change that breaks code which uses the documented API as this page describes comes only in a major version. Behavior that contradicts the documentation can be corrected in any version.

A minor version can add:

- functions, methods and options
- fields in result objects and in the arguments of callbacks
- values in unions such as `GitErrorCode`, `PullStatus` or `DeltaType`
- a result to a method that returns nothing today

So keep a default branch when you switch on a union, and do not make TypeScript check that every value is handled:

```ts
const { status } = await repo.pull();
switch (status) {
  case 'UpToDate':
    break;
  case 'Conflict':
    console.log('Resolve the conflicts first');
    break;
  default:
    console.log(`Pulled: ${status}`);
}
```

Do not compare a whole result with an exact object either. Read the fields you need.

## Errors

Use `code` to tell errors apart, and [`isGitError()`](../reference/Error/isGitError.md), [`isPushRejectedError()`](../reference/Error/isPushRejectedError.md) and [`isPullConflictError()`](../reference/Error/isPullConflictError.md) before you read the other fields. `message` is for people. It can change in any version, so do not parse it.

Most codes of a `GitError` come from libgit2. After an update of libgit2 in a minor version, the same failure can have another code. The release notes say so when that happens.

Three values mean that nothing more precise is known: the codes `'GenericError'` and `'GenericFailure'`, and the `errorClass` `'None'`. A minor version can give such an error a more precise value. Do not write code that depends on getting one of these three.

See [Error Handling](./error-handling.md) for the list of codes.

## Options

es-git ignores an option whose name it does not know. Do not rely on that: a later version may throw, or give the name a meaning.

The functions that return a promise already throw an `InvalidArg` error for a known option at the wrong level, such as `credential` next to `fetch` instead of inside it. The `url` and `auto` of `proxy` are an exception: they are ignored there. See [Options and the Signal](./async.md#options-and-the-signal).

## Supported Versions

| | Oldest version | Can be raised in |
| --- | --- | --- |
| Node.js | 20 | a major version |
| TypeScript | 5.2 | a minor version |
| `@types/node` | 20, with its latest update | a minor version |

A `using` declaration works in Node.js 24 or later. If TypeScript compiles it to older syntax, it works from Node.js 20.4. Otherwise call [`close()`](../reference/Repository/Methods/close.md).

## Types

Only es-git creates its objects. Do not construct, extend or implement its classes: a new method would break your class. If a function of yours needs only a part of a class, ask for that part. A test can then pass a plain object:

```ts
import type { Repository } from 'es-git';

export function isIdle(repo: Pick<Repository, 'state'>) {
  return repo.state() === 'Clean';
}

isIdle({ state: () => 'Clean' });
```

Use only what the types declare. The package also exports objects such as `ObjectType` and `FetchRemoteTask` at runtime. They are not part of the API. Write the string, such as `'Commit'`, instead.

## Object IDs

An object ID is a string of hexadecimal digits. Compare it, store it and pass it back to es-git, but do not rely on its length.

## Sync Methods and Callbacks

A synchronous method stays synchronous. If it gets an asynchronous variant, that has a name of its own. [Sync and Async Calls](./async.md) lists which calls return a promise.

Return from a callback only what its type allows. Every other value is reserved, even where es-git ignores it today.

## Experimental Features

Anything marked `@experimental` in the types and in the reference can change or go away in a minor version. For now, that is [sparse checkout](./sparse-checkout.md):

- [`sparseCheckoutSet()`](../reference/Repository/Methods/sparseCheckoutSet.md), [`sparseCheckoutAdd()`](../reference/Repository/Methods/sparseCheckoutAdd.md), [`sparseCheckoutReapply()`](../reference/Repository/Methods/sparseCheckoutReapply.md), [`sparseCheckoutDisable()`](../reference/Repository/Methods/sparseCheckoutDisable.md), [`sparseCheckoutList()`](../reference/Repository/Methods/sparseCheckoutList.md) and [`isSparseCheckout()`](../reference/Repository/Methods/isSparseCheckout.md), and what they return
- the `sparseCheckout` option of [`cloneRepository()`](../reference/Repository/cloneRepository.md)
- the error code `'SparseCheckout'`, and which other methods throw it in a sparse checkout

## What Is Not Promised

- **Where an abort stops.** [The guide](./async.md#cancelling-with-an-abortsignal) says what an aborted call can leave behind, but not at which step it stops.
- **How often a callback runs.** Progress callbacks can run more or less often than today.
- **The order of a list**, unless its reference page states one. Sort the list if the order matters to you.
- **libgit2.** Any version of es-git can come with another libgit2, and what libgit2 decides on its own can change with it.

## Using a Repository at the Same Time

Some calls work on another thread while your JavaScript goes on. Until their promise settles:

- `pull()`: do not use that `Repository` at all. See [`pull()`](../reference/Repository/Methods/pull.md).
- `fetch()`, `push()`, `prune()` and `defaultBranch()`: do not change the config of the repository. See [Fetching from a Remote](./remote.md#fetching-from-a-remote).

es-git objects cannot be sent to a `Worker`. Open the repository again there, as in [Sync and Async Calls](./async.md#synchronous-calls-block-the-event-loop).
