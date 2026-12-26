import fs from 'node:fs/promises';
import path from 'node:path';
import { inflateSync } from 'node:zlib';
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
import { runProbe } from './probe';

const HEAD_COMMIT = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
const PARENT_COMMIT = 'b33e0101b828225f77eeff4dfa31259dcf379002';

function rebaseHeadInMemory(repo: Repository) {
  const rebase = repo.rebase(
    repo.getAnnotatedCommit(repo.getCommit(HEAD_COMMIT)),
    repo.getAnnotatedCommit(repo.getCommit(PARENT_COMMIT)),
    undefined,
    { inMemory: true }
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
    const noteAuthor = { name: 'Note Author', email: 'note@example.com' };
    repo.note(HEAD_COMMIT, 'note', { author: noteAuthor, committer: noteAuthor });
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
      { inMemory: true }
    );
    rebase.next();
    const oid = rebase.commit({ committer: source.committer() });

    expect(repo.getCommit(oid).committer()).toEqual(original);
  });

  const now = (): number => Math.floor(Date.now() / 1000);
  const localOffset = (): number => 0 - new Date().getTimezoneOffset();

  it.each<{ given: Partial<SignaturePayload>; timestamp: () => number; offset: () => number }>([
    { given: {}, timestamp: now, offset: localOffset },
    { given: { offset: 540 }, timestamp: now, offset: () => 540 },
    { given: { timestamp: 1_700_000_000 }, timestamp: () => 1_700_000_000, offset: () => 0 },
  ])('fills in what $given omits', async ({ given, timestamp, offset }) => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const signature = { ...identity, ...given };
    const earliest = timestamp();
    const oid = repo.commit(repo.head().peelToTree(), 'commit', {
      author: signature,
      committer: signature,
      parents: [HEAD_COMMIT],
    });
    const latest = timestamp();

    for (const written of [repo.getCommit(oid).committer(), createSignature(signature)]) {
      expect(written.offset).toBe(offset());
      expect(written.timestamp).toBeGreaterThanOrEqual(earliest);
      expect(written.timestamp).toBeLessThanOrEqual(latest + 1);
    }
  });

  /** `UTC-5` with daylight saving time that starts two hours from now. */
  const dstStartsSoon = () => {
    const start = new Date(Date.now() - 3 * 60 * 60 * 1000);
    const day = Math.floor((start.getTime() - Date.UTC(start.getUTCFullYear(), 0, 1)) / (24 * 60 * 60 * 1000));
    return `XST5XDT,${day}/${start.getUTCHours()}:${start.getUTCMinutes()},${(day + 60) % 365}/2`;
  };

  // Alpine has no tzdata, so these are POSIX strings instead of names. Windows ignores TZ.
  it.skipIf(process.platform === 'win32').each([
    { tz: 'KST-9', local: 540 },
    { tz: 'IST-5:30', local: 330 },
    { tz: 'MST7', local: -420 },
    { tz: dstStartsSoon(), local: -300 },
  ])('uses the offset of $tz only when time and offset are both omitted', async ({ tz, local }) => {
    const p = await useFixture('commits');
    const env = { ...process.env, TZ: tz };

    expect(await runProbe('signature-timezone-probe.cjs', [p, HEAD_COMMIT], { env })).toEqual({
      noAuthor: local,
      identityOnly: local,
      created: local,
      timestampOnly: 0,
      offsetOnly: 60,
    });
  });

  it.each(Object.keys(writePaths))('%s rejects the removed timeOptions property', async name => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'untracked'), 'untracked');
    const signature = { ...identity, timeOptions: { timestamp: 1_700_000_000, offset: 540 } };

    expect(() => writePaths[name]!(repo, signature)).toThrow(/invalid signature: timeOptions .* timestamp and offset/);
  });

  it('accepts timeOptions when it is undefined', () => {
    const written = { ...identity, timestamp: 1_700_000_000, offset: 540 };
    const signature = { ...written, timeOptions: undefined };

    expect(createSignature(signature)).toEqual(written);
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

  it('accepts the limits of the timestamp and the offset', () => {
    const limits = [
      { ...identity, timestamp: 0, offset: 899 },
      { ...identity, timestamp: 4_294_967_295, offset: -899 },
    ];
    expect(limits.map(createSignature)).toEqual(limits);
  });

  it('writes a configured name that is not UTF-8 as it is', async () => {
    const p = await useFixture('commits');
    const name = Buffer.from('Ren\xe9', 'latin1');
    const config = [Buffer.from('[user]\n\tname = '), name, Buffer.from('\n\temail = rene@example.com\n')];
    await fs.appendFile(path.join(p, '.git/config'), Buffer.concat(config));
    const repo = await openRepository(p);

    const oid = repo.commit(repo.head().peelToTree(), 'commit', { parents: [HEAD_COMMIT] });

    const object = inflateSync(await fs.readFile(path.join(p, '.git/objects', oid.slice(0, 2), oid.slice(2))));
    expect(object.toString('latin1')).toContain('\nauthor Ren\xe9 <rene@example.com> ');
  });

  const target = (repo: Repository) => repo.getCommit(repo.head().target()!);
  const calls: [string, (repo: Repository, identity: SignaturePayload) => unknown][] = [
    ['createTag tagger', (repo, tagger) => repo.createTag('v1', target(repo).asObject(), 'message', { tagger })],
    [
      'createAnnotationTag tagger',
      (repo, tagger) => repo.createAnnotationTag('v1', target(repo).asObject(), 'message', { tagger }),
    ],
    ['amend author', (repo, author) => target(repo).amend({ author })],
    ['amend committer', (repo, committer) => target(repo).amend({ committer })],
    ['note author', (repo, author) => repo.note(target(repo).id(), 'note', { author })],
    ['note committer', (repo, committer) => repo.note(target(repo).id(), 'note', { committer })],
    ['deleteNote author', (repo, author) => repo.deleteNote(target(repo).id(), { author })],
    ['deleteNote committer', (repo, committer) => repo.deleteNote(target(repo).id(), { committer })],
    ['stashSave stasher', (repo, stasher) => repo.stashSave({ stasher })],
    ['Rebase.commit author', (repo, author) => startRebase(repo).commit({ author, committer: valid })],
    ['Rebase.finish signature', (repo, signature) => startRebase(repo).finish(signature)],
  ];
  const valid = { name: 'es-git', email: 'es-git@example.com' };
  const startRebase = (repo: Repository) => {
    const head = repo.getAnnotatedCommit(target(repo));
    return repo.rebase(head, head, null, { inMemory: true });
  };

  it.each(
    calls.flatMap(([name, call]) => [
      { name, call, field: 'a NUL in the name', value: { name: 'a\0b' }, code: 'InvalidArg', reason: '`name`' },
      { name, call, field: 'a NUL in the email', value: { email: 'a\0b' }, code: 'InvalidArg', reason: '`email`' },
      {
        name,
        call,
        field: 'an empty name',
        value: { name: '' },
        code: 'GenericError',
        reason: 'empty name or email',
      },
    ])
  )('$name with $field throws instead of using the configured identity', async ({ call, value, code, reason }) => {
    const repo = await openRepository(await useFixture('commits'));
    repo.config().setString('user.name', 'Configured');
    repo.config().setString('user.email', 'configured@example.com');

    expect(() => call(repo, { ...valid, ...value })).toThrow(
      expect.objectContaining({ code, message: expect.stringContaining(reason) })
    );
  });
});
