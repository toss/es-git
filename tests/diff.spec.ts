import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type DiffDelta, type DiffFile, GitError, openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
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
          size: 2n,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'A',
          size: 10n,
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
          size: 2n,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'B',
          size: 0n,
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
          size: 0n,
          isBinary: false,
          isValidId: true,
          exists: false,
          mode: 'Unreadable',
        },
        newFile: {
          id: '99f203cbf201fb268d8c2e5a695033551383cb53',
          path: 'D',
          size: 9n,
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
          size: 0n,
          isBinary: false,
          isValidId: true,
          exists: false,
          mode: 'Unreadable',
        },
        newFile: {
          id: '0000000000000000000000000000000000000000',
          path: 'D',
          size: 1n,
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
          size: 2n,
          isBinary: false,
          isValidId: true,
          exists: true,
          mode: 'Blob',
        },
        newFile: {
          id: 'f70f10e4db19068f79bc43844b49f3eece45c4e8',
          path: 'A-renamed',
          size: 2n,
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
});
