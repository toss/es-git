import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  type Diff,
  type DiffDelta,
  type DiffFile,
  type DiffFindOptions,
  DiffFlags,
  type DiffOptions,
  diffFlagsContains,
  GitError,
  initRepository,
  openRepository,
  type Repository,
} from '../index';
import { isTarget } from './env';
import { commitFiles, useFixture } from './fixtures';
import type { FlattenMethods } from './types';

function flattenDiffFile(file: DiffFile): FlattenMethods<DiffFile> {
  return {
    id: file.id(),
    path: file.path(),
    size: file.size(),
    isBinary: file.isBinary(),
    isValidId: file.isValidId(),
    exists: file.exists(),
    mode: file.mode(),
  };
}

function flattenDiffDelta(delta: DiffDelta): FlattenMethods<DiffDelta> {
  return {
    flags: delta.flags(),
    numFiles: delta.numFiles(),
    status: delta.status(),
    oldFile: flattenDiffFile(delta.oldFile()),
    newFile: flattenDiffFile(delta.newFile()),
  };
}

function listDeltas(diff: Diff): string[] {
  return [...diff.deltas()].map(delta => {
    const [oldPath, newPath] = [delta.oldFile().path(), delta.newFile().path()];
    return `${delta.status()} ${oldPath === newPath ? oldPath : `${oldPath} -> ${newPath}`}`;
  });
}

