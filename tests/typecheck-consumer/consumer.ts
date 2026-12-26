// Regression fixture for https://github.com/toss/es-git/issues/215.
//
// Typechecks a small slice of the public API under the exact consumer
// config that surfaced the bug: a plain ES2022 target with skipLibCheck
// disabled. CI runs `tsc -p tests/typecheck-consumer` directly against the
// committed `index.d.ts`, no build step required.
import {
  GitError,
  type GitErrorCode,
  hashObjectOid,
  isGitError,
  isPullConflictError,
  isPushRejectedError,
  openRepository,
  Repository,
} from '../../index.js';

async function main() {
  const repo = await openRepository('.');

  // `GitError` is declared from a `#[napi]` struct and patched to extend `Error`.
  try {
    repo.head();
  } catch (e) {
    if (isGitError(e)) {
      const code: GitErrorCode = e.code;
      const error: Error = e;
      console.error(code, e.errorClass, e.rawCode, e.rawClass, error.message);
    }
    if (e instanceof GitError && e.code === 'UnbornBranch') {
      e.stack;
    }
  }

  // Only `GitError` can be created or extended by the caller.
  class CustomGitError extends GitError {}
  const custom: GitError = new CustomGitError('message');
  // @ts-expect-error only es-git creates repositories
  new Repository();
  const isRepository: boolean = (repo as unknown) instanceof Repository;
  console.error(custom.message, isRepository);

  // `open()` and `sync()` have no options yet, but keep the place for them.
  const submodule = repo.getSubmodule('sub');
  const { signal } = new AbortController();
  await submodule.sync(null, signal);
  await submodule.open(undefined, signal);
  // @ts-expect-error the signal comes second
  await submodule.sync(signal);
  // @ts-expect-error there are no options
  await submodule.open({});

  // These are declared from `#[napi(object)]` structs and patched to extend `Error`.
  try {
    await repo.pull();
  } catch (e) {
    if (isPushRejectedError(e)) {
      const code: 'PushRejected' = e.code;
      const error: Error = e;
      console.error(code, error.message, e.references[0]?.status);
    }
    if (isPullConflictError(e)) {
      const code: 'LocalChangesConflict' | 'IndexConflict' = e.code;
      const conflicts: string[] = e.conflicts;
      const error: Error = e;
      console.error(code, conflicts, error.message);
    }
  }

  // `Branches extends Iterator<...>` failed to typecheck once `Iterator`
  // resolved to the ES2015 interface instead of the esnext class.
  for (const branch of repo.branches()) {
    branch.name;
  }

  // The generated signature referenced `GitReference`, a Rust-only type
  // alias with no corresponding exported class.
  const reference = repo.head();
  repo.getAnnotatedCommitFromReference(reference);

  const names: string[] = [];
  repo.tagForeach((_, name) => {
    names.push(name);
  });
  repo.tagForeach(() => 'stop');
  // @ts-expect-error a tag has nothing below it to skip
  repo.tagForeach(() => 'skip');
  // @ts-expect-error the traversal does not wait for promises
  repo.tagForeach(async () => {});

  const legacyVisit = (): number => 0;
  const tree = reference.peelToTree();
  tree.walk('PreOrder', legacyVisit);
  tree.walk('PreOrder', entry => (entry.type() === 'Tree' ? 'skip' : undefined));
  // @ts-expect-error unknown control value
  tree.walk('PreOrder', () => 'continue');

  const remote = repo.getRemote('origin');
  await remote.push([], {
    callbacks: {
      pushNegotiation: async () => {},
      packProgress: stage => {
        const isAdding: boolean = stage === 'AddingObjects';
        console.log(isAdding);
      },
      // @ts-expect-error returned values are reserved
      updateTips: () => true,
    },
  });

  const bytes = new Uint8Array();
  hashObjectOid('Blob', bytes);
  repo.blameFile('file').buffer(bytes);

  const index = repo.index();
  index.addAll(['*'], { onMatch: legacyVisit });
  index.addAll(['*'], { onMatch: ({ path }) => (path === 'ignored' ? 'skip' : undefined) });
}

void main();
