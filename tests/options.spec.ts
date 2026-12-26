import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  type CheckoutOptions,
  cloneRepository,
  type DefaultBranchOptions,
  discoverRepository,
  type FetchOptions,
  type FetchRemoteOptions,
  initRepository,
  type MergeOptions,
  openRepository,
  type PullOptions,
  type PushOptions,
  type RemoteCallbacks,
  type RepositoryCloneOptions,
  type SubmoduleUpdateOptions,
} from '../index';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

type Call = (options?: any, signal?: any) => Promise<unknown>;

async function setup() {
  const source = await useFixture('commits');
  const repo = await openRepository(await useFixture('commits'));
  const remote = repo.createRemote('origin', source);
  const submodule = repo.submodule(source, 'sub', true);
  const target = path.join(await makeTmpDir('options'), 'target');
  const calls = {
    initRepository: (...args) => initRepository(target, ...args),
    openRepository: (...args) => openRepository(source, ...args),
    discoverRepository: (...args) => discoverRepository(source, ...args),
    cloneRepository: (...args) => cloneRepository(source, target, ...args),
    pull: (...args) => repo.pull(...args),
    fetch: (...args) => remote.fetch([], ...args),
    push: (...args) => remote.push(['refs/heads/main'], ...args),
    prune: (...args) => remote.prune(...args),
    defaultBranch: (...args) => remote.defaultBranch(...args),
    submoduleInit: (...args) => submodule.init(...args),
    submoduleRepoInit: (...args) => submodule.repoInit(...args),
    submoduleOpen: (...args) => submodule.open(...args),
    submoduleReload: (...args) => submodule.reload(...args),
    submoduleSync: (...args) => submodule.sync(...args),
    submoduleUpdate: (...args) => submodule.update(...args),
    submoduleClone: (...args) => submodule.clone(...args),
  } satisfies Record<string, Call>;
  return calls as Record<keyof typeof calls, Call>;
}

const invalidArg = (message: string) =>
  expect.objectContaining({ code: 'InvalidArg', message: expect.stringContaining(message) });

/** The options of one object: `true`, or the options below it. */
interface Level {
  [option: string]: true | Level;
}

// `Record<keyof T, …>` makes the type check fail when an option is added to `T` but not here.
// `ProxyOptions` is left empty, because its names are not refused elsewhere.
const proxy: Level = {};
const callbacks: Record<keyof RemoteCallbacks, true> = {
  transferProgress: true,
  sidebandProgress: true,
  updateTips: true,
  certificateCheck: true,
  pushUpdateReference: true,
  pushTransferProgress: true,
  packProgress: true,
  pushNegotiation: true,
};
const fetchOptions: Record<keyof FetchOptions, true | Level> = {
  credential: true,
  callbacks,
  proxy,
  prune: true,
  depth: true,
  unshallow: true,
  downloadTags: true,
  followRedirects: true,
  customHeaders: true,
};
const checkoutOptions: Record<keyof CheckoutOptions, true> = {
  dryRun: true,
  force: true,
  safe: true,
  recreateMissing: true,
  allowConflicts: true,
  removeUntracked: true,
  removeIgnored: true,
  updateOnly: true,
  updateIndex: true,
  refresh: true,
  skipUnmerged: true,
  useOurs: true,
  useTheirs: true,
  overwriteIgnored: true,
  conflictStyleMerge: true,
  conflictStyleDiff3: true,
  disablePathspecMatch: true,
  disableFilters: true,
  dirPerm: true,
  filePerm: true,
  path: true,
  targetDir: true,
  ancestorLabel: true,
  ourLabel: true,
  theirLabel: true,
};
const mergeOptions: Record<keyof MergeOptions, true> = {
  findRenames: true,
  failOnConflict: true,
  skipReuc: true,
  noRecursive: true,
  renameThreshold: true,
  targetLimit: true,
  recursionLimit: true,
  fileFavor: true,
  standardStyle: true,
  diff3Style: true,
  simplifyAlnum: true,
  ignoreWhitespace: true,
  ignoreWhitespaceChange: true,
  ignoreWhitespaceEol: true,
  patience: true,
  minimal: true,
};
const cloneOptions: Record<keyof RepositoryCloneOptions, true | Level> = {
  bare: true,
  branch: true,
  recursive: true,
  sparseCheckout: true,
  fetch: fetchOptions,
};
const pullOptions: Record<keyof PullOptions, true | Level> = {
  remote: true,
  branch: true,
  strategy: true,
  committer: true,
  fetch: fetchOptions,
  mergeOptions,
};
const fetchRemoteOptions: Record<keyof FetchRemoteOptions, true | Level> = { reflogMsg: true, fetch: fetchOptions };
const pushOptions: Record<keyof PushOptions, true | Level> = {
  credential: true,
  pbParallelism: true,
  followRedirects: true,
  customHeaders: true,
  remoteOptions: true,
  allowRejected: true,
  callbacks,
  proxy,
};
const defaultBranchOptions: Record<keyof DefaultBranchOptions, true | Level> = { credential: true, callbacks, proxy };
const submoduleUpdateOptions: Record<keyof SubmoduleUpdateOptions, true | Level> = {
  allowFetch: true,
  init: true,
  fetch: fetchOptions,
  checkout: checkoutOptions,
};
const submoduleCloneOptions: Level = { fetch: fetchOptions, checkout: checkoutOptions };

