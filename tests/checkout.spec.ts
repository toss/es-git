import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { describe, expect, it } from 'vitest';
import { type CheckoutOptions, initRepository, openRepository, type Repository, type RepositoryState } from '../index';
import { commitFiles, switchBranch, useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

describe('checkout', () => {
  it('checkoutHead writes the files of the branch that HEAD moved to', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const base = repo.head().target()!;
    const tip = await commitFiles(repo, { file: 'main' }, 'main');
    repo.createBranch('other', repo.getCommit(base));

    repo.setHead('refs/heads/other');
    repo.checkoutHead({ force: true });
    expect(await fs.readdir(p)).toEqual(['.git']);

    repo.setHead('refs/heads/main');
    repo.checkoutHead({ force: true });

    repo.checkoutHead();
    expect(repo.head().target()).toBe(tip);
    expect(await fs.readFile(path.join(p, 'file'), 'utf8')).toBe('main');
  });

  it('conflict error when index is changed', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    await fs.writeFile(path.join(p, 'added.txt'), 'added');
    const index = repo.index();
    index.addPath('added.txt');
    index.write();

    const conflict = expect.objectContaining({ code: 'Conflict', errorClass: 'Checkout' });
    expect(() => repo.checkoutIndex()).toThrowError(conflict);
    expect(() => repo.checkoutIndex(index)).toThrowError(conflict);
  });

  describe('with dryRun', () => {
    const dryRun = true;

    async function readFiles(directory: string) {
      const names = (await fs.readdir(directory)).filter(x => x !== '.git');
      return Object.fromEntries(
        await Promise.all(names.map(async x => [x, await fs.readFile(path.join(directory, x), 'utf8')]))
      );
    }

    /** HEAD and `theirs` changed the file `first` in different ways since `base`. */
    async function createConflict() {
      const p = await useFixture('commits');
      const repo = await openRepository(p);
      const base = repo.head().target()!;
      const theirs = await commitFiles(repo, { first: 'theirs' }, 'theirs');
      switchBranch(repo, 'ours', base);
      const ours = await commitFiles(repo, { first: 'ours' }, 'ours');
      return { p, repo, ours, theirs };
    }

    it.each<{ name: string; state: RepositoryState; run: (repo: Repository, ours: string, theirs: string) => void }>([
      {
        name: 'merge',
        state: 'Merge',
        run: (repo, _, theirs) => repo.merge([repo.getAnnotatedCommit(repo.getCommit(theirs))], null, { dryRun }),
      },
      {
        name: 'cherrypick',
        state: 'CherryPick',
        run: (repo, _, theirs) => repo.cherrypick(repo.getCommit(theirs), { checkoutOptions: { dryRun } }),
      },
      {
        name: 'revert',
        state: 'Revert',
        run: (repo, _, theirs) => repo.revert(repo.getCommit(theirs), { checkoutOptions: { dryRun } }),
      },
      {
        name: 'checkoutIndex',
        state: 'Clean',
        run: (repo, ours, theirs) =>
          repo.checkoutIndex(repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs)), { dryRun }),
      },
    ])('$name puts conflicts into the index but not into files', async ({ state, run }) => {
      const { p, repo, ours, theirs } = await createConflict();
      const files = await readFiles(p);
      const gitFiles = await fs.readdir(repo.path());

      run(repo, ours, theirs);

      expect(await readFiles(p)).toEqual(files);
      expect(repo.index().hasConflicts()).toBe(true);
      expect(repo.state()).toBe(state);
      const added = (await fs.readdir(repo.path())).filter(x => !gitFiles.includes(x));
      expect(added.filter(x => !/^[A-Z_]+$/.test(x))).toEqual([]);
    });

    it.each<CheckoutOptions>([
      { removeUntracked: true },
      { removeIgnored: true },
      { force: true },
    ])('checkoutTree removes no file with %o', async options => {
      const { p, repo, theirs } = await createConflict();
      await fs.writeFile(path.join(p, '.gitignore'), 'ignored');
      for (const name of ['ignored', 'untracked', 'staged']) {
        await fs.writeFile(path.join(p, name), name);
      }
      const index = repo.index();
      index.addPath('staged');
      index.write();
      const files = await readFiles(p);

      repo.checkoutTree(repo.getObject(theirs), { ...options, dryRun });

      expect(await readFiles(p)).toEqual(files);
      expect(repo.index().getByPath('staged')).not.toBeNull();
    });

    it.each([
      { name: 'second', code: 'Exists' },
      { name: 'second/child', code: 'GenericError' },
      { name: 'missing/child', code: 'GenericError' },
      // Windows ignores the slash.
      ...(process.platform === 'win32'
        ? []
        : [
            { name: 'second/', code: 'Exists' },
            { name: 'dangling/', code: 'Exists' },
          ]),
    ])('rejects the targetDir $name, which libgit2 cannot create', async ({ name, code }) => {
      const { p, repo } = await createConflict();
      if (name === 'dangling/') {
        await fs.symlink('nowhere', path.join(p, 'dangling'));
      }
      const targetDir = path.join(p, name);
      const message = expect.stringMatching(/failed to make directory|cannot access component in path/);

      expect(() => repo.checkoutHead({ dryRun, targetDir })).toThrowError(expect.objectContaining({ code, message }));
    });

    it('leaves a directory alone that is in the way of its own', async () => {
      const { repo } = await createConflict();
      const ownDirectories = Array.from({ length: 50 }, (_, i) =>
        path.join(repo.path(), `es-git-dry-run-${process.pid}-${i}`)
      );
      for (const directory of ownDirectories) {
        await fs.mkdir(directory);
        await fs.writeFile(path.join(directory, 'kept'), '');
      }

      repo.checkoutHead({ dryRun, force: true });

      const kept = await Promise.all(ownDirectories.map(x => fs.readdir(x)));
      expect(kept.flat()).toHaveLength(ownDirectories.length);
    });

    it('Submodule.update removes no file with removeUntracked', async () => {
      const parent = await openRepository(await useFixture('commits'));
      const submodule = parent.submodule(pathToFileURL(await useFixture('commits')).href, 'child', true);
      const child = (await submodule.clone()).workdir()!;
      submodule.addFinalize();
      await fs.writeFile(path.join(child, 'untracked'), 'untracked');
      expect((await openRepository(child)).getStatusFile('untracked').wtNew).toBe(true);

      await submodule.update({ checkout: { dryRun, removeUntracked: true } });

      expect(await fs.readFile(path.join(child, 'untracked'), 'utf8')).toBe('untracked');
    });

    it('checkoutIndex still rejects a bare repository', async () => {
      const repo = await initRepository(await makeTmpDir('checkout'), { bare: true });

      expect(() => repo.checkoutIndex(null, { dryRun })).toThrowError(expect.objectContaining({ code: 'BareRepo' }));
    });
  });
});