describe.skipIf(isTarget('win32'))('diff', () => {
  it('get diff', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'A'), 'A modified');
    await fs.rm(path.join(p, 'B'));
    await fs.writeFile(path.join(p, 'D'), 'D created');
    const index = repo.index();
    index.addPath('D');
    index.write();
    const diff = repo.diffTreeToWorkdirWithIndex(repo.head().peelToTree());
    const deltas = [...diff.deltas()];
    const expected: FlattenMethods<DiffDelta>[] = [
      {
        flags: 0,
        numFiles: 2,
        status: 'Modified',
        oldFile: {
          id: 'f70f10e4db19068f79bc43844b49f3eece45c4e8',
          path: 'A',
          size: 2,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'A',
          size: 10,
          isBinary: false,
          isValidId: false,
          exists: true,
          mode: 'Blob',
        },
      },
      {
        flags: 0,
        numFiles: 1,
        status: 'Deleted',
        oldFile: {
          id: '223b7836fb19fdf64ba2d3cd6173c6a283141f78',
          path: 'B',
          size: 2,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'B',
          size: 0,
          isBinary: false,
          isValidId: true,
          exists: false,
          mode: 'Unreadable',
        },
      },
      {
        flags: 0,
        numFiles: 1,
        status: 'Added',
        oldFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'D',
          size: 0,
          isBinary: false,
          isValidId: true,
          exists: false,
          mode: 'Unreadable',
        },
        newFile: {
          id: '99f203cbf201fb268d8c2e5a695033551383cb53',
          path: 'D',
          size: 9,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
      },
    ];
    expect(deltas).toHaveLength(expected.length);
    expect(deltas.map(flattenDiffDelta)).toEqual(expect.arrayContaining(expected));
  });

  it('get diff include untracked', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'D'), 'D');
    const diff = repo.diffIndexToWorkdir(undefined, {
      includeUntracked: true,
    });
    const deltas = [...diff.deltas()];
    const expected: FlattenMethods<DiffDelta>[] = [
      {
        flags: 0,
        numFiles: 1,
        status: 'Untracked',
        oldFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'D',
          size: 0,
          isBinary: false,
          isValidId: true,
          exists: false,
          mode: 'Unreadable',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'D',
          size: 1,
          isBinary: false,
          isValidId: false,
          exists: true,
          mode: 'Blob',
        },
      },
    ];
    expect(deltas.length).toBe(expected.length);
    expect(deltas.map(flattenDiffDelta)).toEqual(expect.arrayContaining(expected));
  });

  it('print diff with formatting', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'A'), 'A modified');
    await fs.rm(path.join(p, 'B'));
    const diff = repo.diffIndexToWorkdir();
    expect(diff.print()).toEqual(`diff --git a/A b/A
index f70f10e..784f93d 100644
--- a/A
+++ b/A
@@ -1 +1 @@
-A
+A modified
\\ No newline at end of file
diff --git a/B b/B
deleted file mode 100644
index 223b783..0000000
--- a/B
+++ /dev/null
@@ -1 +0,0 @@
-B
`);
    expect(diff.print({ format: 'PatchHeader' })).toEqual(`diff --git a/A b/A
index f70f10e..784f93d 100644
--- a/A
+++ b/A
diff --git a/B b/B
deleted file mode 100644
index 223b783..0000000
--- a/B
+++ /dev/null
`);
    expect(diff.print({ format: 'NameOnly' })).toEqual(`A
B
`);
    expect(diff.print({ format: 'Raw' })).toEqual(`:100644 100644 f70f10e... 784f93d... M\tA
:100644 000000 223b783... 0000000... D\tB
`);
  });

  it.each([
    {
      name: 'latin-1',
      content: Buffer.from('ok\ncaf\xe9 cr\xe8me\nend\n', 'latin1'),
      expected: '@@ -1 +1,3 @@\n-A\n+ok\n+caf\uFFFD cr\uFFFDme\n+end\n',
    },
    {
      name: 'shift-jis',
      content: Buffer.from([0x82, 0xa0, 0x82, 0xa2, 0x0a]),
      expected: '@@ -1 +1 @@\n-A\n+\uFFFD\uFFFD\uFFFD\uFFFD\n',
    },
    {
      name: 'valid multi-byte characters next to an invalid byte',
      content: Buffer.concat([Buffer.from('한글'), Buffer.from([0xff]), Buffer.from('あ🙂\n')]),
      expected: '@@ -1 +1 @@\n-A\n+한글\uFFFDあ🙂\n',
    },
    {
      name: 'character cut off at the end of a file without a newline',
      content: Buffer.from([0x61, 0xe3, 0x81]),
      expected: '@@ -1 +1 @@\n-A\n+a\uFFFD\n\\ No newline at end of file\n',
    },
  ])('print keeps lines that are not valid utf-8: $name', async ({ content, expected }) => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'A'), content);
    const output = repo.diffIndexToWorkdir().print();
    expect(output.slice(output.indexOf('@@'))).toEqual(expected);
  });

  it('print throws when file content can no longer be read', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'A'), 'A modified');
    await fs.writeFile(path.join(p, 'B'), 'B modified');
    const diff = repo.diffIndexToWorkdir();
    await fs.rm(path.join(p, 'B'));
    expect(() => diff.print()).toThrow(GitError);
  });

  it('find renamed diff delta', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    const headTree = repo.head().peelToTree();
    await fs.rename(path.join(p, 'A'), path.join(p, 'A-renamed'));
    const index = repo.index();
    index.addPath('A-renamed');
    index.write();
    const diff = repo.diffTreeToWorkdirWithIndex(headTree);
    diff.findSimilar({ renames: true });
    const deltas = [...diff.deltas()];
    const expected: FlattenMethods<DiffDelta>[] = [
      {
        flags: 0,
        numFiles: 2,
        status: 'Renamed',
        oldFile: {
          id: 'f70f10e4db19068f79bc43844b49f3eece45c4e8',
          path: 'A',
          size: 2,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: 'f70f10e4db19068f79bc43844b49f3eece45c4e8',
          path: 'A-renamed',
          size: 2,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
      },
    ];
    expect(deltas.length).toBe(expected.length);
    expect(deltas.map(flattenDiffDelta)).toEqual(expect.arrayContaining(expected));
  });

  it('find renamed diff delta from rewritten file', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    const original = Array.from({ length: 30 }, (_, i) => `original line ${i + 1}\n`).join('');
    const rewritten = Array.from({ length: 30 }, (_, i) => `rewritten line ${i + 1}\n`).join('');
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), original);
    index.addPath('A');
    const oldTree = repo.getTree(index.writeTree());
    await fs.writeFile(path.join(p, 'A'), rewritten);
    await fs.writeFile(path.join(p, 'A-renamed'), original);
    index.addPath('A');
    index.addPath('A-renamed');
    const newTree = repo.getTree(index.writeTree());
    const diff = repo.diffTreeToTree(oldTree, newTree);
    diff.findSimilar({ renamesFromRewrites: true });
    const deltas = [...diff.deltas()].map(delta => ({
      status: delta.status(),
      oldPath: delta.oldFile().path(),
      newPath: delta.newFile().path(),
    }));
    expect(deltas).toEqual([
      { status: 'Added', oldPath: 'A', newPath: 'A' },
      { status: 'Renamed', oldPath: 'A', newPath: 'A-renamed' },
    ]);
  });

  it('find renamed diff delta with renamesFromRewrites disabled', async () => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    // libgit2 falls back to `diff.renames` when no find flag is set.
    repo.config().setBool('diff.renames', false);
    const headTree = repo.head().peelToTree();
    await fs.rename(path.join(p, 'A'), path.join(p, 'A-renamed'));
    const index = repo.index();
    index.addPath('A-renamed');
    index.write();
    const diff = repo.diffTreeToWorkdirWithIndex(headTree);
    diff.findSimilar({ renames: true, renamesFromRewrites: false });
    const deltas = [...diff.deltas()].map(delta => ({
      status: delta.status(),
      oldPath: delta.oldFile().path(),
      newPath: delta.newFile().path(),
    }));
    expect(deltas).toEqual([{ status: 'Renamed', oldPath: 'A', newPath: 'A-renamed' }]);
  });

  it.skipIf(process.platform === 'win32')('mode of a file and a symbolic link that replaced each other', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    repo.config().setBool('core.symlinks', true);
    await fs.symlink('first', path.join(p, 'link'));
    const index = repo.index();
    index.addPath('link');
    index.write();
    await fs.rm(path.join(p, 'first'));
    await fs.symlink('second', path.join(p, 'first'));
    await fs.rm(path.join(p, 'link'));
    await fs.writeFile(path.join(p, 'link'), 'file');

    const diff = repo.diffIndexToWorkdir(null, { includeTypechange: true, ignoreFilemode: true });

    expect([...diff.deltas()].map(x => [x.newFile().path(), x.oldFile().mode(), x.newFile().mode()])).toEqual([
      ['first', 'Blob', 'Link'],
      ['link', 'Link', 'Blob'],
    ]);
  });
});

