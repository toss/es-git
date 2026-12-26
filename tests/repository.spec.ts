import './no-git-config';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import {
  cloneRepository,
  discoverRepository,
  initRepository,
  openRepository,
  RepositoryInitMode,
  type RepositoryInitOptions,
} from '../index';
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

  it.each(['description', 'other'])('init writes the description with a template that has the file %s', async file => {
    const templatePath = await makeTmpDir('template');
    await fs.writeFile(path.join(templatePath, file), 'from the template');
    const p = await makeTmpDir('repository');

    const repo = await initRepository(p, { templatePath, description: 'mine' });
    const read = () => fs.readFile(path.join(repo.path(), 'description'), 'utf8');
    expect(await read()).toBe('mine');

    await initRepository(p, { templatePath, description: 'again' });
    expect(await read()).toBe('mine');
  });

  it.each([
    { bare: true, file: 'description' },
    { bare: false, file: '.git/description' },
  ])('init with a description keeps the file $file that was there before', async ({ bare, file }) => {
    const p = await makeTmpDir('repository');
    await fs.mkdir(path.dirname(path.join(p, file)), { recursive: true });
    await fs.writeFile(path.join(p, file), 'own');

    await initRepository(p, { bare, description: 'mine' });

    expect(await fs.readFile(path.join(p, file), 'utf8')).toBe('own');
  });

  it('init git repository with options', async () => {
    const p = await useFixture('notgit');
    const repo = await initRepository(p, { bare: true, initialHead: 'my-branch' });
    expect(repo.isBare()).toBe(true);
    expect(repo.getReference('HEAD').symbolicTarget()).toBe('refs/heads/my-branch');
  });

  it('init creates missing parent directories unless `mkpath` and `mkdir` are off', async () => {
    const p = await makeTmpDir('init');
    await expect(initRepository(path.join(p, 'a', 'b'), { mkpath: false })).rejects.toMatchObject({ errorClass: 'Os' });
    await expect(initRepository(path.join(p, 'c'), { mkpath: false, mkdir: false })).rejects.toMatchObject({
      errorClass: 'Os',
    });
    expect(await fs.readdir(p)).toEqual([]);

    await initRepository(path.join(p, 'c'), { mkpath: false });
    await initRepository(path.join(p, 'a', 'b'));

    expect(await fs.readdir(path.join(p, 'c'))).toEqual(['.git']);
    expect(await fs.readdir(path.join(p, 'a', 'b'))).toEqual(['.git']);
  });

  it('init opens an existing repository again unless `noReinit` is set', async () => {
    const p = await useFixture('commits');
    const repo = await initRepository(p);
    expect(repo.head().target()).toBe('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    await expect(initRepository(p, { noReinit: true })).rejects.toMatchObject({ code: 'Exists' });
  });

  it('init with a separate working directory', async () => {
    const p = await makeTmpDir('init');
    const gitDir = path.join(p, 'separate');

    const repo = await initRepository(gitDir, { noDotgitDir: true, workdirPath: '../work' });

    expect(repo.isBare()).toBe(false);
    expect(await fs.realpath(repo.path())).toBe(await fs.realpath(gitDir));
    expect(await fs.realpath(repo.workdir()!)).toBe(await fs.realpath(path.join(p, 'work')));
    expect((await openRepository(path.join(p, 'work'))).path()).toBe(repo.path());
  });

  it('init copies the files of the template', async () => {
    const templatePath = await makeTmpDir('template');
    await fs.writeFile(path.join(templatePath, 'from-template'), 'template');
    const p = await makeTmpDir('init');
    await initRepository(p, { templatePath });
    expect(await fs.readFile(path.join(p, '.git', 'from-template'), 'utf8')).toBe('template');
  });

  it('init copies the files of init.templateDir unless externalTemplate is off', async () => {
    const home = await makeTmpDir('home');
    await fs.mkdir(path.join(home, 'template'));
    await fs.writeFile(path.join(home, 'template', 'from-template'), 'template');
    await fs.writeFile(path.join(home, '.gitconfig'), '[init]\n\ttemplateDir = ~/template\n');
    const p = await makeTmpDir('init');
    const init = async (name: string, options: RepositoryInitOptions) => {
      // libgit2 looks up the home directory once per process.
      execFileSync(
        process.execPath,
        ['-e', `require('./index').initRepository(process.argv[1], ${JSON.stringify(options)})`, path.join(p, name)],
        { cwd: path.join(__dirname, '..'), env: { ...process.env, HOME: home, USERPROFILE: home } }
      );
      return (await fs.readdir(path.join(p, name, '.git'))).includes('from-template');
    };
    expect(await init('default', {})).toBe(true);
    expect(await init('off', { externalTemplate: false })).toBe(false);
  });

  it('init keeps the description of a repository that the path reaches through a missing directory', async () => {
    const p = await makeTmpDir('init');
    const existing = await initRepository(path.join(p, 'project'), { description: 'kept' });

    await initRepository(`${p}/missing/../project`, { description: 'new' });

    expect(await fs.readFile(path.join(existing.path(), 'description'), 'utf8')).toBe('kept');
  });

  it.each([
    true,
    false,
  ])('init keeps the description of a repository that the template links to, bare=%s', async bare => {
    const p = await makeTmpDir('init');
    const other = await initRepository(path.join(p, 'other'), { description: 'kept' });
    const templatePath = path.join(p, 'template');
    await fs.mkdir(templatePath);
    await fs.writeFile(path.join(templatePath, '.git'), `gitdir: ${other.path()}\n`);

    await initRepository(path.join(p, 'new'), { bare, templatePath, description: 'new' });

    expect(await fs.readFile(path.join(other.path(), 'description'), 'utf8')).toBe('kept');
  });

  it('init writes the description, the remote and the initial head', async () => {
    const p = await makeTmpDir('init');

    const repo = await initRepository(p, {
      externalTemplate: false,
      description: 'my description',
      originUrl: 'https://example.com/repo.git',
      initialHead: 'refs/heads/verbatim',
    });

    expect(await fs.readFile(path.join(p, '.git', 'description'), 'utf8')).toBe('my description');
    expect(repo.config().getString('remote.origin.url')).toBe('https://example.com/repo.git');
    expect(repo.getReference('HEAD').symbolicTarget()).toBe('refs/heads/verbatim');
  });

  it('init shares the repository with mode SharedAll', { skip: isTarget('win32') }, async () => {
    const p = await makeTmpDir('init');
    const repo = await initRepository(p, { mode: RepositoryInitMode.SharedAll });
    expect(repo.config().getString('core.sharedRepository')).toBe('2');
    expect((await fs.stat(path.join(p, '.git'))).mode & 0o777).toBe(0o777);
  });

  it('open git bare repository', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(path.join(p, '.git'), { bare: true });
    expect(repo.isBare()).toBe(true);
    expect(repo.workdir()).toBeNull();
  });

  it('open does not look for `.git` in the path with `noDotgit`', async () => {
    const p = await useFixture('empty');
    await expect(openRepository(p, { noDotgit: true, noSearch: true })).rejects.toMatchObject({ code: 'NotFound' });
    const repo = await openRepository(path.join(p, '.git'), { noDotgit: true, noSearch: true });
    expect(repo.path()).toBe((await openRepository(p)).path());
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

  it.each([
    ['discover', discoverRepository],
    ['open', openRepository],
  ])('%s git repository above a directory, but not above a ceiling directory', async (_, search) => {
    const p = await fs.realpath(await useFixture('empty'));
    const nested = path.join(p, 'a', 'b');
    await fs.mkdir(nested, { recursive: true });
    const above = await search(nested, { ceilingDirs: [path.dirname(p)] });
    expect(above.path()).toBe((await openRepository(p)).path());
    await expect(search(nested, { ceilingDirs: [path.join(p, 'a')] })).rejects.toThrow(
      expect.objectContaining({ code: 'NotFound' })
    );
  });

  it('clone from local', async () => {
    const localPath = await useFixture('commits');
    const p = await makeTmpDir('clone');
    await cloneRepository(localPath, p);
    await expect(fs.readFile(path.join(p, 'first'), 'utf8')).resolves.toEqual(expect.stringContaining('first'));
  });

  it('clone checks out the given branch', async () => {
    const source = await useFixture('commits');
    const sourceRepo = await openRepository(source);
    const parent = 'b33e0101b828225f77eeff4dfa31259dcf379002';
    sourceRepo.createBranch('older', sourceRepo.getCommit(parent));

    const p = path.join(await makeTmpDir('clone'), 'repo');
    const repo = await cloneRepository(source, p, { branch: 'older' });

    expect(repo.head().name()).toBe('refs/heads/older');
    expect(repo.head().target()).toBe(parent);
    expect((await fs.readdir(p)).sort()).toEqual(['.git', 'first']);
    await expect(
      cloneRepository(source, path.join(await makeTmpDir('clone'), 'repo'), { branch: 'missing' })
    ).rejects.toMatchObject({ code: 'NotFound' });
  });

  it('clone without a working directory', async () => {
    const p = path.join(await makeTmpDir('clone'), 'repo.git');
    const repo = await cloneRepository(await useFixture('commits'), p, { bare: true });
    expect(repo.isBare()).toBe(true);
    expect(repo.workdir()).toBeNull();
    expect(repo.head().target()).toBe('a01e9888e46729ef4aa68953ba19b02a7a64eb82');
    expect(await fs.readdir(p)).not.toContain('first');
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

  it('detaches head at an annotated commit', async () => {
    const repo = await openRepository(await useFixture('commits'));
    const parent = 'b33e0101b828225f77eeff4dfa31259dcf379002';
    repo.setHeadDetachedFromAnnotated(repo.getAnnotatedCommit(repo.getCommit(parent)));
    expect(repo.isHeadDetached()).toBe(true);
    expect(repo.head().target()).toBe(parent);
  });

  it.each([
    ['Clean', []],
    ['Merge', ['MERGE_HEAD']],
    ['Revert', ['REVERT_HEAD']],
    ['RevertSequence', ['REVERT_HEAD', 'sequencer/todo']],
    ['CherryPick', ['CHERRY_PICK_HEAD']],
    ['CherryPickSequence', ['CHERRY_PICK_HEAD', 'sequencer/todo']],
    ['Bisect', ['BISECT_LOG']],
    ['Rebase', ['rebase-apply/rebasing']],
    ['RebaseInteractive', ['rebase-merge/interactive']],
    ['RebaseMerge', ['rebase-merge/done']],
    ['ApplyMailbox', ['rebase-apply/applying']],
    ['ApplyMailboxOrRebase', ['rebase-apply/next']],
  ])('state is %s when git left the files %j', async (state, files) => {
    const p = await useFixture('empty');
    for (const file of files) {
      const target = path.join(p, '.git', file);
      await fs.mkdir(path.dirname(target), { recursive: true });
      await fs.writeFile(target, '');
    }
    expect((await openRepository(p)).state()).toBe(state);
  });
});
