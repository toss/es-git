import './no-git-config';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { commitFiles, signature, useFixture } from './fixtures';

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
});
