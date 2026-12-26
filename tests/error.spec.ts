import { createHash } from 'node:crypto';
import fs from 'node:fs/promises';
import path from 'node:path';
import { deflateSync } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import {
  cloneRepository,
  GitError,
  type GitErrorClass,
  type GitErrorCode,
  initRepository,
  isGitError,
  isPullConflictError,
  isPushRejectedError,
  openRepository,
} from '../index';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

const signature = { name: 'Seokju Na', email: 'seokju.me@toss.im' };
const missingOid = '0123456789012345678901234567890123456789';

async function catchError(act: () => unknown): Promise<unknown> {
  try {
    await act();
  } catch (e) {
    return e;
  }
  throw new Error('expected to throw');
}

async function writeCommitWithInvalidUtf8Message(repoPath: string, treeId: string) {
  const content = Buffer.concat([
    Buffer.from(`tree ${treeId}\nauthor a <a@b.c> 0 +0000\ncommitter a <a@b.c> 0 +0000\n\n`, 'utf8'),
    Buffer.from([0xff, 0xfe, 0x0a]),
  ]);
  const object = Buffer.concat([Buffer.from(`commit ${content.length}\0`, 'utf8'), content]);
  const oid = createHash('sha1').update(object).digest('hex');
  const objectPath = path.join(repoPath, '.git', 'objects', oid.slice(0, 2), oid.slice(2));
  await fs.mkdir(path.dirname(objectPath), { recursive: true });
  await fs.writeFile(objectPath, deflateSync(object));
  return oid;
}

