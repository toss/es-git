import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { describe, expect, it } from 'vitest';
import { type CheckoutOptions, initRepository, openRepository, type Repository, type RepositoryState } from '../index';
import { isTarget } from './env';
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

    it('does not create a targetDir that is missing', async () => {
      const { p, repo } = await createConflict();
      const targetDir = path.join(p, 'missing');
      repo.checkoutHead({ dryRun, targetDir });
      await expect(fs.stat(targetDir)).rejects.toMatchObject({ code: 'ENOENT' });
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

  /**
   * HEAD has `changed`, `kept` and `deleted`, and ignores `*.log`. In the other tree `changed` differs, `deleted` is
   * gone and `added` is new.
   */
  async function setup(files: Record<string, string | null> = {}) {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    repo.config().setBool('core.autocrlf', false);
    const common = { '.gitignore': '*.log\n', kept: 'kept' };
    const head = await commitFiles(repo, { ...common, changed: 'old', deleted: 'deleted' }, 'head');
    repo.index().removePath('deleted');
    const target = await commitFiles(repo, { ...common, changed: 'new', added: 'added' }, 'target', {
      parents: [head],
    });
    repo.index().removePath('added');
    await fs.rm(path.join(p, 'added'));
    await commitFiles(repo, { ...common, changed: 'old', deleted: 'deleted' }, 'again');
    for (const [name, content] of Object.entries(files)) {
      const file = path.join(p, name);
      await (content == null ? fs.rm(file) : fs.writeFile(file, content));
    }
    const read = async (dir = p) => {
      const names = (await fs.readdir(dir)).filter(name => name !== '.git' && name !== '.gitignore').sort();
      return Object.fromEntries(
        await Promise.all(names.map(async name => [name, await fs.readFile(path.join(dir, name), 'utf8')]))
      );
    };
    const staged = () => [...repo.index().entries()].map(entry => `${entry.path} ${entry.id}`);
    return { p, repo, tree: repo.getCommit(target).asObject(), read, staged };
  }

  const BEFORE = { changed: 'old', deleted: 'deleted', kept: 'kept' };
  const AFTER = { added: 'added', changed: 'new', kept: 'kept' };

  it.each<[CheckoutOptions, Record<string, string | null>, Record<string, string>]>([
    [{ updateOnly: true }, {}, { ...BEFORE, changed: 'new' }],
    [{ allowConflicts: true }, { changed: 'mine' }, { ...AFTER, changed: 'mine' }],
    [{ recreateMissing: true }, { kept: null }, AFTER],
    [{ removeUntracked: true }, { untracked: 'u', 'x.log': 'l' }, { ...AFTER, 'x.log': 'l' }],
    [{ removeIgnored: true }, { untracked: 'u', 'x.log': 'l' }, { ...AFTER, untracked: 'u' }],
  ])('checkoutTree with %j and the changes %j leaves %j', async (options, changes, expected) => {
    const { repo, tree, read } = await setup(changes);
    repo.checkoutTree(tree, options);
    expect(await read()).toEqual(expected);
  });

  it('writes nothing if a changed file is in the way', async () => {
    const { repo, tree, read, staged } = await setup({ changed: 'mine' });
    const before = staged();
    expect(() => repo.checkoutTree(tree)).toThrow(expect.objectContaining({ code: 'Conflict' }));
    expect(await read()).toEqual({ ...BEFORE, changed: 'mine' });
    expect(staged()).toEqual(before);
  });

  it('leaves the index alone if updateIndex is off', async () => {
    const { repo, tree, read, staged } = await setup();
    const before = staged();
    repo.checkoutTree(tree, { updateIndex: false });
    expect(await read()).toEqual(AFTER);
    expect(staged()).toEqual(before);
  });

  it('writes to targetDir and not to the working directory', async () => {
    const { repo, tree, read } = await setup();
    const targetDir = await makeTmpDir('checkout-target');
    repo.checkoutTree(tree, { targetDir, force: true });
    expect(await read(targetDir)).toEqual(AFTER);
    expect(await read()).toEqual(BEFORE);
  });

  it('overwrites an ignored file unless overwriteIgnored is off', async () => {
    const { p, repo, read } = await setup();
    const parents = [repo.head().target()!];
    const tracked = repo.getCommit(await commitFiles(repo, { 'x.log': 'tracked' }, 'log', { parents })).asObject();
    repo.index().removePath('x.log');
    await fs.writeFile(path.join(p, 'x.log'), 'ignored');

    expect(() => repo.checkoutTree(tracked, { overwriteIgnored: false })).toThrow(
      expect.objectContaining({ code: 'Conflict' })
    );
    expect(await read()).toEqual({ ...BEFORE, 'x.log': 'ignored' });
    repo.checkoutTree(tracked);
    expect(await read()).toEqual({ ...BEFORE, 'x.log': 'tracked' });
  });

  it('writes the content of the blob with disableFilters', async () => {
    const { p, repo, read } = await setup();
    await commitFiles(repo, { '.gitattributes': 'lines eol=crlf\n', lines: '1\n2\n' });
    const checkout = async (options: CheckoutOptions) => {
      await fs.rm(path.join(p, 'lines'));
      repo.checkoutHead({ force: true, ...options });
      return (await read()).lines;
    };
    expect(await checkout({})).toBe('1\r\n2\r\n');
    expect(await checkout({ disableFilters: true })).toBe('1\n2\n');
  });

  it('creates files and directories with filePerm and dirPerm', { skip: isTarget('win32') }, async () => {
    const { p, repo } = await setup();
    await fs.mkdir(path.join(p, 'directory'));
    await commitFiles(repo, { 'directory/file': '' });
    await fs.rm(path.join(p, 'directory'), { recursive: true });
    // No umask changes these modes or gives them by default.
    repo.checkoutHead({ force: true, dirPerm: 0o300, filePerm: 0o400 });
    const modeOf = async (name: string) => (await fs.stat(path.join(p, name))).mode & 0o777;
    try {
      expect([await modeOf('directory'), await modeOf('directory/file')]).toEqual([0o300, 0o400]);
    } finally {
      // The cleanup has to list the directory.
      await fs.chmod(path.join(p, 'directory'), 0o700);
    }
  });

  it.each<[CheckoutOptions, string | null]>([
    [{ useOurs: true }, 'ours\n'],
    [{ useTheirs: true }, 'theirs\n'],
    [{ skipUnmerged: true }, null],
    [
      { conflictStyleDiff3: true, ancestorLabel: 'A', ourLabel: 'O', theirLabel: 'T' },
      '<<<<<<< O\nours\n||||||| A\nbase\n=======\ntheirs\n>>>>>>> T\n',
    ],
  ])('checkoutIndex with %j writes a file with a conflict as %j', async (options, expected) => {
    const { p, repo } = await setup();
    const base = await commitFiles(repo, { conflict: 'base\n' });
    const theirs = await commitFiles(repo, { conflict: 'theirs\n' }, 'theirs', { parents: [base] });
    await commitFiles(repo, { conflict: 'ours\n' }, 'ours');
    repo.merge([repo.getAnnotatedCommit(repo.getCommit(theirs))]);
    await fs.rm(path.join(p, 'conflict'));

    repo.checkoutIndex(null, { force: true, ...options });

    if (expected == null) {
      await expect(fs.stat(path.join(p, 'conflict'))).rejects.toMatchObject({ code: 'ENOENT' });
    } else {
      expect(await fs.readFile(path.join(p, 'conflict'), 'utf8')).toBe(expected);
    }
  });

  it('conflictStyleMerge writes no common ancestor even if merge.conflictStyle is diff3', async () => {
    const { p, repo } = await setup();
    repo.config().setString('merge.conflictStyle', 'diff3');
    const base = await commitFiles(repo, { conflict: 'base\n' });
    const theirs = await commitFiles(repo, { conflict: 'theirs\n' }, 'theirs', { parents: [base] });
    await commitFiles(repo, { conflict: 'ours\n' }, 'ours');
    repo.merge([repo.getAnnotatedCommit(repo.getCommit(theirs))]);
    const read = () => fs.readFile(path.join(p, 'conflict'), 'utf8');
    expect(await read()).toContain('|||||||');
    repo.checkoutIndex(null, { force: true, conflictStyleMerge: true, ourLabel: 'O', theirLabel: 'T' });
    expect(await read()).toBe('<<<<<<< O\nours\n=======\ntheirs\n>>>>>>> T\n');
  });
});
