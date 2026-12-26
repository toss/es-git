import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { cloneRepository, discoverRepository, initRepository, openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';
import { hasGit, serveGitRepositories } from './http-server';
import { makeTmpDir } from './tmp';

describe('Repository', () => {
  it('init git repository', async () => {
    const p = await useFixture('notgit');
    const repo = await initRepository(p);
    expect(repo.path()).toBe((await openRepository(p, { noSearch: true })).path());
    expect(repo.isBare()).toBe(false);
    expect(repo.isEmpty()).toBe(true);
  });

  it('init git repository with options', async () => {
    const p = await useFixture('notgit');
    const repo = await initRepository(p, { bare: true, initialHead: 'my-branch' });
    expect(repo.isBare()).toBe(true);
    expect(repo.getReference('HEAD').symbolicTarget()).toBe('refs/heads/my-branch');
  });

  it('open git bare repository', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(path.join(p, '.git'), { bare: true });
    expect(repo.isBare()).toBe(true);
  });

  it('open git repository in sub directory', async () => {
    const p = await useFixture('empty');
    const subdir = path.join(p, 'a', 'b', 'c');
    await fs.mkdir(subdir, { recursive: true });
    expect((await openRepository(subdir)).path()).toBe((await openRepository(p)).path());
    await expect(() => openRepository(subdir, { noSearch: true })).rejects.toThrowError(
      expect.objectContaining({ code: 'NotFound', errorClass: 'Repository' })
    );
  });

  it('discover git repository above a directory, but not above a ceiling directory', async () => {
    const p = await fs.realpath(await useFixture('empty'));
    const nested = path.join(p, 'a', 'b');
    await fs.mkdir(nested, { recursive: true });
    const above = await discoverRepository(nested, { ceilingDirs: [path.dirname(p)] });
    expect(above.path()).toBe((await openRepository(p)).path());
    await expect(discoverRepository(nested, { ceilingDirs: [path.join(p, 'a')] })).rejects.toThrow(
      expect.objectContaining({ code: 'NotFound' })
    );
  });

  it('clone from local', async () => {
    const localPath = await useFixture('commits');
    const p = await makeTmpDir('clone');
    await cloneRepository(localPath, p);
    await expect(fs.readFile(path.join(p, 'first'), 'utf8')).resolves.toEqual(expect.stringContaining('first'));
  });

  it('rejects a missing password before cloning a local repository', async () => {
    const localPath = await useFixture('commits');
    const p = await makeTmpDir('clone');
    await expect(
      cloneRepository(localPath, p, { fetch: { credential: { type: 'Plain' } as any } })
    ).rejects.toMatchObject({
      code: 'InvalidArg',
      message: 'credential.password is required for Plain credentials',
    });
  });

  it('completes a clone that reports its progress', { skip: !hasGit }, async () => {
    const url = `${await serveGitRepositories(await useFixture('commits'))}/.git`;
    const transferProgress = vi.fn();
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository(url, p, { fetch: { callbacks: { transferProgress } } });
    expect(transferProgress).toHaveBeenCalled();
    expect(repo.state()).toBe('Clean');
    expect(repo.getRemote('origin').url()).toBe(url);
    expect(repo.head().target()).toBe('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
  });

  it('shallow clone', { skip: !hasGit }, async () => {
    const root = await useFixture('commits');
    const url = await serveGitRepositories(root);
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository(`${url}/.git`, p, { fetch: { depth: 1 } });
    expect(repo.isShallow()).toBe(true);
    const revwalk = repo.revwalk();
    revwalk.pushHead();
    expect(revwalk.next()).toEqual('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(revwalk.next()).toBeNull();
  });

  it('clone from a remote with a publicly trusted certificate', {
    skip: isTarget('linux', undefined, 'gnu'),
  }, async () => {
    const p = await makeTmpDir('clone');
    const repo = await cloneRepository('https://github.com/seokju-na/dummy-repo', p);
    expect(repo.getRemote('origin').url()).toBe('https://github.com/seokju-na/dummy-repo');
    expect(repo.state()).toBe('Clean');
    expect(repo.head().name()).toBe('refs/heads/main');
  });

  it('set head', async () => {
    const p = await useFixture('revparse');
    const repo = await openRepository(p);
    repo.setHead('refs/heads/other');
    const ref = repo.head();
    expect(ref.name()).toEqual('refs/heads/other');
    expect(ref.shorthand()).toEqual('other');
    expect(ref.type()).toEqual('Direct');
    expect(ref.target()).toEqual('b580e5f5030f508a3658a4155f44cdd9754950c5');
    expect(ref.isBranch()).toBe(true);
    expect(ref.symbolicTarget()).toBeNull();
  });
});