describe('GitError', () => {
  it.each<{
    name: string;
    act: () => Promise<unknown>;
    code: GitErrorCode;
    errorClass: GitErrorClass;
    message?: string;
  }>([
    {
      name: 'missing object',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.getCommit(missingOid);
      },
      code: 'NotFound',
      errorClass: 'Odb',
      message: `object not found - no match for id (${missingOid})`,
    },
    {
      name: 'missing reference',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.getReference('refs/heads/not-exists');
      },
      code: 'NotFound',
      errorClass: 'Reference',
      message: "reference 'refs/heads/not-exists' not found",
    },
    {
      name: 'option that the transport does not support',
      act: async () => {
        const source = await useFixture('commits');
        return cloneRepository(source, await makeTmpDir('shallow'), { fetch: { depth: 1 } });
      },
      code: 'NotSupported',
      errorClass: 'Net',
      message: 'shallow fetch is not supported by the local transport',
    },
    {
      name: 'head of an unborn repository',
      act: async () => {
        const repo = await initRepository(await makeTmpDir('unborn'));
        return repo.head();
      },
      code: 'UnbornBranch',
      errorClass: 'Reference',
    },
    {
      name: 'existing branch',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.createBranch('main', repo.getCommit(repo.head().target()!));
      },
      code: 'Exists',
      errorClass: 'Reference',
    },
    {
      name: 'existing tag',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        const target = repo.getCommit(repo.head().target()!).asObject();
        repo.createTag('v1', target, 'v1', { tagger: signature });
        return repo.createTag('v1', target, 'v1', { tagger: signature });
      },
      code: 'Exists',
      errorClass: 'Tag',
    },
    {
      name: 'ambiguous short id',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.revparseSingle('a');
      },
      code: 'Ambiguous',
      errorClass: 'Object',
    },
    {
      name: 'invalid revspec',
      act: async () => {
        const repo = await openRepository(await useFixture('revparse'));
        return repo.revparseSingle('main..other');
      },
      code: 'InvalidSpec',
      errorClass: 'Invalid',
    },
    {
      name: 'checkout that would overwrite local changes',
      act: async () => {
        const p = await useFixture('commits');
        const repo = await openRepository(p);
        await fs.writeFile(path.join(p, 'added.txt'), 'added');
        const index = repo.index();
        index.addPath('added.txt');
        index.write();
        return repo.checkoutIndex();
      },
      code: 'Conflict',
      errorClass: 'Checkout',
    },
    {
      name: 'non-fast-forward push (async)',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        const bare = await makeTmpDir('bare');
        await initRepository(bare, { bare: true });
        const remote = repo.createRemote('dest', bare);
        await remote.push(['refs/heads/main:refs/heads/main']);
        const revwalk = repo.revwalk();
        revwalk.pushHead();
        revwalk.next();
        const parent = revwalk.next()!;
        const diverged = repo.commit(repo.head().peelToTree(), 'diverged', {
          author: signature,
          committer: signature,
          parents: [parent],
        });
        repo.createBranch('diverged', repo.getCommit(diverged));
        return remote.push(['refs/heads/diverged:refs/heads/main']);
      },
      code: 'NotFastForward',
      errorClass: 'Reference',
    },
    {
      name: 'pull from a missing remote (async)',
      act: async () => {
        const repo = await openRepository(await useFixture('commits'));
        return repo.pull({ remote: 'missing', branch: 'main' });
      },
      code: 'NotFound',
      errorClass: 'Config',
    },
    {
      name: 'open a path that is not a repository (async)',
      act: async () => openRepository(await useFixture('notgit'), { noSearch: true }),
      code: 'NotFound',
      errorClass: 'Repository',
    },
  ])('$name', async ({ act, code, errorClass, message }) => {
    const error = await catchError(act);
    expect(error).toBeInstanceOf(GitError);
    expect(error).toBeInstanceOf(Error);
    expect(isGitError(error)).toBe(true);
    const gitError = error as GitError;
    expect(gitError).toMatchObject({ name: 'GitError', code, errorClass });
    expect(gitError.rawCode).toBeTypeOf('number');
    expect(gitError.rawClass).toBeTypeOf('number');
    expect(gitError.message).not.toMatch(/^libgit2 error:|; class=|; code=/);
    expect(gitError.stack).toMatch(/^GitError: /);
    if (message != null) {
      expect(gitError.message).toBe(message);
    }
  });

  it('exposes libgit2 numeric code and class', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const error = await catchError(() => repo.getCommit(missingOid));
    expect(error).toMatchObject({ code: 'NotFound', rawCode: -3, errorClass: 'Odb', rawClass: 9 });
  });

  it('keeps the JS call site in the stack of a synchronous error', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const error = await catchError(() => repo.getCommit(missingOid));
    expect((error as Error).stack).toContain('error.spec.ts');
  });

  it('raises es-git errors as plain errors with a stable code', async () => {
    const p = await useFixture('commits');
    const treeId = (await openRepository(p)).head().peelToTree().id();
    const oid = await writeCommitWithInvalidUtf8Message(p, treeId);
    const repo = await openRepository(p);
    const error = await catchError(() => repo.getCommit(oid).message());
    expect(error).toBeInstanceOf(Error);
    expect(error).not.toBeInstanceOf(GitError);
    expect(isGitError(error)).toBe(false);
    expect(error).toMatchObject({ code: 'InvalidUtf8' });
  });

  it.each([
    ['plain Error', new Error('object not found')],
    ['Error with a GitError-like shape', Object.assign(new Error('x'), { name: 'GitError', code: 'NotFound' })],
    ['null', null],
    ['undefined', undefined],
    ['string', 'GitError'],
    ['object', { code: 'NotFound', errorClass: 'Odb' }],
    ['object with the code of a push rejection', { code: 'PushRejected', references: [] }],
    ['GitError made without its fields', new GitError('x')],
    ['Error with only the code of a push rejection', Object.assign(new Error('x'), { code: 'PushRejected' })],
    ['Error with only the code of a pull conflict', Object.assign(new Error('x'), { code: 'IndexConflict' })],
    ['Error with a code that is not a string', Object.assign(new Error('x'), { code: 1 })],
  ])('no error guard accepts %s', (_, value) => {
    expect([isGitError, isPullConflictError, isPushRejectedError].map(guard => guard(value))).toEqual([
      false,
      false,
      false,
    ]);
  });
});
