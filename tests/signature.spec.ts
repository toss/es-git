import { describe, expect, it } from 'vitest';
import { createSignature, openRepository, type Repository, type SignaturePayload } from '../index';
import { useFixture } from './fixtures';

describe('signature', () => {
  it('create signature', () => {
    const sig = createSignature('Seokju Na', 'seokju.me@toss.im');
    expect(sig.name).toEqual('Seokju Na');
    expect(sig.email).toEqual('seokju.me@toss.im');
  });

  it('create signature with timestamp', () => {
    const sig = createSignature('Seokju Na', 'seokju.me@toss.im', {
      timestamp: 1734280068,
    });
    expect(sig.timestamp).toEqual(1734280068);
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
        code: 'GenericFailure',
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