describe('diff between trees', () => {
  type Files = Record<string, string | Buffer>;

  async function diffFiles(before: Files | null, after: Files | null, options?: DiffOptions) {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const writeTree = async (files: Files) => {
      const index = repo.index();
      index.removeAll(['*']);
      for (const [name, content] of Object.entries(files)) {
        await fs.mkdir(path.dirname(path.join(p, name)), { recursive: true });
        await fs.writeFile(path.join(p, name), content);
        index.addPath(name);
        await fs.rm(path.join(p, name.split('/')[0]!), { recursive: true });
      }
      return repo.getTree(index.writeTree());
    };
    const oldTree = before && (await writeTree(before));
    const newTree = after && (await writeTree(after));
    return repo.diffTreeToTree(oldTree, newTree, options);
  }

  const numberedLines = (changed: number[] = []) =>
    Array.from({ length: 12 }, (_, i) => (changed.includes(i + 1) ? 'changed\n' : `line ${i + 1}\n`)).join('');
  const hunksOf = (diff: Diff) => {
    const text = diff.print();
    return text.includes('@@') ? text.slice(text.indexOf('@@')) : '';
  };

  it('takes a missing tree for an empty one', async () => {
    expect(listDeltas(await diffFiles(null, { a: 'a' }))).toEqual(['Added a']);
    expect(listDeltas(await diffFiles({ a: 'a' }, null))).toEqual(['Deleted a']);
  });

  it('joins hunks with contextLines and interhunkLines', async () => {
    const options = { contextLines: 1, interhunkLines: 1 };
    const diff = await diffFiles({ file: numberedLines() }, { file: numberedLines([3, 7]) }, options);
    expect(diff.print().match(/@@ .+? @@/g)).toEqual(['@@ -2,7 +2,7 @@']);
  });

  it('shows the way back with reverse', async () => {
    const diff = await diffFiles({ file: 'old\n' }, { file: 'new\n' }, { reverse: true });
    expect(hunksOf(diff)).toBe('@@ -1 +1 @@\n-new\n+old\n');
  });

  it('prints IDs and prefixes as the options say', async () => {
    const options = { idAbbrev: 12, oldPrefix: 'before', newPrefix: 'after' };
    const diff = await diffFiles({ file: 'A\n' }, { file: 'A modified' }, options);
    expect(diff.print({ format: 'PatchHeader' })).toBe(
      'diff --git before/file after/file\n' +
        'index f70f10e4db19..784f93ddc7be 100644\n' +
        '--- before/file\n' +
        '+++ after/file\n'
    );
  });

  const whitespaceChanges = {
    added: ['ab\n', 'a b\n'],
    amount: ['a b\n', 'a   b\n'],
    'end of line': ['a\n', 'a \n'],
    'blank line': ['a\nb\n', 'a\n\nb\n'],
  } as const;

  it.each<{ options: DiffOptions; shown: Array<keyof typeof whitespaceChanges> }>([
    { options: { ignoreWhitespace: true }, shown: ['blank line'] },
    { options: { ignoreWhitespaceChange: true }, shown: ['added', 'blank line'] },
    { options: { ignoreWhitespaceEol: true }, shown: ['added', 'amount', 'blank line'] },
    { options: { ignoreBlankLines: true }, shown: ['added', 'amount', 'end of line'] },
  ])('shows the whitespace changes $shown with $options', async ({ options, shown }) => {
    const seen: string[] = [];
    for (const [name, [before, after]] of Object.entries(whitespaceChanges)) {
      if (hunksOf(await diffFiles({ file: before }, { file: after }, options)) !== '') {
        seen.push(name);
      }
    }
    expect(seen).toEqual(shown);
  });

  // Each `expected` is the output of the git CLI with the option of the same name.
  it.each<{ options: DiffOptions; before: string; after: string; without: string; expected: string }>([
    {
      options: { patience: true },
      before: 'a\nb\na\n',
      after: 'a\na\na\nb\n',
      without: '@@ -1,3 +1,4 @@\n a\n-b\n a\n+a\n+b\n',
      expected: '@@ -1,3 +1,4 @@\n a\n+a\n+a\n b\n-a\n',
    },
    {
      options: { indentHeuristic: true },
      before: 'a\na\na\na\na\na\n',
      after: 'a\n  b\na\na\na\na\na\na\n',
      without: '@@ -1,4 +1,6 @@\n a\n+  b\n+a\n a\n a\n a\n',
      expected: '@@ -1,3 +1,5 @@\n+a\n+  b\n a\n a\n a\n',
    },
  ])('matches lines differently with $options', async ({ options, before, after, without, expected }) => {
    expect(hunksOf(await diffFiles({ file: before }, { file: after }))).toBe(without);
    expect(hunksOf(await diffFiles({ file: before }, { file: after }, options))).toBe(expected);
  });

  const [binary, otherBinary] = [Buffer.from([1, 0, 2, 3]), Buffer.from([1, 0, 2, 4])];
  const NOTICE = 'Binary files a/file and b/file differ\n';

  it.each<{ options: DiffOptions; before: string | Buffer; after: string | Buffer; expected: string }>([
    { options: { forceText: true }, before: binary, after: otherBinary, expected: '-\x01\0\x02\x03\n' },
    { options: { showBinary: true }, before: binary, after: otherBinary, expected: 'GIT binary patch\nliteral 4\n' },
    { options: { forceBinary: true }, before: 'old\n', after: 'new\n', expected: NOTICE },
    { options: { maxSize: 3 }, before: 'old\n', after: 'new\n', expected: NOTICE },
  ])('prints $before to $after with $options as $expected', async ({ options, before, after, expected }) => {
    expect((await diffFiles({ file: before }, { file: after }, options)).print()).toContain(expected);
  });

  it('knows whether a file is binary after it was printed', async () => {
    const diff = await diffFiles({ data: binary, text: 'old\n' }, { data: otherBinary, text: 'new\n' });
    diff.print();
    const [data, text] = [...diff.deltas()];
    expect([data!.newFile().isBinary(), text!.newFile().isBinary()]).toEqual([true, false]);
    expect(diffFlagsContains(data!.flags(), DiffFlags.Binary)).toBe(true);
    expect(diffFlagsContains(data!.flags(), DiffFlags.Binary | DiffFlags.NotBinary)).toBe(false);
    expect(diffFlagsContains(text!.flags(), DiffFlags.NotBinary)).toBe(true);
  });

  it('takes names literally with disablePathspecMatch', { skip: isTarget('win32') }, async () => {
    const options = { pathspecs: ['a?', 'c'], disablePathspecMatch: true };
    const diff = await diffFiles({ 'a*': '1', ab: '1', c: '1' }, { 'a*': '2', ab: '2', c: '2' }, options);
    expect(listDeltas(diff)).toEqual(['Modified c']);
  });

  it.each([
    { ignoreCase: false, expected: ['Deleted', 'Added'] },
    { ignoreCase: true, expected: ['Modified'] },
  ])('compares names with ignoreCase $ignoreCase', async ({ ignoreCase, expected }) => {
    const diff = await diffFiles({ File: '1' }, { fILE: '2' }, { ignoreCase });
    expect([...diff.deltas()].map(delta => delta.status())).toEqual(expected);
    expect(diff.isSortedIcase()).toBe(ignoreCase);
  });

  it('shows a file that became a directory as a type change only with includeTypechangeTrees', async () => {
    const list = async (options: DiffOptions) =>
      [...(await diffFiles({ name: '1' }, { 'name/file': '1' }, options)).deltas()].map(delta => [
        delta.status(),
        delta.newFile().path(),
        delta.newFile().mode(),
      ]);
    const added = ['Added', 'name/file', 'Blob'];
    expect(await list({ includeTypechange: true })).toEqual([['Deleted', 'name', 'Unreadable'], added]);
    expect(await list({ includeTypechangeTrees: true })).toEqual([['Typechange', 'name', 'Tree'], added]);
  });

  it('merges a second diff into the first', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const trees = [];
    for (const [a, b] of [
      ['a1', 'b1'],
      ['a2', 'b1'],
      ['a3', 'b2'],
    ]) {
      const commit = await commitFiles(repo, { a: `${a}\n`, b: `${b}\n` });
      trees.push(repo.getCommit(commit).tree());
    }

    const diff = repo.diffTreeToTree(trees[0], trees[1]);
    expect(listDeltas(diff)).toEqual(['Modified a']);
    diff.merge(repo.diffTreeToTree(trees[1], trees[2]));

    expect(listDeltas(diff)).toEqual(['Modified a', 'Modified b']);
    expect(diff.print()).toContain('-a1\n+a3\n');
  });

  it('compares two indexes', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const indexOf = async (content: string) => {
      const tree = repo.getCommit(await commitFiles(repo, { file: content })).tree();
      return repo.mergeTrees(tree, tree, tree);
    };
    const diff = repo.diffIndexToIndex(await indexOf('old\n'), await indexOf('new\n'));
    expect(hunksOf(diff)).toBe('@@ -1 +1 @@\n-old\n+new\n');
  });

  describe('findSimilar', () => {
    const lines = (rewritten = 0, name = 'line') =>
      Array.from({ length: 20 }, (_, i) =>
        i < rewritten ? `rewritten ${i} entirely\n` : `${name} number ${i}\n`
      ).join('');
    const original = lines();

    it.each<{ options: DiffFindOptions; before: Files; after: Files; diff?: DiffOptions; expected: string[] }>([
      // Renames
      {
        options: { renames: true, renameThreshold: 90 },
        before: { a: original },
        after: { b: lines(6) },
        expected: ['Deleted a', 'Added b'],
      },
      {
        options: { renames: true, exactMatchOnly: true },
        before: { a: original },
        after: { b: lines(1) },
        expected: ['Deleted a', 'Added b'],
      },
      // Copies
      {
        options: { copies: true },
        before: { a: original },
        after: { a: `${original}more\n`, b: lines(3) },
        expected: ['Modified a', 'Copied a -> b'],
      },
      {
        options: { copies: true, copyThreshold: 95 },
        before: { a: original },
        after: { a: `${original}more\n`, b: lines(3) },
        expected: ['Modified a', 'Added b'],
      },
      {
        options: { copiesFromUnmodified: true, removeUnmodified: true },
        before: { a: original },
        after: { a: original, b: original },
        diff: { includeUnmodified: true },
        expected: ['Copied a -> b'],
      },
      {
        options: { all: true },
        before: { a: original },
        after: { a: original, b: original },
        diff: { includeUnmodified: true },
        expected: ['Unmodified a', 'Copied a -> b'],
      },
      // Rewrites
      {
        options: { breakRewrites: true },
        before: { a: original },
        after: { a: lines(20) },
        expected: ['Added a', 'Deleted a'],
      },
      {
        options: { breakRewrites: true, breakRewritesForRenamesOnly: true },
        before: { a: original },
        after: { a: lines(20) },
        expected: ['Modified a'],
      },
      {
        options: { renamesFromRewrites: true, renameFromRewriteThreshold: 5 },
        before: { a: original },
        after: { a: lines(15), b: original },
        expected: ['Modified a', 'Added b'],
      },
    ])('gives $expected with $options and $diff', async ({ options, before, after, diff: diffOptions, expected }) => {
      const diff = await diffFiles(before, after, diffOptions);
      diff.findSimilar(options);
      expect(listDeltas(diff)).toEqual(expected);
    });

    const indented = original.replaceAll('line', '    line');
    const spread = original.replaceAll(' ', '    ');

    it.each<{ options: DiffFindOptions; renamed: string[] }>([
      { options: { ignoreWhitespace: true }, renamed: ['indented', 'spread'] },
      { options: { dontIgnoreWhitespace: true }, renamed: [] },
    ])('takes $renamed lines for the same with $options', async ({ options, renamed }) => {
      const found: string[] = [];
      for (const [name, content] of Object.entries({ indented, spread })) {
        const diff = await diffFiles({ a: original }, { b: content });
        diff.findSimilar({ renames: true, ...options });
        if (listDeltas(diff).includes('Renamed a -> b')) {
          found.push(name);
        }
      }
      expect(found).toEqual(renamed);
    });
  });
});

