import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';
import * as esGit from '../index';
import { openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLOSED = 'the repository is closed';
const CLOSED_CODE = 'RepositoryClosed';

async function runProbe(name: string) {
  const args = ['--expose-gc', path.join(__dirname, 'close-probe.cjs'), name];
  const { stdout } = await promisify(execFile)(process.execPath, [
    ...args,
    await useFixture('commits'),
    await makeTmpDir('close'),
  ]);
  return JSON.parse(stdout);
}

/** A server that never answers, until told to fail the requests it holds. */
async function useSilentServer() {
  const held: http.ServerResponse[] = [];
  let onRequest = () => {};
  const requested = new Promise<void>(resolve => {
    onRequest = resolve;
  });
  const server = http.createServer((_, res) => {
    held.push(res);
    onRequest();
  });
  await new Promise<void>(resolve => server.listen(0, '127.0.0.1', resolve));
  return {
    url: `http://127.0.0.1:${(server.address() as AddressInfo).port}/repo.git`,
    requested,
    fail: () => {
      for (const res of held) {
        res.writeHead(503).end();
      }
      server.close();
    },
  };
}

/** Classes whose instances hold a copy, and work on after the repository is closed. */
const COPIES = new Set([
  'DiffDelta',
  'DiffFile',
  'DiffStats',
  'GitError',
  'Mailmap',
  'ReflogEntry',
  'StashEntry',
  'StatusEntry',
  'TreeEntry',
  'Worktree',
]);

const NOT_USES = new Set<string | symbol>(['constructor', 'close', Symbol.dispose, Symbol.toStringTag]);

const author = { name: 'es-git', email: 'es-git@example.com' };

async function outcomeOf(call: () => unknown) {
  try {
    await call();
    return 'did not fail';
  } catch (e) {
    return (e as { code: string }).code;
  }
}

/** One instance of every class that depends on a repository, all from the same one. */
async function createInstances(): Promise<Record<string, any>> {
  const source = await useFixture('commits');
  const repo = await openRepository(source);
  const oid = repo.revparseSingle('HEAD');
  const commit = repo.getCommit(oid);
  const tree = commit.tree();
  const tag = repo.getTag(repo.createAnnotationTag('v1', repo.getObject(oid), 'message', { tagger: author }));
  repo.note(oid, 'note', { author, committer: author });
  await fs.writeFile(path.join(source, 'first'), 'changed');
  repo.stashSave({ stasher: author });
  await fs.writeFile(path.join(source, 'first'), 'changed');
  const blob = repo.getObject(tree.getName('first')!.id()).peelToBlob();
  const index = repo.index();
  const config = repo.config();
  const statuses = repo.statuses();
  const diff = repo.diffTreeToWorkdir(tree);
  const blame = repo.blameFile('first');
  const reflog = repo.reflog('HEAD');
  const revwalk = repo.revwalk().push(oid);
  const stashes = repo.stashList();
  const rebase = repo.rebase(null, repo.getAnnotatedCommit(commit), null, { inMemory: true });
  return {
    Repository: repo,
    AnnotatedCommit: repo.getAnnotatedCommit(commit),
    Blame: blame,
    BlameHunks: blame.iter(),
    BlameHunksByLine: blame.iterByLine(),
    Blob: blob,
    Branch: repo.getBranch('main', 'Local'),
    Branches: repo.branches(),
    Commit: commit,
    Config: config,
    ConfigEntries: config.entries(),
    Deltas: diff.deltas(),
    Describe: repo.describe({ showCommitOidAsFallback: true }),
    Diff: diff,
    GitObject: repo.getObject(oid),
    Index: index,
    IndexEntries: index.entries(),
    Note: repo.getNote(oid),
    Notes: repo.notes(),
    Rebase: rebase,
    RebaseIter: rebase.iter(),
    Reference: repo.head(),
    Reflog: reflog,
    ReflogIter: reflog.iter(),
    Remote: repo.createRemote('origin', source),
    Revwalk: revwalk,
    RevwalkIter: revwalk.iter(),
    StashList: stashes,
    StashListIter: stashes.iter(),
    Statuses: statuses,
    StatusesIter: statuses.iter(),
    Submodule: repo.submodule(source, 'sub', true),
    Tag: tag,
    Tree: tree,
    TreeIter: tree.iter(),
  };
}

/** Valid arguments for the methods that require some, so that nothing else can fail before the closed state. */
function methodArguments(open: Record<string, any>): Record<string, unknown[]> {
  const oid = open.Commit.id();
  const { Commit, Tree, Diff, Index, Reference, GitObject, AnnotatedCommit } = open;
  const name = ['name'];
  const oneOid = [oid];
  const twoOids = [oid, oid];
  const list = [['*']];
  return {
    'Blame.buffer': [Buffer.from('')],
    'Blame.getHunkByIndex': [0],
    'Blame.getHunkByLine': [1],
    'Branch.rename': name,
    'Branch.setUpstream': name,
    'Commit.authorWithMailmap': [esGit.createMailmapFromBuffer('')],
    'Commit.committerWithMailmap': [esGit.createMailmapFromBuffer('')],
    'Config.findBool': name,
    'Config.findBytes': name,
    'Config.findEntry': name,
    'Config.findI32': name,
    'Config.findI64': name,
    'Config.findString': name,
    'Config.getBool': name,
    'Config.getBytes': name,
    'Config.getEntry': name,
    'Config.getI32': name,
    'Config.getI64': name,
    'Config.getPath': name,
    'Config.getString': name,
    'Config.multivar': name,
    'Config.remove': name,
    'Config.removeMultivar': ['name', '.*'],
    'Config.setBool': ['name', true],
    'Config.setI32': ['name', 1],
    'Config.setI64': ['name', 1],
    'Config.setMultivar': ['name', '.*', 'value'],
    'Config.setString': ['name', 'value'],
    'Diff.merge': [Diff],
    'GitObject.peel': ['Commit'],
    'Index.addAll': list,
    'Index.addPath': name,
    'Index.getByPath': name,
    'Index.removeAll': list,
    'Index.removePath': name,
    'Index.setVersion': [4],
    'Index.updateAll': list,
    'Index.writeTreeTo': [open.Repository],
    'Rebase.commit': [{ committer: author }],
    'Reference.rename': name,
    'Reflog.append': [oid, { ...author, timestamp: 0 }],
    'Reflog.get': [0],
    'Reflog.remove': [0],
    'Remote.fetch': [[]],
    'Remote.push': [[]],
    'Repository.addIgnoreRule': name,
    'Repository.analyzeMerge': [[AnnotatedCommit]],
    'Repository.analyzeMergeForRef': [Reference, [AnnotatedCommit]],
    'Repository.apply': [Diff, 'Both'],
    'Repository.applyToTree': [Tree, Diff],
    'Repository.blameFile': name,
    'Repository.checkoutTree': [GitObject],
    'Repository.cherrypick': [Commit],
    'Repository.cherrypickCommit': [Commit, Commit, 0],
    'Repository.commit': [Tree, 'message'],
    'Repository.commitCreateBuffer': [Tree, 'message'],
    'Repository.commitSigned': ['content', 'signature'],
    'Repository.createAnnotationTag': ['name', GitObject, 'message'],
    'Repository.createBranch': ['name', Commit],
    'Repository.createLightweightTag': ['name', GitObject],
    'Repository.createRemote': ['name', 'url'],
    'Repository.createTag': ['name', GitObject, 'message'],
    'Repository.deleteNote': oneOid,
    'Repository.deleteTag': name,
    'Repository.diffIndexToIndex': [Index, Index],
    'Repository.extractSignature': oneOid,
    'Repository.findBranch': ['name', 'Local'],
    'Repository.findCommit': oneOid,
    'Repository.findNote': oneOid,
    'Repository.findObject': oneOid,
    'Repository.findReference': name,
    'Repository.findRemote': name,
    'Repository.findStatusFile': name,
    'Repository.findSubmodule': name,
    'Repository.findTag': oneOid,
    'Repository.findTree': oneOid,
    'Repository.findWorktree': name,
    'Repository.getAnnotatedCommit': [Commit],
    'Repository.getAnnotatedCommitFromFetchHead': ['name', 'url', oid],
    'Repository.getAnnotatedCommitFromReference': [Reference],
    'Repository.getAttr': ['path', 'name'],
    'Repository.getBranch': ['name', 'Local'],
    'Repository.getCommit': oneOid,
    'Repository.getMergeBase': twoOids,
    'Repository.getMergeBaseMany': [twoOids],
    'Repository.getMergeBaseOctopus': [twoOids],
    'Repository.getMergeBases': twoOids,
    'Repository.getMergeBasesMany': [twoOids],
    'Repository.getNote': oneOid,
    'Repository.getObject': oneOid,
    'Repository.getReference': name,
    'Repository.getRemote': name,
    'Repository.getStatusFile': name,
    'Repository.getSubmodule': name,
    'Repository.getTag': oneOid,
    'Repository.getTree': oneOid,
    'Repository.isPathIgnored': name,
    'Repository.merge': [[AnnotatedCommit]],
    'Repository.mergeCommits': [Commit, Commit],
    'Repository.mergeTrees': [Tree, Tree, Tree],
    'Repository.note': [oid, 'note'],
    'Repository.reflog': name,
    'Repository.reflogDelete': name,
    'Repository.reflogRename': ['name', 'other'],
    'Repository.revert': [Commit],
    'Repository.revertCommit': [Commit, Commit, 0],
    'Repository.revparse': name,
    'Repository.revparseSingle': name,
    'Repository.setHead': name,
    'Repository.setHeadDetached': [Commit],
    'Repository.setHeadDetachedFromAnnotated': [AnnotatedCommit],
    'Repository.sparseCheckoutAdd': [['docs']],
    'Repository.sparseCheckoutSet': [['docs']],
    'Repository.stashApply': [0],
    'Repository.stashDrop': [0],
    'Repository.stashPop': [0],
    'Repository.statusShouldIgnore': name,
    'Repository.submodule': ['url', 'path'],
    'Repository.submoduleSetBranch': ['name', 'main'],
    'Repository.submoduleSetIgnore': ['name', 'None'],
    'Repository.submoduleSetUpdate': ['name', 'None'],
    'Repository.submoduleSetUrl': ['name', 'url'],
    'Repository.submoduleStatus': ['name', 'None'],
    'Repository.tagForeach': [() => true],
    'Repository.worktree': ['name', 'path'],
    'Revwalk.hide': oneOid,
    'Revwalk.hideGlob': ['*'],
    'Revwalk.hideRef': name,
    'Revwalk.push': oneOid,
    'Revwalk.pushGlob': ['*'],
    'Revwalk.pushRange': ['a..b'],
    'Revwalk.pushRef': name,
    'Revwalk.setSorting': [0],
    'StashList.get': [0],
    'Statuses.get': [0],
    'Tree.get': [0],
    'Tree.getId': oneOid,
    'Tree.getName': name,
    'Tree.getPath': name,
    'Tree.walk': ['PreOrder', () => 0],
  };
}

describe('close', () => {
  it('fails every method of the repository and of the objects that depend on it', async () => {
    const closed = await createInstances();
    const open = await createInstances();
    const args = methodArguments(open);
    closed.Repository.close();
    closed.Repository.close();

    const classes = Object.entries(esGit)
      .filter(([name, x]) => typeof x === 'function' && /^[A-Z]/.test(name) && !name.endsWith('Task'))
      .map(([name]) => name);
    const unknown = classes.filter(name => !(name in closed) && !COPIES.has(name));
    expect(unknown, 'add these classes to createInstances() or COPIES').toEqual([]);

    const outcomes: Record<string, string> = {};
    const expected: Record<string, string> = {};
    for (const [name, instance] of Object.entries(closed)) {
      expect(instance, name).toBeInstanceOf((esGit as any)[name]);
      const methods = new Set(Reflect.ownKeys(Object.getPrototypeOf(instance)).filter(x => !NOT_USES.has(x)));
      if (typeof instance.next === 'function') {
        methods.add('next');
      }
      for (const method of methods) {
        const key = `${name}.${String(method)}`;
        expected[key] = CLOSED_CODE;
        outcomes[key] = await outcomeOf(() => instance[method](...(args[key] ?? [])));
      }
    }
    expect(outcomes).toEqual(expected);
  });

  it('is what `Symbol.dispose` does', async () => {
    const repo = await openRepository(await useFixture('commits'));
    repo[Symbol.dispose]();
    expect(() => repo.path()).toThrow(CLOSED);
  });

  it('leaves a mailmap usable', async () => {
    const dir = await useFixture('commits');
    await fs.writeFile(path.join(dir, '.mailmap'), 'New <new@example.com> <old@example.com>\n');
    const repo = await openRepository(dir);
    const mailmap = repo.mailmap()!;
    repo.close();
    expect(mailmap.resolveSignature({ name: 'Old', email: 'old@example.com' })).toMatchObject({
      name: 'New',
      email: 'new@example.com',
    });
  });

  it('comes before a signal that is already aborted', async () => {
    const repo = await openRepository(await useFixture('commits'));
    repo.close();
    await expect(repo.pull(null, AbortSignal.abort())).rejects.toMatchObject({ code: CLOSED_CODE });
  });

  it('lets the method whose callback closes the repository finish', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const tree = repo.head().peelToTree();
    const count = tree.len();
    const names: string[] = [];

    tree.walk('PreOrder', entry => {
      repo.close();
      names.push(entry.name());
      return 0;
    });

    expect(names.length).toBeGreaterThanOrEqual(count);
    expect(count).toBeGreaterThan(1);
    expect(() => tree.len()).toThrow(CLOSED);
  });

  it('lets `removeAll()` finish when its callback closes the repository', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const index = repo.index();
    const paths = [...index].map(entry => entry.path);
    const matched: string[] = [];

    index.removeAll(['*'], {
      onMatch: ({ path }) => {
        repo.close();
        matched.push(path);
      },
    });

    expect(paths.length).toBeGreaterThan(1);
    expect(matched).toEqual(paths);
    expect(() => index.count()).toThrow(CLOSED);
  });

  it('lets a running fetch finish before freeing the repository', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const server = await useSilentServer();
    const fetched = repo.createRemote('origin', server.url).fetch([]);
    await server.requested;

    repo.close();
    expect(() => repo.path()).toThrow(CLOSED);
    server.fail();

    await expect(fetched).rejects.toThrow('503');
  });

  it('releases files while objects are still referenced, so that the directory can be removed', async () => {
    const { counts } = await runProbe('release');
    expect(Object.keys(counts)).toEqual(['directly', 'duringFetch', 'inCallback']);
    for (const [way, { opened, left }] of Object.entries<{ opened: number; left: number }>(counts)) {
      expect(left, way).toBe(0);
      if (!isTarget('win32')) {
        expect(opened, way).toBeGreaterThan(0);
      }
    }
  });

  it('leaves an index that exists only in memory usable', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const head = repo.getCommit(repo.head().target()!);
    const tree = head.tree();
    const rebase = repo.rebase(null, repo.getAnnotatedCommit(repo.getCommit(repo.revparseSingle('HEAD~1'))), null, {
      inMemory: true,
    });
    rebase.next();
    const indexes = [repo.mergeTrees(tree, tree, tree), rebase.inMemoryIndex()];
    const paths = indexes.map(index => [...index].map(entry => entry.path));
    repo.close();

    expect(paths[0]).toContain('first');
    expect(indexes.map(index => [...index].map(entry => entry.path))).toEqual(paths);
  });
});

it('does not crash when many objects of one repository are collected at once', async () => {
  const { created, collected } = await runProbe('objects');
  expect(collected).toBeGreaterThan(created / 2);
});
