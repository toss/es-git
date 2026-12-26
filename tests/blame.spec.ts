import { describe, expect, it } from 'vitest';
import { type Blame, type BlameOptions, openRepository } from '../index';
import { useFixture } from './fixtures';

const FIRST = '31592cf12bf62547f7650d494a21ef13ec948726';
const SECOND = 'a4187e439680498bd49c7d1623b345853b315d24';
const THIRD = 'bf919193432351369043c79546ebef2f2c0ae88c';
const FOURTH = 'e4ef0685ef71b4a7902b17bc1e2386413520af52';
const NOT_COMMITTED = '0'.repeat(40);

async function openFixture() {
  return openRepository(await useFixture('blame'));
}

/** The commit, first line and number of lines of each hunk. */
function summarize(hunks: ReturnType<Blame['iter' | 'iterByLine']>) {
  return [...hunks].map(hunk => [hunk.finalCommitId, hunk.finalStartLineNumber, hunk.linesInHunk]);
}

describe('blame', () => {
  it.each(['iter', 'iterByLine'] as const)('%s() yields every hunk of a file once', async method => {
    const blame = (await openFixture()).blameFile('blame');

    expect(summarize(blame[method]())).toEqual([
      [FIRST, 1, 1],
      [SECOND, 2, 1],
      [FIRST, 3, 3],
      [THIRD, 6, 1],
      [FOURTH, 7, 1],
      [THIRD, 8, 1],
      [FOURTH, 9, 1],
      [THIRD, 10, 1],
    ]);
    expect(blame.getHunkCount()).toBe(8);
    expect(blame.isEmpty()).toBe(false);
  });

  it('gets a hunk by index and by any of its lines', async () => {
    const blame = (await openFixture()).blameFile('blame');

    const hunk = blame.getHunkByIndex(2);

    const author = { name: 'Seokju Na', email: 'seokju.na@gmail.com', timestamp: 1744631447, offset: 540 };
    expect(hunk).toEqual({
      finalCommitId: FIRST,
      finalStartLineNumber: 3,
      linesInHunk: 3,
      finalSignature: author,
      origCommitId: FIRST,
      origStartLineNumber: 3,
      origSignature: author,
      path: 'blame',
      isBoundary: true,
    });
    const summaryOfLine = (line: number) => {
      const { finalStartLineNumber, finalSignature } = blame.getHunkByLine(line);
      return [finalStartLineNumber, finalSignature?.name, finalSignature?.email];
    };
    const na = ['Seokju Na', 'seokju.na@gmail.com'];
    const me = ['Seokju Me', 'seokju.na@toss.im'];
    expect([1, 2, 3, 5, 6, 7].map(summaryOfLine)).toEqual([
      [1, ...na],
      [2, ...me],
      [3, ...na],
      [3, ...na],
      [6, ...na],
      [7, ...me],
    ]);
    expect(blame.getHunkByLine(5)).toEqual(hunk);
  });

  it('gives lines that a buffer changes to no commit', async () => {
    const blame = (await openFixture()).blameFile('blame');

    const buffer = blame.buffer(Buffer.from('Line 1\nblah blah blah\nLine 3\nLine 4\n'));

    expect(summarize(buffer.iter())).toEqual([
      [FIRST, 1, 1],
      [NOT_COMMITTED, 2, 1],
      [FIRST, 3, 2],
    ]);
    const changed = buffer.getHunkByIndex(1);
    expect(changed.finalSignature).toBeUndefined();
    expect(changed.origSignature).toBeUndefined();
  });

  it('gives an empty file one hunk without lines', async () => {
    const blame = (await openFixture()).blameFile('empty_file');
    expect(blame.getHunkCount()).toBe(1);
    expect(blame.getHunkByIndex(0).linesInHunk).toBe(0);
    expect(() => blame.getHunkByLine(1)).toThrow('No blame hunk found for line 1');
  });

  it('blames a binary file', async () => {
    const blame = (await openFixture()).blameFile('binary_file');
    expect(summarize(blame.iter())).toEqual([['1eff732219cdb670957086ef0a9ce3b5dfb3e5ed', 1, 3]]);
  });

  it('throws for a line, an index or a file that does not exist', async () => {
    const repo = await openFixture();
    const blame = repo.blameFile('blame');

    expect(() => blame.getHunkByLine(0)).toThrow('No blame hunk found for line 0');
    expect(() => blame.getHunkByLine(11)).toThrow('No blame hunk found for line 11');
    expect(() => blame.getHunkByIndex(8)).toThrow('No blame hunk found at index 8');
    expect(() => repo.blameFile('non_existent_file')).toThrow(expect.objectContaining({ code: 'NotFound' }));
  });

  it.each(['newestCommit', 'oldestCommit'])('throws if %s is not an object ID', async option => {
    const repo = await openFixture();
    expect(() => repo.blameFile('blame', { [option]: 'zz' })).toThrow(
      expect.objectContaining({
        code: 'GenericError',
        message: 'unable to parse OID - contains invalid characters',
      })
    );
  });

  it.each<{ options: BlameOptions; hunks: ReturnType<typeof summarize> }>([
    { options: { minLine: 2, maxLine: 2 }, hunks: [[SECOND, 2, 1]] },
    {
      options: { minLine: 1, maxLine: 3 },
      hunks: [
        [FIRST, 1, 1],
        [SECOND, 2, 1],
        [FIRST, 3, 1],
      ],
    },
  ])('blames only the lines in $options', async ({ options, hunks }) => {
    const blame = (await openFixture()).blameFile('blame', options);
    expect(summarize(blame.iter())).toEqual(hunks);
    expect(summarize(blame.iterByLine())).toEqual(hunks);
    expect(() => blame.getHunkByLine(4)).toThrow('No blame hunk found for line 4');
  });
});
