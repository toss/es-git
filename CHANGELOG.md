# Changelog

## Version v1.0.0

Released on December 27, 2026.

This is the first stable release. From now on, a change that breaks the documented behavior needs a new major version. [Compatibility](https://es-git.dev/usage/compatibility.html) says what you can rely on, and lists the exceptions, such as experimental features.

1.0 changes how errors, signatures, options and some return values work, so please read this section before you upgrade. The [migration guide](https://es-git.dev/migration/1.0.html) has the details, with examples.

### Breaking changes

**Changes in behavior that TypeScript may not report**

- `push()` rejects when the remote rejects a reference. Before, it resolved, and only the `pushUpdateReference` callback told you. With `allowRejected: true` it resolves, and the result has the status of every reference.
- `find*` methods return `null` only when what you look for does not exist. For other failures, such as an invalid id or a corrupt object, they throw. Before, they returned `null` for almost any failure.
- `Tree.getPath()` also returns `null` only for a path that is not in the tree, and throws if it cannot read a subtree on the way.
- `blameFile()` throws if `newestCommit` or `oldestCommit` is not an object ID. Before, it ignored the option.
- `worktree.isLocked()` returns a boolean. Before, it returned an object, so `if (worktree.isLocked())` was always true. Use `lockStatus()` for the reason.
- Errors from libgit2 no longer have `class=…; code=…` in their message. Use `code` instead of parsing `message`. Some errors of `pull()` still quote that text.
- Tags, notes, stashes, `Rebase.commit()`, `Commit.amend()` and `Reflog.append()` write the time zone offset of the signature you pass. Before, they wrote `+0000`, so the ids of new objects can differ.
- A signature that you read and pass on, such as `commit.author()`, keeps its time and offset. Before, most methods ignored its `timestamp` and used the current time.
- Passing `timeOptions`, or a `timestamp` or `offset` out of range, throws an `InvalidArg` error, in JavaScript too. `pull()` checks `committer` before it fetches.
- Remote operations wait for the promise that a callback such as `transferProgress` or `pushNegotiation` returns, and fail if it rejects. Before, the promise was ignored. The callbacks for credentials and certificates already worked like this.
- Async functions throw for most known options at the wrong level, such as `credential` next to `fetch` instead of inside it. Before, it was ignored. Names that es-git does not know are still ignored.
- `Index.addAll()` takes names literally with `disablePathspecMatch`. `force` adds ignored files also next to `checkPathspec` or `disablePathspecMatch`. Before, these combinations did not work.
- `index.addAll(['#a'])` stages the file `#a`. Before, it staged every file. Pathspecs that start with `./`, end in whitespace or a backslash, have a line break, or are `!` or `.` also select what they select in git now. This holds for `addAll()`, `updateAll()`, `removeAll()`, diffs, `statuses()` and checkouts. The migration guide lists the remaining differences. A pathspec without a name, such as `''` or `'/'`, selects nothing.
- `cloneRepository()` with `recursive` does not clone a submodule whose `update` setting is `none`, like git. Before, it ignored the setting.
- Initializing a submodule writes an update rule such as `rebase` to `submodule.<name>.update` and keeps an existing rule by default. Before, es-git could write it to a section with a wrong name, such as `[submodule "sub.urlsubmodule.sub"]`. It does not remove such sections from existing repositories; you can delete them. A URL relative to a remote like `git@host:repo.git` keeps the host.
- With `dryRun`, merges, cherry-picks, reverts, checkouts and submodule updates change no files that are checked out. Before, they wrote conflict markers, and removed files with `force`, `removeUntracked` or `removeIgnored`. They can still change the index and the state of the repository, and a submodule update still creates a missing repository.
- `openRebase()`, and `rebase()` without `inMemory`, throw an `InvalidArg` error for `checkoutOptions.dryRun`. Such a rebase could fail before it finished, and could still change files.
- `Config.entries()`, `Config.multivar()`, `Repository.branches()`, `Repository.notes()` and `Index.entries()` throw at an item they cannot return. Before, they ended early without an error.
- `Index.getByPath()` throws for an entry it cannot convert, for example because of an invalid time. Before, it returned `null`.
- A call that is cancelled while it waits in the queue rejects with the reason of its signal, not with an error with the code `Cancelled`.
- Some errors that had the code `GenericFailure` have their own code, such as `InvalidUtf8` or `SignatureNotFound`.
- In a sparse checkout, also one that the git CLI set up, `merge()`, `pull()` and some other methods throw, and checkouts throw with `force` or `recreateMissing`, or if they would change files outside it. The migration guide has the full list.
- `addAll()`, `updateAll()` and `removeAll()` skip files with the skip-worktree bit, and `statuses()` does not report them as deleted. Before, `addAll(['*'])` staged their deletion.

**Changes that TypeScript reports**

- A `Signature` also has an `offset`. To write one, put `timestamp` and `offset` directly on it instead of in `timeOptions`. `createSignature()` takes one object.
- Every async function takes options before the `AbortSignal`: `submodule.open(signal)` becomes `submodule.open(null, signal)`. The boolean arguments of the `Submodule` methods are now options. The old order throws in JavaScript too.
- `cherrypickCommit()` and `revertCommit()` take `mainline` and `mergeOptions` in an options object.
- `len()`, `size()` and the counts of `DiffStats` are numbers, not bigints.
- `IndexEntry.path` is a string. The raw bytes are in `pathBytes`. Bytes that es-git takes or returns are typed as `Uint8Array`.
- `findWorktree()` returns `null` when there is no such worktree.
- The stages of `packProgress` are `'AddingObjects'` and `'Deltafication'`.
- The functions in `callbacks` of remote operations, except `certificateCheck`, must return nothing or a `Promise<void>`: `data => calls.push(data)` needs braces.
- Classes other than `GitError` have private constructors. Calling them always threw. Use `Repository` instead of `InstanceType<typeof Repository>`.
- `Repository.worktrees()` is now `worktreeNames()`, and `PullOptions.signature` is now `committer`.
- `Blame.iterByLine()` and its class `BlameHunksByLine` are gone. It returned the same hunks as `iter()`.
- The options `path`, `trackLinesMovement` and `trackCopies*` of `blameFile()` are gone. They had no effect.
- `skipReuc` of `MergeOptions` is gone. It set `failOnConflict` instead, even if you passed both.
- The names deprecated in 0.8.0 are gone.

### Features

- Errors from libgit2 are thrown as `GitError`, with a `code` such as `'NotFound'` and an `errorClass`. `isGitError()` checks for one.
- When the remote rejects references of a push, the error lists them as `references`. When local changes or conflicts that are already in the index stop a pull, the error lists them as `conflicts`. Check for them with `isPushRejectedError()` and `isPullConflictError()`.
- `fetch()` returns the references it changed, and `push()` returns the status of each reference.
- An `AbortSignal` stops `cloneRepository()`, `fetch()`, `push()`, `pull()`, `Submodule.update()` and `Submodule.clone()` while they run, at the next point where they can stop. Before, it only cancelled calls that had not started. A push that has sent everything can still succeed.
- `Repository.close()` releases the files of a repository once its running operations have finished, also through a `using` declaration. Objects that depend on the repository cannot be used afterwards.
- Sparse checkout in cone mode, through `sparseCheckoutSet()` and related methods, and the `sparseCheckout` option of `cloneRepository()`. `statuses()` and `addAll()`, `updateAll()` and `removeAll()` respect it. This is experimental and can change in a minor version.
- `discoverRepository()` can limit its search, and `defaultBranch()` accepts credentials and proxy options.
- `findTree()` and `getTree()` accept a short id.

### Fixes

- Overlapping calls on one submodule no longer end the process.
- `describe()` throws on a tree or a blob. Before, it could crash.
- Diffs that contain a file mode git does not know are listed. Before, reading them failed.
- `analyzeMerge()` sets `preference.none` when `merge.ff` suggests no preference. Before, it was always `false`.
- `initRepository()` uses `description` also with a template folder.
- `lock()` on a locked worktree says so in the error message.
- On Windows, `openConfig()` reads files that the config includes with a relative path. Before, it left them out without an error if the path had backslashes.
- The index stage `'Any'` matches every stage. `Index.getByPath(path, 'Any')` returns the first entry of the path; before, it found only the "theirs" side of a conflict. `Index.removePath(path, { stage: 'Any' })` removes all stages and does not throw for a path that is not in the index; before, it removed one side of a conflict.
- Diffs with `ignoreFilemode` can be read when a file and a symbolic link replaced each other. `DiffFile.mode()` returns `'Link'` or `'Blob'`. Before, reading them failed.
- On Windows, diffs with paths that are not valid UTF-8 can be read.
- `getMergeBases()` and `getMergeBasesMany()` return an empty array when there is no merge base.
- The certificate check callback gets `hostKeyType: 'Ecdsa521'` for an `ecdsa-sha2-nistp521` host key. Before, it was `'Unknown'`.

### Documentation

- The reference has one page per class instead of one page per method. Old links lead to the new ones.

### All changes

- doc: add missing changes to the migration guide (#311)
- test: cover merges, checkouts and rebases (#310)
- fix: report when merge.ff suggests no preference (#309)
- test: cover branches, revwalks, notes, blame and describe (#308)
- feat: remove options that did not do what they said (#307)
- test: cover submodule clone and pull edge cases (#306)
- fix: select the files that git selects for a pathspec (#305)
- fix: make options do what they say, such as dryRun of checkouts (#304)
- fix: report the type of nistp521 host keys, cover remotes (#303)
- test: cover tree, stash and worktree behavior (#302)
- fix: write the update rule and URL of a submodule like git (#301)
- test: cover commit, tag and reference behavior (#300)
- fix: follow relative includes in openConfig() on Windows, cover config, status and diff (#298)
- fix: correct reference sentences that contradict the code (#299)
- fix: match every stage with the index stage Any (#297)
- test: cover index, repository and sparse checkout behavior (#296)
- fix: honor force and disablePathspecMatch of Index.addAll() (#295)
- fix: skip submodules with update = none in a recursive clone (#294)
- test: cover remote, credential, submodule and tracing behavior (#293)
- test: add mutation tests (#291)
- feat: remove Blame.iterByLine() (#292)
- fix: throw for invalid blame commits and unreadable trees (#290)
- chore: remove unneeded code and comments from src (#289)
- test: repair hollow tests and merge duplicates (#288)
- docs: put the reference of each class on one page (#287)
- docs: explain what stays compatible from 1.0 on (#286)
- feat: add experimental sparse checkout (#281)
- feat!: wait for the promises of remote callbacks (#285)
- feat!: return null from find methods only when nothing is found (#283)
- feat!: take options before the signal and reject misplaced arguments (#282)
- feat!: return the changed references from fetch and rename the last 1.0 names (#284)
- docs: add a guide for migrating to 1.0 (#280)
- fix: list diffs that contain an unknown file mode (#279)
- feat: stop running calls when their signal is aborted (#278)
- feat: add close and using support to Repository (#277)
- fix: throw when describe is called on a tree or a blob (#276)
- chore: let every object share ownership of its repository (#275)
- fix: keep overlapping calls on a submodule from ending the process (#274)
- feat!: remove the names deprecated in 0.8.0 (#273)
- feat!: return numbers, strings and null where they fit (#272)
- feat: add references and conflicts to the errors of push and pull (#271)
- feat!: report references rejected by push and accept options in defaultBranch (#270)
- feat!: throw a typed GitError with a code and an error class (#269)
- feat!: carry the timezone offset on signatures (#246)

## Version v0.8.1

Released on December 31, 2026.

- Fixed the x64 Linux binding (`es-git-linux-x64-gnu`) failing to load on glibc older than 2.38, such as Debian 12 (bookworm), with `undefined symbol: __isoc23_strtoul`. 0.7.0 and 0.8.0 are affected. ([#313](https://github.com/toss/es-git/issues/313))

There are no API changes. We sincerely thank @bboydflo for the report!

## Version v0.8.0

Released on December 25, 2026.

This release adds `pull()` and credential and certificate callbacks. It also fixes several crashes. Some fixes change results that existing code may rely on, so please read the first two sections before you upgrade.

### Important fix: failed submodule clones could delete files

In earlier versions, a clone or submodule update that failed could delete files that had nothing to do with it. Please upgrade if you use any of these:

- `submodule.update()` on a submodule that is not checked out yet, or `cloneRepository()` with `recursive: true`. If the fetch failed, everything in `<current directory>/<submodule path>` was deleted, even when the process ran in another project.
- `submodule.clone()`. If it failed, or if the submodule was already cloned, the files in the submodule's directory were deleted, unsaved work included.
- `cloneRepository()` with a relative path. If the process changed its directory while the clone was running and the clone then failed, the directory with the same name in the new place was deleted.

Now a failed submodule clone or update deletes nothing, and calling it again finishes the work. A failed `cloneRepository()` removes only its own unfinished clone.

If an earlier version already emptied a submodule's directory, `update()` can fail with "attempt to reinitialize". Run `git submodule update --init <path>` once. Do not delete `.git/modules/<path>`, because it can hold commits that you have not pushed.

### Breaking and visible changes

**Most likely to affect you**

- `tagForeach()` throws a `TypeError` when the callback returns a value it does not know, such as a number. For example, `repo.tagForeach((oid, name) => names.push(name))` now throws. Write `(oid, name) => { names.push(name); }` instead. Before, the loop ended after the first tag without an error. A callback that returns nothing now continues. Return `false` or `'stop'` to end the loop. An error thrown in the callback now reaches your code. Before, it ended the loop silently.
- `commit()` keeps the time zone offset of the signature, so the same input can give a different commit id. Before, an author or committer you passed was always written with `+0000`. If you pass a signature without `timeOptions`, the local offset is used. If you pass a `timestamp` without an `offset`, the offset is still `+0000`. Other calls, such as `amend()`, `createTag()` and `Rebase.commit()`, still write `+0000`.
- `diff.print()` includes the `+`, `-` or space at the start of each line. If you added them yourself, remove that code.
- Only `es-git`, `es-git/index.js` and `es-git/package.json` can be imported. `es-git/index` and `es-git/index.d.ts` no longer resolve. Use `es-git` instead.
- Node.js 20 or later is required.

**Commits**

- `commit()` and other calls that take a signature throw when the one you pass is invalid, for example when the name is empty. Before, they used the default signature without telling you.
- One trailing newline is removed from the `signature` of a signed commit. This can also change the commit id.
- Signed commits now move the reference given in `updateRef`. As for unsigned commits, the call throws if the first parent is not the current tip of that reference.

**Submodules**

- The first `update()` or `clone()` of a submodule keeps the files that are already in its directory. If one differs from the file to check out, the call fails and changes no file. Before, ignored files were overwritten, and a file with the same content also made the call fail. Pass `checkout: { force: true }` to overwrite them.
- `update()` creates the submodule's directory if it is missing. Before, it failed.
- `submodules()` leaves out a section of `.gitmodules` that is not a submodule. Before, it ended the process.

**Diff, status and tags**

- `diff.print()` throws when libgit2 cannot read a file. Before, it returned an incomplete patch. Bytes that are not valid UTF-8 are replaced with U+FFFD, and their lines are no longer left out.
- `Status.current` is `true` only for unchanged files. Before, it was always `true`.
- `tagNames()` and `tagForeach()` throw when `packed-refs` is corrupt. Before, they returned no tags.

**Remotes and cancellation**

- An `AbortSignal` that is already aborted now rejects the call with the signal's reason. Before, it was ignored. A value that is not an `AbortSignal` throws.
- Credentials with a missing required field are rejected before connecting, even when the remote does not ask for authentication.
- `http.followRedirects` from git config is used when you do not set `followRedirects`, also when you pass other options.

**TypeScript**

- `CredentialType` has two new values, `CredentialHelper` and `Username`. An exhaustive `switch` needs to handle them.
- The `credential` option can also be a function, and `onMatch` can return more values. This only matters if your code reads these options back.

### Deprecated

The old names still work and will be removed in 1.0.

| Old | New |
|---|---|
| `Repository.headDetached()` | `isHeadDetached()` |
| `Remote.pushurl()` | `pushUrl()` |
| `ReflogEntry.idNew()`, `idOld()` | `newId()`, `oldId()` |
| `Rebase.inmemoryIndex()` | `inMemoryIndex()` |
| `RebaseOptions.inmemory` | `inMemory` |
| `MergeOptions.filFavor` | `fileFavor` |

### Features

- `Repository.pull()` fetches and integrates a branch with a fast-forward, merge or rebase. It follows the git config, and refuses to run when it would lose local changes. As in git, ignored files can be overwritten.
- `credential` accepts a function that is called when the remote asks for authentication. The new `CredentialHelper` type uses the credential helper from git config, and `Username` answers servers that ask for a user name first.
- `callbacks.certificateCheck` lets you accept or reject the certificate or SSH host key of a remote.
- `commitCreateBuffer()` and `commitSigned()` let you sign a commit with your own tool.
- `Index.writeTreeTo(repo)` writes an in-memory index, such as the result of `mergeCommits()`, as a tree.
- `statuses()` accepts options.
- `fetch: { unshallow: true }` downloads the rest of the history of a shallow clone.
- `Revwalk`, `Rebase`, `Tree`, `Index`, `Statuses` and other collections work directly in `for...of`.
- The callbacks of `Tree.walk()` and `onMatch` can return nothing, `'skip'` or `'stop'`.

### Fixes

- Unexpected errors inside the native code are thrown as JavaScript errors. Before, they ended the process. One example is reading the file mode of a status entry when the index has a mode that git does not know.
- A callback that throws in `walk()`, `onMatch` or a remote operation no longer ends the process, and the error reaches your code. The same goes for `walk()` and `onMatch` callbacks that return nothing.
- `Worktree.isLocked()` and `Describe.format()` no longer end the process when a lock reason or a tag or branch name is not valid UTF-8. `isLocked()` replaces the invalid bytes with U+FFFD, and `format()` throws.
- Strings with a NUL character no longer end the process. Options with one throw an `InvalidArg` error, `isValidTagName()` and similar functions return `false`, and `Tree.getName()` and `Index.getByPath()` return `null`. `getByPath()` also returns `null` for `''` and for paths such as `./a`.
- Changing the index while you iterate over it, or inside the `onMatch` callback of `removeAll()`, is safe.
- `tagNames()` and `tagForeach()` leave out only the tags that cannot be read. Before, one broken tag could hide others.
- `stashList()` returns every stash when a message is not valid UTF-8. Before, the list ended early.
- Objects from iterators, and the index and config of a repository, stay valid after the repository object is garbage collected.
- Running several operations on one `Remote` at the same time no longer ends the process or fails at random. Parallel fetches that write the same reference can still fail, because git locks it.
- `checkoutOptions.path` in the options of `rebase()` and `openRebase()` no longer crashes the process.
- One `AbortSignal` can be used for several calls, and your own `onabort` handler is kept.
- Transfer sizes above 4 GiB are reported correctly.
- `findSimilar()` respects `renamesFromRewrites`.
- The type declarations compile with `skipLibCheck` turned off.

### All changes

- fix: stop pull() before it loses local changes (#267)
- fix: keep files in place when a submodule update or clone fails (#266)
- fix: throw errors instead of ending the process on bad input (#265)
- chore!: declare package exports (#264)
- feat: add clearer names for five methods and two options, and Index.writeTreeTo (#263)
- chore(deps): bump the npm_and_yarn group across 2 directories with 4 updates (#234)
- feat: document shallow clone and add an unshallow fetch option (#262)
- fix: handle lock reasons, stash messages and tag names that are not UTF-8 (#260)
- feat: use one set of return values for iteration callbacks (#261)
- feat: add a high-level pull API (#247)
- fix: honor aborted and reused AbortSignals (#259)
- fix: respect http.followRedirects when options are passed (#258)
- fix: stop remote operations from hanging on exit and crashing when they overlap (#256)
- feat: accept credential and certificate check callbacks for remotes (#245)
- docs: document sync and async calls, unsupported features and field contracts (#255)
- fix: throw callback errors instead of aborting the process (#254)
- fix: stop Diff.print from returning incomplete patches (#253)
- fix: regenerate declarations for Diff.print (#251)
- fix: prepend line origin chars in diff.print() output (#213)
- docs: generate llms.txt and llms-full.txt (#243)
- docs: explain how to install binaries for several platforms (#242)
- feat: accept options in statuses (#240)
- fix: report transfer sizes above 4 GiB and reject when a remote callback throws (#239)
- fix: make Revwalk and collections iterable as documented (#238)
- fix: keep the owner alive for items yielded by iterators (#237)
- fix(diff): honor renamesFromRewrites in findSimilar (#236)
- chore(deps): bump the npm_and_yarn group across 2 directories with 12 updates (#228)
- fix: generated declarations fail with skipLibCheck disabled (#227)
- feat(repository)!: expose commit signing buffer APIs (#221)
- fix: require Node.js 20 or later (#222)
- fix: honor updateRef when creating signed commits (#225)
- ci: automate the release and keep the generated binding in sync (#220)
- docs: add missing docs (#210)

We sincerely thank @GiHoon1123, @monotykamary, @poketopa, @xxxxxxjun for their contributions. We appreciate your great efforts!

## Version v0.7.0

Released on May 17th, 2026.

- chore: upgrade vitest 4.1.5 (#205)
- chore: upgrade node version to 24 and drop 18 (#209)
- chore: upgrade biome 2.4.15 (#207)
- chore: upgrade typescript 6.0.3 (#208)
- ci: update ci workflow with using napi cross compilation (#194)
- chore: upgrade yarn 4.14.1 (#206)
- feat: add remote callbacks (#203)
- chore: Ignore todo comment when generating doc reference (#204)
- fix: use timestamp() for IndexEntry to git2::IndexEntry conversion (#201)
- fix: complete truncated doc comment for targetPeel method (#199)
- chore(deps): bump git2 from 0.20.2 to 0.20.4 (#185)
- feat: add worktree feature with tests (#183)
- chore: update GitHub Actions to pinned versions (#186)

We sincerely thank @racgoo, @xxxxxxjun for their contributions. We appreciate your great efforts!

## Version v0.6.0

Released on Dec 30rd, 2025.

- docs: add cherrypick/apply/tracing/attributes/reflog/submodule docs (#182)
- feat: add submodule features (#181)
- feat: add reflog feature with tests (#180)
- chore: upgrade yarn 4.12.0 (#178)
- feat: add git attributes features (#177)
- feat: add git tracing features (#175)
- feat: add git `apply` features (#174)
- feat: add cherry-pick option and methods with tests (#170)
- feat: add describe feature (#167)
- feat: add note feature (#165)
- feat: add commit treeId() method (#163)
- fix: benchmark not worked (#162)
- feat: add commit amend method (#161)
- fix: napi prepublish cli argument (#159)
- fix: napi v3 command changed create-npm-dir -> create-npm-dirs (#157)
- fix: use stable version in build workflow jobs which using docker (#155)
- feat: upgrade napi.rs v3 (#154)

We sincerely thank @racgoo for their contributions. We appreciate your great efforts!

## Version v0.5.0

Released on Oct 22th, 2025.

- ci: oidc (#151)
- feat: implements revert feature (#148)
- feat: add rebase feature (#146)
- fix: jsdoc unmatched parameters (#147)
- feat: add missing `wt_unreaddable` field in status by upgrading git2-rs v0.20.2 (#144)
- feat: implements stash feature (#132)
- fix: resolve clippy lint errors with inline format arguments (#133)

We sincerely thank @other-yuka for their contributions. We appreciate your great efforts!

## Version v0.4.0

Released on June 22th, 2025.

- feat: add merge features (#127)
- feat: add annotated commit feature (#126)
- docs: transform markdown links into html (#124)
- feat: add checkout features (#123)
- chore: upgrade yarn 4.9.1 (#122)
- fix(docs): use yarn dlx for Vercel CLI (#121)

We sincerely thank @other-yuka for their contributions. We appreciate your great efforts!

## Version v0.3.0

Released on April 26th, 2025.

- Add commit signature feature.
- Add git branch feature.
- Add git blame feature.
- Add git ignore feature.
- Add git mailmap feature.
- Benchmark added: `@napi-rs/simple-git`

We sincerely thank @nnnnoel, @other-yuka for their contributions. We appreciate your great efforts!

## Version v0.2.0

Released on April 6th, 2025.

- Added bun installation instructions, fixed some typos and return types, updated sidebar menus on documentation.
- Supports more architectures including `aarch64-pc-windows-msvc`, `aarch64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `armv7-linux-androideabi`, and `aarch64-linux-android`.  

We sincerely thank @gitsunmin, @jsparkdev, @nnnnoel for their contributions. We appreciate your great efforts!

## Version v0.1.0

Initial release. Released on March 25th, 2024.