describe.skipIf(isTarget('win32'))('diff with the working directory', () => {
  /** `changed` is modified; `d/new`, `ignored.log` and `logs/a` are not tracked. */
  async function openWithChanges() {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    await commitFiles(repo, { changed: 'old\n', same: 'same\n' });
    await fs.writeFile(path.join(p, '.git', 'info', 'exclude'), '*.log\nlogs/\n');
    for (const dir of ['d', 'logs']) {
      await fs.mkdir(path.join(p, dir));
    }
    for (const file of ['changed', 'd/new', 'ignored.log', 'logs/a']) {
      await fs.writeFile(path.join(p, file), 'new\n');
    }
    return { p, repo };
  }

  it.each<{ options: DiffOptions; expected: string[] }>([
    { options: { includeUntracked: true }, expected: ['Modified changed', 'Untracked d/'] },
    {
      options: { includeUntracked: true, recurseUntrackedDirs: true },
      expected: ['Modified changed', 'Untracked d/new'],
    },
    {
      options: { includeIgnored: true },
      expected: ['Modified changed', 'Ignored ignored.log', 'Ignored logs/'],
    },
    {
      options: { includeIgnored: true, recurseIgnoredDirs: true },
      expected: ['Modified changed', 'Ignored ignored.log', 'Ignored logs/a'],
    },
  ])('lists $expected with $options', async ({ options, expected }) => {
    const { repo } = await openWithChanges();
    expect(listDeltas(repo.diffIndexToWorkdir(null, options)).sort()).toEqual(expected.sort());
  });

  it('takes a directory with only ignored files for untracked with enableFastUntrackedDirs', async () => {
    const { p, repo } = await openWithChanges();
    await fs.mkdir(path.join(p, 'only'));
    await fs.writeFile(path.join(p, 'only', 'ignored.log'), '');
    const list = (options: DiffOptions) =>
      listDeltas(repo.diffIndexToWorkdir(null, { includeUntracked: true, pathspecs: ['only'], ...options }));
    expect(list({})).toEqual([]);
    expect(list({ enableFastUntrackedDirs: true })).toEqual(['Untracked only/']);
  });

  it('prints the content of untracked files with showUntrackedContent', async () => {
    const { repo } = await openWithChanges();
    const print = (options: DiffOptions) => repo.diffIndexToWorkdir(null, options).print();
    expect(print({ includeUntracked: true, recurseUntrackedDirs: true })).not.toContain('b/d/new');
    expect(print({ showUntrackedContent: true, recurseUntrackedDirs: true })).toContain(
      '--- /dev/null\n+++ b/d/new\n@@ -0,0 +1 @@\n+new\n'
    );
  });

  it('names unmodified files in the output with showUnmodified', async () => {
    const { repo } = await openWithChanges();
    const print = (options: DiffOptions) => repo.diffIndexToWorkdir(null, options).print({ format: 'NameStatus' });
    expect(print({ includeUnmodified: true })).toBe('M\tchanged\n');
    expect(print({ includeUnmodified: true, showUnmodified: true })).toBe('M\tchanged\n \tsame\n');
  });

  it('prints a patch without IDs for `git patch-id`', async () => {
    const { repo } = await openWithChanges();
    expect(repo.diffIndexToWorkdir().print({ format: 'PatchId' })).toBe(
      'diff --git a/changed b/changed\n--- a/changed\n+++ b/changed\n-old\n+new\n'
    );
  });

  it('finds the rename of a file that is not staged only with forUntracked', async () => {
    const { p, repo } = await openWithChanges();
    await fs.rename(path.join(p, 'same'), path.join(p, 'moved'));
    const list = (options: DiffFindOptions) => {
      const diff = repo.diffIndexToWorkdir(null, { includeUntracked: true, pathspecs: ['same', 'moved'] });
      diff.findSimilar(options);
      return listDeltas(diff);
    };
    expect(list({ renames: true })).toEqual(['Untracked moved', 'Deleted same']);
    expect(list({ renames: true, forUntracked: true })).toEqual(['Renamed same -> moved']);
  });

  it('gives the type of each changed file', async () => {
    const { p, repo } = await openWithChanges();
    repo.config().setBool('core.fileMode', true);
    await fs.chmod(path.join(p, 'same'), 0o755);
    await fs.rm(path.join(p, 'changed'));
    await fs.symlink('same', path.join(p, 'changed'));
    const deltas = [...repo.diffIndexToWorkdir(null, { includeTypechange: true }).deltas()];
    expect(deltas.map(delta => [delta.status(), delta.newFile().path(), delta.newFile().mode()])).toEqual([
      ['Typechange', 'changed', 'Link'],
      ['Modified', 'same', 'BlobExecutable'],
    ]);
  });

  it('leaves out a changed executable bit with ignoreFilemode', async () => {
    const { p, repo } = await openWithChanges();
    repo.config().setBool('core.fileMode', true);
    await fs.chmod(path.join(p, 'same'), 0o755);
    expect(listDeltas(repo.diffIndexToWorkdir())).toEqual(['Modified changed', 'Modified same']);
    expect(listDeltas(repo.diffIndexToWorkdir(null, { ignoreFilemode: true }))).toEqual(['Modified changed']);
  });

  describe('of a file that is staged as deleted but is back', () => {
    const cases: Array<[string, (repo: Repository) => Diff, string[]]> = [
      ['diffTreeToWorkdir', repo => repo.diffTreeToWorkdir(repo.head().peelToTree()), ['Modified file']],
      [
        'diffTreeToWorkdirWithIndex',
        repo => repo.diffTreeToWorkdirWithIndex(repo.head().peelToTree()),
        ['Deleted file'],
      ],
    ];

    it.each(cases)('%s gives what its documentation says', async (_, diff, expected) => {
      const p = await useFixture('empty');
      const repo = await openRepository(p);
      await commitFiles(repo, { file: 'committed\n' });
      repo.index().removePath('file');
      repo.index().write();
      await fs.writeFile(path.join(p, 'file'), 'back\n');
      expect(listDeltas(diff(repo))).toEqual(expected);
    });
  });

  it('leaves out submodules with ignoreSubmodules', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const submodule = await initRepository(path.join(p, 'sub'));
    const root = await commitFiles(submodule, {}, 'root', { updateRef: 'HEAD', parents: [] });
    repo.index().addPath('sub');
    await commitFiles(repo, {});
    await commitFiles(submodule, {}, 'next', { updateRef: 'HEAD', parents: [root] });

    expect(listDeltas(repo.diffIndexToWorkdir())).toEqual(['Modified sub']);
    expect(listDeltas(repo.diffIndexToWorkdir(null, { ignoreSubmodules: true }))).toEqual([]);
  });

  it('writes the refreshed stat data of an unchanged file with updateIndex', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    await commitFiles(repo, { file: 'content' });
    const touched = new Date('2020-01-02T03:04:05Z');
    await fs.utimes(path.join(p, 'file'), touched, touched);
    const recorded = async () => (await openRepository(p)).index().getByPath('file')!.mtime;

    repo.diffIndexToWorkdir();
    expect(await recorded()).not.toEqual(touched);
    repo.diffIndexToWorkdir(null, { updateIndex: true });
    expect(await recorded()).toEqual(touched);
  });
});
