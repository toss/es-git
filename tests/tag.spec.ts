import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { isValidTagName, openRepository, type Repository } from '../index';
import { useFixture } from './fixtures';

describe('tag', () => {
  // Reference: https://git-scm.com/docs/git-check-ref-format
  it('check tag name is valid', () => {
    expect(isValidTagName('blah_blah')).toBe(true);
    expect(isValidTagName('v1.2.3')).toBe(true);
    expect(isValidTagName('my/tag')).toBe(true);
    expect(isValidTagName('@')).toBe(true);

    expect(isValidTagName('-foo')).toBe(false);
    expect(isValidTagName('foo:bar')).toBe(false);
    expect(isValidTagName('foo^bar')).toBe(false);
    expect(isValidTagName('@{')).toBe(false);
    expect(isValidTagName('as\\cd')).toBe(false);
  });

  it('list tag names', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    expect(repo.tagNames()).toEqual(['v0', 'v1', 'v2']);
  });

  it('foreach tags', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    const foreach = vi.fn().mockReturnValue(true);
    repo.tagForeach(foreach);
    expect(foreach.mock.calls).toEqual([
      ['aa0040546ed22b8bb33f3bd621e8d10ed849b02c', 'refs/tags/v0'],
      ['674e3327707fcf32a348ecfc0cb6b93e57398b8c', 'refs/tags/v1'],
      ['567aa5c6b219312dc7758ab88ebb7a1e5d36d26b', 'refs/tags/v2'],
    ]);
  });

  it.each([
    { value: undefined, visited: ['v0', 'v1', 'v2'] },
    { value: null, visited: ['v0', 'v1', 'v2'] },
    { value: true, visited: ['v0', 'v1', 'v2'] },
    { value: 'stop', visited: ['v0', 'v1'] },
    { value: false, visited: ['v0', 'v1'] },
  ] as const)('foreach tags visits $visited when the callback returns $value on v1', async ({ value, visited }) => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    const seen: string[] = [];
    repo.tagForeach((_, name) => {
      seen.push(name);
      return name === 'refs/tags/v1' ? value : true;
    });
    expect(seen).toEqual(visited.map(name => `refs/tags/${name}`));
  });

  const oid = '674e3327707fcf32a348ecfc0cb6b93e57398b8c';

  function listTags(repo: Repository) {
    const seen: string[] = [];
    repo.tagForeach((_, name) => {
      seen.push(name);
    });
    return { foreach: seen, names: repo.tagNames(), matching: repo.tagNames('v[12]') };
  }

  it.each([
    {
      reason: 'has a name that is not valid utf8',
      file: 'packed-refs',
      content: `${oid} refs/tags/v2-\xff\n${oid} refs/tags/v3\n`,
      after: ['v3'],
    },
    { reason: 'points to a missing tag', file: 'refs/tags/v1a', content: 'ref: refs/tags/missing\n' },
    { reason: 'points to itself', file: 'refs/tags/v1a', content: 'ref: refs/tags/v1a\n' },
  ])('tagForeach and tagNames leave out only the tag that $reason', async ({ file, content, after = [] }) => {
    const p = await useFixture('tag');
    await writeFile(path.join(p, '.git', file), Buffer.from(content, 'latin1'));
    expect(listTags(await openRepository(p))).toEqual({
      foreach: ['v0', 'v1', 'v2', ...after].map(name => `refs/tags/${name}`),
      names: ['v0', 'v1', 'v2', ...after],
      matching: ['v1', 'v2'],
    });
  });

  it.each([
    ['tagForeach', (repo: Repository) => repo.tagForeach(() => {})],
    ['tagNames', (repo: Repository) => repo.tagNames()],
  ] as const)('%s throws when packed-refs is corrupted', async (_, list) => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    await writeFile(path.join(p, '.git', 'packed-refs'), 'garbage\n');
    expect(() => list(repo)).toThrowError('corrupted packed references file');
  });

  it.each([
    ['', ['release/1', 'v0', 'v1', 'v2']],
    ['v?', ['v0', 'v1', 'v2']],
    ['v[!0]', ['v1', 'v2']],
    ['\\v0', ['v0']],
    ['r*1', ['release/1']],
    ['release/*', ['release/1']],
    ['Release/*', []],
    ['release', []],
    ['v0/*', []],
    ['../tags/*', []],
  ])('tagNames matches the pattern %j against whole names', async (pattern, expected) => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    repo.createLightweightTag('release/1', repo.getCommit('828954d').asObject());
    expect(repo.tagNames(pattern)).toEqual(expected);
  });

  it('get tag', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    const tag = repo.getTag('aa00405');
    expect(tag.name()).toEqual('v0');
    expect(tag.message()).toEqual('v0\n');
    expect(tag.tagger()).toEqual(
      expect.objectContaining({
        name: 'Seokju Na',
        email: 'seokju.me@gmail.com',
      })
    );
    const obj = tag.target();
    expect(obj.type()).toEqual('Commit');
    const commit = obj.peelToCommit();
    expect(commit.message()).toEqual('A\n');
  });

  it('delete tag', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    repo.deleteTag('v0');
    expect(repo.tagNames()).toEqual(['v1', 'v2']);
  });

  it('create tag', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    const commit = repo.getCommit('828954d');
    const tagId = repo.createTag('a0', commit.asObject(), 'a0', {
      tagger: {
        name: 'Seokju Na',
        email: 'seokju.me@toss.im',
      },
    });
    const tag = repo.getTag(tagId);
    expect(tag.name()).toEqual('a0');
    expect(tag.peel().id()).toEqual('828954df9f08dc8e172447cdacf0ddea1adf9e63');
    expect(tag.target().id()).toEqual('828954df9f08dc8e172447cdacf0ddea1adf9e63');
  });

  it('create tag force', async () => {
    const p = await useFixture('tag');
    const repo = await openRepository(p);
    const firstCommit = repo.getCommit('828954d');
    repo.createTag('a0', firstCommit.asObject(), 'a0', {
      tagger: {
        name: 'Seokju Na',
        email: 'seokju.me@toss.im',
      },
    });
    const secondCommit = repo.getCommit('26cf7eb');
    expect(() =>
      repo.createTag('a0', secondCommit.asObject(), 'new a0', {
        tagger: {
          name: 'Seokju Na',
          email: 'seokju.me@toss.im',
        },
      })
    ).toThrowError(expect.objectContaining({ code: 'Exists', errorClass: 'Tag' }));
    const tagId = repo.createTag('a0', secondCommit.asObject(), 'new a0', {
      tagger: {
        name: 'Seokju Na',
        email: 'seokju.me@toss.im',
      },
      force: true,
    });
    const tag = repo.getTag(tagId);
    expect(tag.name()).toEqual('a0');
  });
});
