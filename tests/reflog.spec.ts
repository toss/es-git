import { beforeEach, describe, expect, it } from 'vitest';
import { openRepository, type Reflog, type Repository } from '../index';
import { commitFiles, signature, switchBranch, useFixture } from './fixtures';

function summarize(reflog: Reflog) {
  return [...reflog.iter()].map(entry => ({
    oldId: entry.oldId(),
    newId: entry.newId(),
    message: entry.message(),
  }));
}

describe('reflog', () => {
  let repo: Repository;

  beforeEach(async () => {
    repo = await openRepository(await useFixture('empty'));
  });

  it('lists the commits and checkouts of HEAD from the newest', async () => {
    const base = repo.head().target()!;
    const c1 = await commitFiles(repo, {}, 'c1');
    switchBranch(repo, 'feature', c1);
    const c2 = await commitFiles(repo, {}, 'c2');

    const reflog = repo.reflog('HEAD');

    expect(summarize(reflog)).toEqual([
      { oldId: c1, newId: c2, message: 'commit: c2' },
      { oldId: c1, newId: c1, message: 'checkout: moving from main to feature' },
      { oldId: base, newId: c1, message: 'commit: c1' },
    ]);
    expect(reflog.len()).toBe(3);
    expect(reflog.isEmpty()).toBe(false);
    expect(reflog.get(0)!.newId()).toBe(c2);
    expect(reflog.get(0)!.committer()).toMatchObject(signature);
    expect(reflog.get(3)).toBeNull();
  });

  it.each(['appended', null])('appends and writes an entry with the message %j', async message => {
    const c1 = await commitFiles(repo, {}, 'c1');
    const c2 = await commitFiles(repo, {}, 'c2');

    const reflog = repo.reflog('HEAD');
    reflog.append(c1, signature, message);
    reflog.write();

    const updated = repo.reflog('HEAD');
    expect(updated.len()).toBe(3);
    expect(summarize(updated)[0]).toEqual({ oldId: c2, newId: c1, message });
    expect(updated.get(0)!.committer()).toMatchObject(signature);
  });

  it.each([undefined, true])('removes an entry with rewritePreviousEntry %s', async rewritePreviousEntry => {
    const base = repo.head().target()!;
    const c1 = await commitFiles(repo, {}, 'c1');
    const c2 = await commitFiles(repo, {}, 'c2');
    const c3 = await commitFiles(repo, {}, 'c3');

    const reflog = repo.reflog('HEAD');
    reflog.remove(1, rewritePreviousEntry);
    reflog.write();

    expect(summarize(repo.reflog('HEAD'))).toEqual([
      { oldId: rewritePreviousEntry ? c1 : c2, newId: c3, message: 'commit: c3' },
      { oldId: base, newId: c1, message: 'commit: c1' },
    ]);
  });

  it.each(['new', 'main'])('renames a reflog to %s and replaces what is there', async name => {
    const c1 = await commitFiles(repo, {}, 'c1');
    switchBranch(repo, 'old', c1);
    await commitFiles(repo, {}, 'c2');
    const entries = summarize(repo.reflog('refs/heads/old'));
    expect(entries).toHaveLength(2);

    repo.reflogRename('refs/heads/old', `refs/heads/${name}`);

    expect(summarize(repo.reflog(`refs/heads/${name}`))).toEqual(entries);
    expect(repo.reflog('refs/heads/old').isEmpty()).toBe(true);
  });

  it('deletes a reflog', async () => {
    await commitFiles(repo, {}, 'c1');
    expect(repo.reflog('refs/heads/main').len()).toBe(1);

    repo.reflogDelete('refs/heads/main');

    const deleted = repo.reflog('refs/heads/main');
    expect(deleted.len()).toBe(0);
    expect(deleted.isEmpty()).toBe(true);
  });
});