function levelsOf(level: Level, parents: string[] = []): { level: Level; parents: string[] }[] {
  const nested = Object.entries(level).flatMap(([option, x]) => (x === true ? [] : levelsOf(x, [...parents, option])));
  return [{ level, parents }, ...nested];
}

const nest = (parents: string[], options: object) => parents.reduceRight((x, parent) => ({ [parent]: x }), options);

describe('options of async functions', () => {
  it('refuses an AbortSignal in place of the options', async () => {
    const { signal } = new AbortController();
    for (const [name, call] of Object.entries(await setup())) {
      expect(() => call(signal), name).toThrow(invalidArg('pass the AbortSignal as the next argument'));
    }
  });

  it('refuses a signal inside the options', async () => {
    const { signal } = new AbortController();
    for (const [name, call] of Object.entries(await setup())) {
      expect(() => call({ signal }), name).toThrow(invalidArg('pass the AbortSignal as the last argument'));
    }
  });

  it('refuses options in place of the AbortSignal', async () => {
    for (const [name, call] of Object.entries(await setup())) {
      expect(() => call(null, {}), name).toThrow(invalidArg('options go in the argument before it'));
    }
  });

  it.each([
    ['submoduleInit', '{ overwrite: true }'],
    ['submoduleRepoInit', '{ useGitlink: true }'],
    ['submoduleReload', '{ force: true }'],
    ['submoduleUpdate', '{ init: true }'],
    ['submoduleClone', 'an options object, but received Boolean'],
    ['openRepository', 'an options object, but received Boolean'],
    ['submoduleOpen', 'pass `null` in their place'],
    ['submoduleSync', 'pass `null` in their place'],
  ] as const)('refuses a boolean in place of the options of %s', async (name, expected) => {
    const calls = await setup();
    expect(() => calls[name](true)).toThrow(invalidArg(expected));
  });

  it.each([
    ['cloneRepository', cloneOptions],
    ['pull', pullOptions],
    ['fetch', fetchRemoteOptions],
    ['push', pushOptions],
    ['defaultBranch', defaultBranchOptions],
    ['submoduleUpdate', submoduleUpdateOptions],
    ['submoduleClone', submoduleCloneOptions],
  ] as const)('%s refuses a signal and the options of the other levels at each level', async (name, tree) => {
    const calls = await setup();
    const levels = levelsOf(tree);
    for (const { level, parents } of levels) {
      const place = [...parents, 'signal'].join('.');
      expect(() => calls[name](nest(parents, { signal: true })), place).toThrow(
        invalidArg(`\`${place}\` is not an option`)
      );
      for (const other of levels) {
        const owner = other.parents.length > 0 ? `\`${other.parents.join('.')}\`` : 'the outermost object';
        for (const option of Object.keys(other.level).filter(x => !(x in level))) {
          expect(() => calls[name](nest(parents, { [option]: true })), [...parents, option].join('.')).toThrow(
            invalidArg(`\`${option}\` is an option of ${owner}`)
          );
        }
      }
    }
  });

  it('shows where a misplaced option goes', async () => {
    const calls = await setup();
    expect(() => calls.fetch({ certificateCheck: true })).toThrow(
      invalidArg('pass it as `{ fetch: { callbacks: { certificateCheck } } }`')
    );
  });

  it('refuses the former arguments of submodule.update()', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const submodule = repo.submodule('file:///nowhere', 'sub', true);
    const update = submodule.update.bind(submodule) as (...args: unknown[]) => Promise<void>;
    expect(() => update(null, null, new AbortController().signal)).toThrow(
      invalidArg('the AbortSignal is the second argument')
    );
  });

  it('takes an object for a signal only if it can be listened to', async () => {
    const target = await useFixture('commits');
    const options = { noSearch: true, aborted: false };
    await expect(openRepository(target, options)).resolves.toBeDefined();

    const reason = new Error('stopped');
    const polyfill = {
      aborted: true,
      reason,
      addEventListener() {},
      removeEventListener() {},
    } as unknown as AbortSignal;
    await expect(openRepository(target, null, polyfill)).rejects.toBe(reason);
    expect(() => openRepository(target, polyfill as object)).toThrow(
      invalidArg('pass the AbortSignal as the next argument')
    );
  });

  it('accepts a misplaced option that is null or undefined', async () => {
    const calls = await setup();
    await expect(calls.fetch({ credential: undefined, depth: null, signal: null })).resolves.toHaveProperty(
      'references'
    );
    await expect(calls.fetch({ signal: undefined })).resolves.toHaveProperty('references');
  });

  it('accepts an object of the caller that has a url and auto of its own', async () => {
    const calls = await setup();
    await expect(calls.cloneRepository({ url: 'https://example.com', auto: true, bare: true })).resolves.toBeDefined();
  });
});
