import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { signature, useFixture } from './fixtures';

describe('object', () => {
  it('get object', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const obj = repo.getObject('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(obj.type()).toEqual('Commit');
    const commit = obj.asCommit();
    expect(commit).not.toBeNull();
    expect(commit!.author().name).toEqual('Seokju Na');
  });

  it('gives the type of each object and peels a tag down to it', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const commit = repo.getObject('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    const tagId = repo.createTag('v1', commit, 'message', { tagger: signature });
    const tag = repo.getObject(tagId);
    const tree = tag.peel('Tree');

    expect(tag.id()).toBe(tagId);
    expect([tag, commit, tree].map(x => x.type())).toEqual(['Tag', 'Commit', 'Tree']);
    expect(tag.peel('Commit').id()).toBe(commit.id());
    expect(tag.peel('Any').id()).toBe(commit.id());
    expect(tree.id()).toBe('887efe1f5b0db9f180f98ad6958ee2e0aee198c1');
    expect(repo.getObject('e019be006cf33489e2d0177a3837a2384eddebc5').type()).toBe('Blob');
    expect(tag.asCommit()).toBeNull();
    expect(() => tree.peel('Commit')).toThrow(expect.objectContaining({ code: 'InvalidSpec' }));
    expect(() => tag.peelToBlob()).toThrow();
  });

  it('peel to commit', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const obj = repo.getObject('a01e988');
    const commit = obj.peelToCommit();
    expect(commit.message()).toEqual('second\n');
  });

  it('returns null if oid of object does not exists', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const obj = repo.findObject('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(obj).toBeNull();
  });
});
