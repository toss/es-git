# Changelog

## Version v0.8.0

Released on December 25, 2026.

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
