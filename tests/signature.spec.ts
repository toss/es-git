import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  createMailmapFromBuffer,
  createSignature,
  openRepository,
  type Repository,
  type Signature,
  type SignaturePayload,
} from '../index';
import { useFixture } from './fixtures';

const HEAD_COMMIT = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
const PARENT_COMMIT = 'b33e0101b828225f77eeff4dfa31259dcf379002';

function rebaseHeadInMemory(repo: Repository) {
  const rebase = repo.rebase(
    repo.getAnnotatedCommit(repo.getCommit(HEAD_COMMIT)),
    repo.getAnnotatedCommit(repo.getCommit(PARENT_COMMIT)),
    undefined,
    { inmemory: true }
  );
  rebase.next();
  return rebase;
}

type WritePath = (repo: Repository, signature: SignaturePayload) => Signature;

const writePaths: Record<string, WritePath> = {
  'repo.commit': (repo, signature) => {
    const tree = repo.head().peelToTree();
    const oid = repo.commit(tree, 'commit', { author: signature, committer: signature, parents: [HEAD_COMMIT] });
    return repo.getCommit(oid).committer();
  },
  'repo.commitCreateBuffer + commitSigned': (repo, signature) => {
    const tree = repo.head().peelToTree();
    const options = { author: signature, committer: signature, parents: [HEAD_COMMIT] };
    const content = repo.commitCreateBuffer(tree, 'signed', options);
    const oid = repo.commitSigned(content, '-----BEGIN PGP SIGNATURE-----\nx\n-----END PGP SIGNATURE-----');
    return repo.getCommit(oid).author();
  },
  'commit.amend': (repo, signature) => {
    const oid = repo.getCommit(HEAD_COMMIT).amend({ author: signature, committer: signature });
    return repo.getCommit(oid).author();
  },
  'rebase.commit': (repo, signature) => {
    const oid = rebaseHeadInMemory(repo).commit({ author: signature, committer: signature });
    return repo.getCommit(oid).committer();
  },
  'repo.createTag': (repo, signature) => {
    const oid = repo.createTag('v1', repo.getCommit(HEAD_COMMIT).asObject(), 'tag', { tagger: signature });
    return repo.getTag(oid).tagger()!;
  },
  'repo.createAnnotationTag': (repo, signature) => {
    const oid = repo.createAnnotationTag('v1', repo.getCommit(HEAD_COMMIT).asObject(), 'tag', { tagger: signature });
    return repo.getTag(oid).tagger()!;
  },
  'repo.stashSave': (repo, signature) => {
    const oid = repo.stashSave({ stasher: signature, includeUntracked: true });
    return repo.getCommit(oid).committer();
  },
  'repo.note': (repo, signature) => {
    repo.note(HEAD_COMMIT, 'note', { author: signature, committer: signature });
    return repo.getNote(HEAD_COMMIT).committer();
  },
  'repo.deleteNote': (repo, signature) => {
    repo.note(HEAD_COMMIT, 'note', { author: signature, committer: signature });
    repo.deleteNote(HEAD_COMMIT, { author: signature, committer: signature });
    return repo.getCommit(repo.getReference(repo.noteDefaultRef()).target()!).author();
  },
  'reflog.append': (repo, signature) => {
    const reflog = repo.reflog('HEAD');
    reflog.append(HEAD_COMMIT, signature, 'append');
    return reflog.get(0)!.committer();
  },
  'mailmap.resolveSignature': (_repo, signature) => createMailmapFromBuffer('').resolveSignature(signature),
  createSignature: (_repo, signature) => createSignature(signature),
};

describe('signature', () => {
  const identity = { name: 'Seokju Na', email: 'seokju.me@toss.im' };

  it.each(
    Object.keys(writePaths).flatMap(name => [
      { name, offset: 540 },
      { name, offset: -899 },
    ])
  )('$name writes timestamp and offset $offset as given', async ({ name, offset }) => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'untracked'), 'untracked');
    const written: Signature = { ...identity, timestamp: 1_700_000_000, offset };

    expect(writePaths[name]!(repo, written)).toEqual(written);
  });

  it('rebase.commit keeps the time of a committer read from a commit', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const original = { ...identity, timestamp: 1_700_000_000, offset: -300 };
    const tree = repo.head().peelToTree();
    const source = repo.getCommit(
      repo.commit(tree, 'source', { author: original, committer: original, parents: [PARENT_COMMIT] })
    );

    const rebase = repo.rebase(
      repo.getAnnotatedCommit(source),
      repo.getAnnotatedCommit(repo.getCommit(PARENT_COMMIT)),
      undefined,
      { inmemory: true }
    );
    rebase.next();
    const oid = rebase.commit({ committer: source.committer() });

    expect(repo.getCommit(oid).committer()).toEqual(original);
  });

  it('defaults timestamp to now and offset to 0 when omitted', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const before = Math.floor(Date.now() / 1000);
    const oid = repo.commit(repo.head().peelToTree(), 'commit', {
      author: identity,
      committer: identity,
      parents: [HEAD_COMMIT],
    });
    const after = Math.ceil(Date.now() / 1000);

    const committer = repo.getCommit(oid).committer();
    expect(committer.offset).toBe(0);
    expect(committer.timestamp).toBeGreaterThanOrEqual(before);
    expect(committer.timestamp).toBeLessThanOrEqual(after);
  });

  it.each([
    { field: 'offset', value: 1.5 },
    { field: 'offset', value: 900 },
    { field: 'offset', value: -900 },
    { field: 'offset', value: Number.NaN },
    { field: 'timestamp', value: 1_700_000_000.5 },
    { field: 'timestamp', value: Number.POSITIVE_INFINITY },
    { field: 'timestamp', value: -1 },
    { field: 'timestamp', value: 2 ** 32 },
  ])('rejects $field $value', async ({ field, value }) => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const signature = { ...identity, [field]: value };

    expect(() =>
      repo.commit(repo.head().peelToTree(), 'commit', {
        author: signature,
        committer: signature,
        parents: [HEAD_COMMIT],
      })
    ).toThrow(`invalid signature: ${field} must be an integer`);
  });
});
