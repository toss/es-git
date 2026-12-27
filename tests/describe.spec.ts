import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type DescribeFormatOptions, type DescribeOptions, openRepository } from '../index';
import { isTarget } from './env';
import { commitFiles, signature, useFixture } from './fixtures';

describe('describe', () => {
  it('get describe from "HEAD"', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const describe = repo.describe({ describeAll: true });
    expect(describe.format()).toEqual('heads/main');
  });

  it('get describe from commit', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const obj = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82').asObject();
    const describe = obj.describe({ describeAll: true });
    expect(describe.format()).toEqual('heads/main');
  });

  // On Windows, libgit2 fails to look up a reference with such a name.
  it('throws when the described name is not valid utf8', { skip: isTarget('win32') }, async () => {
    const p = await useFixture('commits');
    const oid = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
    await fs.appendFile(path.join(p, '.git', 'packed-refs'), Buffer.from(`${oid} refs/tags/v\xff\n`, 'latin1'));
    const describe = (await openRepository(p)).describe({ describeTags: true });
    expect(() => describe.format()).toThrowError('the described name is not valid utf8');
  });

  // v1 (annotated) --- light (lightweight) --- HEAD
  //   \\--- side (annotated) ------------------/
  async function createHistory() {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const first = await commitFiles(repo, { file: '1' });
    repo.createTag('v1', repo.getObject(first), 'v1', { tagger: signature });
    const second = await commitFiles(repo, { file: '2' });
    repo.createLightweightTag('light', repo.getObject(second));
    const side = await commitFiles(repo, { file: 'side' }, 'side', { parents: [first] });
    const head = await commitFiles(repo, { file: '3' }, 'merge', { updateRef: 'HEAD', parents: [second, side] });
    return { p, repo, first, side, head };
  }

  it.each<[DescribeOptions | undefined, DescribeFormatOptions | undefined, (head: string) => string]>([
    [{ describeTags: true, onlyFollowFirstParent: true }, undefined, head => `light-1-g${head.slice(0, 7)}`],
    [{ describeTags: true, pattern: 'v*' }, undefined, head => `v1-3-g${head.slice(0, 7)}`],
    [undefined, { abbreviatedSize: 12 }, head => `v1-3-g${head.slice(0, 12)}`],
    [{ pattern: 'none', showCommitOidAsFallback: true }, { abbreviatedSize: 40 }, head => head],
  ])('describes HEAD with %j and %j', async (options, format, expected) => {
    const { repo, head } = await createHistory();
    expect(repo.describe(options).format(format)).toBe(expected(head));
  });

  it('describes a tagged commit in the long format only if asked', async () => {
    const { repo, first } = await createHistory();
    const described = repo.getObject(first).describe();
    expect(described.format()).toBe('v1');
    expect(described.format({ alwaysUseLongFormat: true })).toBe(`v1-0-g${first.slice(0, 7)}`);
  });

  it('adds dirtySuffix only if the working directory has changes', async () => {
    const { p, repo } = await createHistory();
    repo.checkoutHead({ force: true });
    const format = () => repo.describe().format({ abbreviatedSize: 0, dirtySuffix: '-dirty' });
    expect(format()).toBe('v1');
    await fs.writeFile(path.join(p, 'file'), 'changed');
    expect(format()).toBe('v1-dirty');
  });

  it('finds only a tag of the commit itself with maxCandidatesTags 0', async () => {
    const { repo, first } = await createHistory();
    expect(repo.getObject(first).describe({ maxCandidatesTags: 0 }).format()).toBe('v1');
    expect(() => repo.describe({ maxCandidatesTags: 0 })).toThrow(expect.objectContaining({ errorClass: 'Describe' }));
  });
});
