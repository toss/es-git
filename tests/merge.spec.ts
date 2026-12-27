import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type Index, initRepository, type MergeOptions, openRepository, type Repository, type Tree } from '../index';
import { commitFiles, signature, switchBranch, useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

async function openEmpty() {
  const p = await useFixture('empty');
  const repo = await openRepository(p);
  repo.config().setBool('core.autocrlf', false);
  return { p, repo };
}

/** A tree of exactly `files`. */
async function createTree(repo: Repository, files: Record<string, string>): Promise<Tree> {
  repo.index().removeAll(['*']);
  return repo.getCommit(await commitFiles(repo, files, 'tree', { parents: [] })).tree();
}

const contentOf = (repo: Repository, index: Index, name: string) =>
  Buffer.from(repo.getObject(index.getByPath(name)!.id).peelToBlob().content()).toString();

const pathsOf = (index: Index) => [...new Set([...index.entries()].map(entry => entry.path))];

/** `main` and `topic` change the same line of `file`. HEAD is on `main`. */
async function createConflict() {
  const { p, repo } = await openEmpty();
  const base = await commitFiles(repo, { file: '1\n2\n3\n' }, 'base');
  const topic = await commitFiles(repo, { file: '1\ntheirs\n3\n' }, 'theirs', { parents: [base] });
  repo.createBranch('topic', repo.getCommit(topic));
  const main = await commitFiles(repo, { file: '1\nours\n3\n' }, 'ours');
  const annotated = repo.getAnnotatedCommitFromReference(repo.getReference('refs/heads/topic'));
  const readFile = () => fs.readFile(path.join(p, 'file'), 'utf8');
  return { p, repo, main, topic, annotated, readFile };
}

describe('merge', () => {
  it('get merge base', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const base = await commitFiles(repo, {}, 'base');
    const [a, b, c] = [
      await commitFiles(repo, { a: 'A' }, 'a', { parents: [base] }),
      await commitFiles(repo, { b: 'B' }, 'b', { parents: [base] }),
      await commitFiles(repo, { c: 'C' }, 'c', { parents: [base] }),
    ];

    expect(repo.getMergeBase(a, b)).toEqual(base);
    expect(repo.getMergeBaseMany([a, b, c])).toEqual(base);
    expect(repo.getMergeBaseOctopus([a, b, c])).toEqual(base);
  });

  it('has no merge base for commits without a common ancestor', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const tree = repo.getTree(repo.index().writeTree());
    const one = repo.head().target()!;
    const two = repo.commit(tree, 'other root', { author: signature, committer: signature, parents: [] });

    expect(repo.getMergeBases(one, two)).toEqual([]);
    expect(repo.getMergeBasesMany([one, two])).toEqual([]);
    const notFound = expect.objectContaining({ code: 'NotFound', errorClass: 'Merge' });
    expect(() => repo.getMergeBase(one, two)).toThrowError(notFound);
    expect(() => repo.getMergeBaseMany([one, two])).toThrowError(notFound);
    expect(() => repo.getMergeBaseOctopus([one, two])).toThrowError(notFound);

    const missing = 'd'.repeat(40);
    const missingCommit = expect.objectContaining({ code: 'GenericError', errorClass: 'Odb' });
    expect(() => repo.getMergeBases(one, missing)).toThrowError(missingCommit);
    expect(() => repo.getMergeBasesMany([one, missing])).toThrowError(missingCommit);
  });

  it('analyze merge fast-forward', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const head = repo.head().target()!;
    const ahead = await commitFiles(repo, {}, 'ahead', { parents: [head] });

    const analyze = (oid: string) =>
      repo.analyzeMergeForRef(repo.getReference('refs/heads/main'), [repo.getAnnotatedCommit(repo.getCommit(oid))])
        .analysis;

    expect(analyze(ahead)).toMatchObject({ fastForward: true, upToDate: false });
    expect(analyze(head)).toMatchObject({ fastForward: false, upToDate: true });
  });

  it.each([
    [undefined, { none: true, noFastForward: false, fastForwardOnly: false }],
    ['true', { none: true, noFastForward: false, fastForwardOnly: false }],
    ['false', { none: false, noFastForward: true, fastForwardOnly: false }],
    ['only', { none: false, noFastForward: false, fastForwardOnly: true }],
  ])('analyzes the preference with merge.ff %s', async (ff, preference) => {
    const repo = await openRepository(await useFixture('commits'));
    if (ff != null) {
      repo.config().setString('merge.ff', ff);
    }
    const head = repo.getAnnotatedCommit(repo.getCommit(repo.head().target()!));
    expect(repo.analyzeMerge([head]).preference).toEqual(preference);
  });

  it('mergeCommits throws on a conflict only with failOnConflict', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const base = repo.head().target()!;
    const ours = repo.getCommit(await commitFiles(repo, { first: 'ours' }, 'ours', { parents: [base] }));
    const theirs = repo.getCommit(await commitFiles(repo, { first: 'theirs' }, 'theirs', { parents: [base] }));

    expect(repo.mergeCommits(ours, theirs).hasConflicts()).toBe(true);
    expect(() => repo.mergeCommits(ours, theirs, { failOnConflict: true })).toThrowError(
      expect.objectContaining({ code: 'MergeConflict' })
    );
  });

  // ---2---1---A
  //     \\   \\--B
  //      C
  it('compares the first commit with a merge of the others, unless it is for an octopus merge', async () => {
    const { repo } = await openEmpty();
    const commit = (name: string, parents: string[]) => commitFiles(repo, {}, name, { parents });
    const two = await commit('2', []);
    const one = await commit('1', [two]);
    const [a, b, c] = [await commit('A', [one]), await commit('B', [one]), await commit('C', [two])];
    expect(repo.getMergeBaseMany([a, c, b])).toBe(one);
    expect(repo.getMergeBasesMany([a, c, b])).toEqual([one]);
    expect(repo.getMergeBaseOctopus([a, b, c])).toBe(two);
  });

  it('finds every merge base of a criss-cross merge', async () => {
    const { repo } = await openEmpty();
    const head = repo.head().target()!;
    const [a, b] = [
      await commitFiles(repo, {}, 'a', { parents: [head] }),
      await commitFiles(repo, {}, 'b', { parents: [head] }),
    ];
    const one = await commitFiles(repo, {}, 'one', { parents: [a, b] });
    const two = await commitFiles(repo, {}, 'two', { parents: [b, a] });
    expect(repo.getMergeBases(one, two).sort()).toEqual([a, b].sort());
    expect(repo.getMergeBasesMany([one, two]).sort()).toEqual([a, b].sort());
  });

  it('analyzes diverged branches', async () => {
    const { repo, annotated } = await createConflict();
    const { analysis } = repo.analyzeMerge([annotated]);
    expect(analysis).toMatchObject({ normal: true, upToDate: false, fastForward: false, unborn: false });
  });

  it('analyzes a merge into an unborn branch', async () => {
    const repo = await initRepository(await makeTmpDir('merge-unborn'));
    const tree = repo.getTree(repo.index().writeTree());
    const oid = repo.commit(tree, 'root', { author: signature, committer: signature, parents: [] });
    const { analysis } = repo.analyzeMerge([repo.getAnnotatedCommit(repo.getCommit(oid))]);
    expect(analysis).toMatchObject({ unborn: true, normal: false });
  });

  it('merges into the working directory and the index and waits for a commit', async () => {
    const { p, repo } = await openEmpty();
    const base = repo.head().target()!;
    switchBranch(repo, 'topic', base);
    const topic = await commitFiles(repo, { theirs: 'theirs' });
    switchBranch(repo, 'main');
    const main = await commitFiles(repo, { ours: 'ours' });

    repo.merge([repo.getAnnotatedCommit(repo.getCommit(topic))]);

    const files = ['ours', 'theirs'];
    const contents = await Promise.all(files.map(name => fs.readFile(path.join(p, name), 'utf8')));
    expect(contents).toEqual(files);
    expect(pathsOf(repo.index())).toEqual(files);
    expect(repo.head().target()).toBe(main);
    expect(repo.state()).toBe('Merge');
    expect(await fs.readFile(path.join(p, '.git', 'MERGE_HEAD'), 'utf8')).toBe(`${topic}\n`);
    repo.cleanupState();
    expect(repo.state()).toBe('Clean');
  });

  it('merge() writes a conflict as its checkout options say', async () => {
    const { repo, annotated, readFile } = await createConflict();
    const labels = { ancestorLabel: 'A', ourLabel: 'O', theirLabel: 'T' };
    repo.merge([annotated], null, { conflictStyleDiff3: true, ...labels });
    expect(await readFile()).toBe('1\n<<<<<<< O\nours\n||||||| A\n2\n=======\ntheirs\n>>>>>>> T\n3\n');
    expect(repo.index().hasConflicts()).toBe(true);
  });

  it('takes the lines of both sides with the file favor Union', async () => {
    const { repo, main, topic } = await createConflict();
    const index = repo.mergeCommits(repo.getCommit(main), repo.getCommit(topic), { fileFavor: 'Union' });
    expect(index.hasConflicts()).toBe(false);
    expect(['1\nours\ntheirs\n3\n', '1\ntheirs\nours\n3\n']).toContain(contentOf(repo, index, 'file'));
  });

  it.each([
    ['ignoreWhitespace', ['ab', 'a   b', 'a b  ']],
    ['ignoreWhitespaceChange', ['a   b', 'a b  ']],
    ['ignoreWhitespaceEol', ['a b  ']],
  ] as const)('with %s the line `a b` has no conflict only with %j', async (option, ignored) => {
    const { repo } = await openEmpty();
    const base = await createTree(repo, { file: '1\n2\n3\n' });
    const ours = await createTree(repo, { file: '1\na b\n3\n' });
    const merges: string[] = [];
    for (const line of ['ab', 'a   b', 'a b  ']) {
      const theirs = await createTree(repo, { file: `1\n${line}\n3\n` });
      const merged = repo.mergeTrees(base, ours, theirs, { [option]: true });
      if (!merged.hasConflicts()) {
        expect(['1\na b\n3\n', `1\n${line}\n3\n`]).toContain(contentOf(repo, merged, 'file'));
        merges.push(line);
      }
    }
    expect(merges).toEqual(ignored);
  });

  it('keeps the changes around lines without letters apart unless simplifyAlnum is set', async () => {
    const { repo } = await openEmpty();
    const between = ';\n'.repeat(4);
    const base = await createTree(repo, { file: `1\n${between}2\n` });
    const ours = await createTree(repo, { file: `ours 1\n${between}ours 2\n` });
    const theirs = await createTree(repo, { file: `theirs 1\n${between}theirs 2\n` });
    const merge = (simplifyAlnum: boolean) =>
      contentOf(repo, repo.mergeTrees(base, ours, theirs, { fileFavor: 'Union', simplifyAlnum }), 'file');
    const separate = merge(false).split(between);
    expect(separate.map(region => region.trimEnd().split('\n').sort())).toEqual([
      ['ours 1', 'theirs 1'],
      ['ours 2', 'theirs 2'],
    ]);
    const [our, their] = ['ours', 'theirs'].map(side => `${side} 1\n${between}${side} 2\n`);
    expect([`${our}${their}`, `${their}${our}`]).toContain(merge(true));
  });

  describe('of a renamed file with a changed one', () => {
    const lines = (word: string) => Array.from({ length: 10 }, (_, i) => `${word} ${i}\n`);

    it('changes the file under its new name, unless findRenames is off', async () => {
      const { repo } = await openEmpty();
      const content = lines('line');
      const changed = content.with(5, 'changed\n').join('');
      const base = await createTree(repo, { old: content.join('') });
      const ours = await createTree(repo, { new: content.join('') });
      const theirs = await createTree(repo, { old: changed });

      const merged = repo.mergeTrees(base, ours, theirs);
      expect(pathsOf(merged)).toEqual(['new']);
      expect(contentOf(repo, merged, 'new')).toBe(changed);
      const separate = repo.mergeTrees(base, ours, theirs, { findRenames: false });
      expect(separate.hasConflicts()).toBe(true);
      expect(pathsOf(separate)).toEqual(['new', 'old']);
    });

    it('finds only renames that renameThreshold and targetLimit allow', async () => {
      const { repo } = await openEmpty();
      const [one, two] = [lines('one'), lines('two')];
      const base = await createTree(repo, { one: one.join(''), two: two.join('') });
      const ours = await createTree(repo, {
        'new-one': [...one.slice(1), 'x\n'].join(''),
        'new-two': [...two.slice(1), 'x\n'].join(''),
      });
      const theirs = await createTree(repo, {
        one: one.with(5, 'changed\n').join(''),
        two: two.with(5, 'changed\n').join(''),
      });
      const renamesAll = (options: MergeOptions) =>
        !repo.mergeTrees(base, ours, theirs, { findRenames: true, targetLimit: 10, ...options }).hasConflicts();
      expect(renamesAll({})).toBe(true);
      expect(renamesAll({ renameThreshold: 95 })).toBe(false);
      expect(renamesAll({ targetLimit: 1 })).toBe(false);
    });
  });

  it('merges several merge bases into one unless noRecursive is set', async () => {
    const { repo } = await openEmpty();
    const commit = (a: string, b: string, parents: string[]) => commitFiles(repo, { a, b }, `${a}${b}`, { parents });
    const root = await commit('0', '0', []);
    const changesA = await commit('1', '0', [root]);
    const changesB = await commit('0', '1', [root]);
    const keepsBoth = repo.getCommit(await commit('1', '1', [changesA, changesB]));
    const revertsBoth = repo.getCommit(await commit('0', '0', [changesB, changesA]));
    const merge = (options?: MergeOptions) => {
      const index = repo.mergeCommits(keepsBoth, revertsBoth, options);
      return contentOf(repo, index, 'a') + contentOf(repo, index, 'b');
    };
    expect(merge()).toBe('00');
    expect(['10', '01']).toContain(merge({ noRecursive: true }));
  });
});
