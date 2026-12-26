import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { isValidReferenceName, normalizeReferenceName, openRepository, ReferenceFormat } from '../index';
import { signature, useFixture } from './fixtures';

describe('reference', () => {
  it('check is valid reference name', () => {
    expect(isValidReferenceName('HEAD')).toBe(true);
    expect(isValidReferenceName('refs/heads/main')).toBe(true);
    expect(isValidReferenceName('main')).toBe(false);
    expect(isValidReferenceName('refs/heads/*')).toBe(false);
    expect(isValidReferenceName('foo//bar')).toBe(false);
  });

  it('normalize reference name', () => {
    expect(normalizeReferenceName('foo//bar')).toEqual('foo/bar');
    expect(normalizeReferenceName('HEAD', ReferenceFormat.AllowOnelevel)).toEqual('HEAD');
    expect(normalizeReferenceName('refs/heads/*', ReferenceFormat.RefspecPattern)).toEqual('refs/heads/*');
    expect(normalizeReferenceName('main', ReferenceFormat.AllowOnelevel | ReferenceFormat.RefspecShorthand)).toEqual(
      'main'
    );
  });

  it('get symbolic reference', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const ref = repo.getReference('HEAD');
    expect(ref.type()).toEqual('Symbolic');
    expect(ref.target()).toBeNull();
    expect(ref.isBranch()).toBe(false);
    expect(ref.symbolicTarget()).toEqual('refs/heads/main');
  });

  it('resolve symbolic reference', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const ref = repo.getReference('HEAD').resolve();
    expect(ref.name()).toEqual('refs/heads/main');
    expect(ref.shorthand()).toEqual('main');
    expect(ref.type()).toEqual('Direct');
    expect(ref.target()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(ref.isBranch()).toBe(true);
    expect(ref.symbolicTarget()).toBeNull();
  });

  it('rename reference', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const ref = repo.getReference('HEAD').resolve();
    ref.rename('refs/heads/main2');
    const newRef = repo.getReference('refs/heads/main2');
    expect(newRef.target()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
  });

  it('returns null if reference does not exists', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    expect(repo.findReference('UNKNOWN')).toBe(null);
    expect(repo.findReference('foo//bar')).toBe(null);
  });

  const HEAD = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
  const PARENT = 'b33e0101b828225f77eeff4dfa31259dcf379002';

  it.each([
    ['refs/heads/dev', 'isBranch', 'dev'],
    ['refs/tags/v1', 'isTag', 'v1'],
    ['refs/remotes/origin/main', 'isRemote', 'origin/main'],
    ['refs/notes/commits', 'isNote', 'notes/commits'],
  ])('%s: only %s() is true and the short name is %s', async (name, kind, shorthand) => {
    const p = await useFixture('commits');
    await fs.appendFile(path.join(p, '.git', 'packed-refs'), `${HEAD} ${name}\n`);
    const reference = (await openRepository(p)).getReference(name);
    const kinds = (['isBranch', 'isTag', 'isRemote', 'isNote'] as const).filter(x => reference[x]());
    expect(kinds).toEqual([kind]);
    expect(reference.shorthand()).toBe(shorthand);
  });

  it('peels a tag to its tree', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const commit = repo.getCommit(HEAD);
    const tag = repo.createTag('v1', commit.asObject(), 'message', { tagger: signature });
    const reference = repo.getReference('refs/tags/v1');
    expect(reference.target()).toBe(tag);
    expect(reference.targetPeel()).toBeNull();
    expect(reference.peelToTree().id()).toBe(commit.treeId());
  });

  it('gives the peeled target that git packed with a tag', async () => {
    const p = await useFixture('commits');
    const tag = 'd'.repeat(40);
    const packed = `# pack-refs with: peeled fully-peeled sorted \n${tag} refs/tags/annotated\n^${HEAD}\n`;
    await fs.writeFile(path.join(p, '.git', 'packed-refs'), packed);
    const repo = await openRepository(p);
    expect(repo.getReference('refs/tags/annotated').target()).toBe(tag);
    expect(repo.getReference('refs/tags/annotated').targetPeel()).toBe(HEAD);
    expect(repo.getReference('refs/heads/main').targetPeel()).toBeNull();
  });

  it('deletes a reference, but not one that changed since it was looked up', async () => {
    const repo = await openRepository(await useFixture('commits'));
    repo.createBranch('dev', repo.getCommit(HEAD));
    const stale = repo.getReference('refs/heads/dev');
    repo.createBranch('dev', repo.getCommit(PARENT), { force: true });

    expect(() => stale.delete()).toThrow(expect.objectContaining({ code: 'Modified' }));
    expect(repo.getReference('refs/heads/dev').target()).toBe(PARENT);

    repo.getReference('refs/heads/dev').delete();
    expect(repo.findReference('refs/heads/dev')).toBeNull();
  });

  it('renames to an existing name only with force, and logs the message', async () => {
    const repo = await openRepository(await useFixture('commits'));
    repo.createBranch('dev', repo.getCommit(PARENT));
    repo.createBranch('taken', repo.getCommit(HEAD));
    const dev = repo.getReference('refs/heads/dev');

    expect(() => dev.rename('refs/heads/taken')).toThrow(expect.objectContaining({ code: 'Exists' }));
    expect(repo.getReference('refs/heads/taken').target()).toBe(HEAD);

    const renamed = dev.rename('refs/heads/taken', { force: true, logMessage: 'replaced' });
    expect(renamed.name()).toBe('refs/heads/taken');
    expect(repo.getReference('refs/heads/taken').target()).toBe(PARENT);
    expect(repo.findReference('refs/heads/dev')).toBeNull();
    expect(repo.reflog('refs/heads/taken').get(0)?.message()).toBe('replaced');
  });
});
