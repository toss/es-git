import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository, type Repository } from '../index';
import { useFixture } from './fixtures';

describe('counts and sizes are numbers', () => {
  const diff = (repo: Repository) => repo.diffIndexToWorkdir();
  const cases: Array<[string, (repo: Repository) => number | undefined, number]> = [
    ['Tree.len', repo => repo.head().peelToTree().len(), 2],
    ['Blob.size', repo => repo.head().peelToTree().getName('first')?.toObject(repo).peelToBlob().size(), 6],
    ['DiffStats.filesChanged', repo => diff(repo).stats().filesChanged, 2],
    ['DiffStats.insertions', repo => diff(repo).stats().insertions, 4],
    ['DiffStats.deletions', repo => diff(repo).stats().deletions, 2],
    ['DiffFile.size', repo => [...diff(repo).deltas()][0]?.newFile().size(), 8],
  ];

  it.each(cases)('%s', async (_, read, expected) => {
    const p = await useFixture('commits');
    await writeFile(path.join(p, 'first'), 'a\nb\nc\nd\n');
    await writeFile(path.join(p, 'second'), '');
    expect(read(await openRepository(p))).toBe(expected);
  });
});
