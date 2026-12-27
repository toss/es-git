import './no-git-config';

import { writeFileSync } from 'node:fs';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { describe, expect, it, onTestFinished, vi } from 'vitest';
import {
  cloneRepository,
  initRepository,
  openRepository,
  type Repository,
  type SubmoduleIgnore,
  SubmoduleStatus,
  submoduleStatusContains,
} from '../index';
import { commitFiles, useFixture } from './fixtures';
import { hasGit, serveGitRepositories } from './http-server';
import { makeTmpDir } from './tmp';

describe('submodule', () => {
  it('adds submodules and looks them up', async () => {
    const repo = await openRepository(await useFixture('empty'));
    repo.submodule('/path/to/nowhere', 'foo', true);
    repo.submodule('/path/to/nowhere', 'bar', true);

    expect(repo.submodules().map(x => x.name())).toEqual(['bar', 'foo']);
    const submodule = repo.getSubmodule('bar');
    expect(submodule.name()).toEqual('bar');
    expect(submodule.path()).toEqual('bar');
    expect(submodule.url()).toEqual('/path/to/nowhere');
    expect(submodule.branch()).toEqual(null);
    expect(submodule.headId()).toEqual(null);
    expect(submodule.indexId()).toEqual(null);
    expect(submodule.workdirId()).toEqual(null);
    expect(() => repo.getSubmodule('not_exists')).toThrowError(
      expect.objectContaining({ code: 'NotFound', errorClass: 'Submodule' })
    );
  });

  it.each([true, false])('puts the repository of a submodule in .git/modules with useGitlink %s', async useGitlink => {
    const parentPath = await useFixture('empty');
    const repo = await openRepository(parentPath);

    repo.submodule('https://example.com/child.git', 'child', useGitlink);

    const link = await fs.lstat(path.join(parentPath, 'child/.git'));
    expect(link.isFile()).toBe(useGitlink);
    const directory = path.join(parentPath, useGitlink ? '.git/modules/child' : 'child/.git');
    expect(await fs.readdir(directory)).toContain('HEAD');
  });

  it('finds a submodule by its path if it has another name', async () => {
    const parentPath = await useFixture('empty');
    await fs.writeFile(
      path.join(parentPath, '.gitmodules'),
      '[submodule "library"]\n\tpath = vendor/lib\n\turl = https://example.com/lib.git\n'
    );
    const repo = await openRepository(parentPath);

    expect(repo.getSubmodule('vendor/lib').name()).toBe('library');
    expect(repo.getSubmodule('library').path()).toBe('vendor/lib');
  });

  describe('with a section in .gitmodules that has no path', () => {
    const STRAY_SECTION = '[submodule "stray"]\n\tshallow = true\n';

    it('submodules() still lists one that only HEAD has', async () => {
      const parentPath = await useFixture('commits');
      const repo = await openRepository(parentPath);
      await fs.cp(await useFixture('commits'), path.join(parentPath, 'child'), { recursive: true });
      repo.index().addPath('child');
      await commitFiles(repo, {}, 'add submodule');
      repo.index().removePath('child');
      repo.index().write();
      await fs.writeFile(path.join(parentPath, '.gitmodules'), STRAY_SECTION);

      expect(repo.submodules().map(x => x.path())).toEqual(['child']);
    });

    it('submodules() names one whose name is not UTF-8 in its error', async () => {
      const parentPath = await useFixture('commits');
      const section = Buffer.from('[submodule "caf\xe9"]\n\tpath = cafe\n\turl = ./cafe\n', 'latin1');
      await fs.writeFile(path.join(parentPath, '.gitmodules'), Buffer.concat([section, Buffer.from(STRAY_SECTION)]));
      const repo = await openRepository(parentPath);

      expect(() => repo.submodules()).toThrow("submodule 'caf\ufffd' is not valid UTF-8");
    });
  });

  describe('settings in .gitmodules', () => {
    async function createParent() {
      const parentPath = await useFixture('empty');
      const repo = await openRepository(parentPath);
      repo.submodule('https://example.com/child.git', 'child', true);
      const readSettings = () => fs.readFile(path.join(parentPath, '.gitmodules'), 'utf8');
      return { repo, readSettings };
    }

    it('have defaults', async () => {
      const { repo } = await createParent();
      const submodule = repo.getSubmodule('child');
      expect([submodule.ignoreRule(), submodule.updateStrategy()]).toEqual(['None', 'Checkout']);
    });

    it.each([
      ['None', 'none'],
      ['Untracked', 'untracked'],
      ['Dirty', 'dirty'],
      ['All', 'all'],
    ] as const)('store and read back the ignore rule %s', async (rule, stored) => {
      const { repo, readSettings } = await createParent();
      repo.submoduleSetIgnore('child', rule);
      expect(await readSettings()).toContain(`\tignore = ${stored}\n`);
      expect(repo.getSubmodule('child').ignoreRule()).toBe(rule);
    });

    it.each([
      ['Rebase', 'rebase'],
      ['Merge', 'merge'],
      ['None', 'none'],
    ] as const)('store and read back the update strategy %s', async (strategy, stored) => {
      const { repo, readSettings } = await createParent();
      repo.submoduleSetUpdate('child', strategy);
      expect(await readSettings()).toContain(`\tupdate = ${stored}\n`);
      expect(repo.getSubmodule('child').updateStrategy()).toBe(strategy);
    });

    it('store and read back the branch', async () => {
      const { repo, readSettings } = await createParent();
      repo.submoduleSetBranch('child', 'stable');
      expect(await readSettings()).toContain('\tbranch = stable\n');
      expect(repo.getSubmodule('child').branch()).toBe('stable');
    });
  });

  describe('state', () => {
    const { InHead, InIndex, InConfig, InWD, IndexAdded, IndexModified, WDModified, WDWDModified, WDUntracked } =
      SubmoduleStatus;
    const everywhere = InHead | InIndex | InConfig | InWD;

    async function createParent() {
      const parentPath = await useFixture('commits');
      const parent = await openRepository(parentPath);
      const submodule = parent.submodule(pathToFileURL(await useFixture('commits')).toString(), 'child', true);
      const child = await submodule.clone();
      return { parentPath, parent, submodule, child, tip: child.head().target()! };
    }

    it('addFinalize stages the submodule and .gitmodules', async () => {
      const { parentPath, submodule, tip } = await createParent();

      submodule.addFinalize();

      const index = (await openRepository(parentPath)).index();
      expect(index.getByPath('child')).toMatchObject({ mode: 0o160000, id: tip });
      expect(index.getByPath('.gitmodules')).not.toBeNull();
    });

    it('follows a new commit of the submodule into the index and HEAD', async () => {
      const { parentPath, parent, submodule, child, tip } = await createParent();
      const read = async () => {
        await submodule.reload({ force: true });
        return {
          ids: [submodule.headId(), submodule.indexId(), submodule.workdirId()],
          status: parent.submoduleStatus('child', 'None'),
          written: (await openRepository(parentPath)).index().getByPath('child')?.id,
        };
      };
      submodule.addFinalize();
      const added = InIndex | InConfig | InWD | IndexAdded;
      expect(await read()).toEqual({ ids: [null, tip, tip], status: added, written: tip });
      await commitFiles(parent, {}, 'add submodule');
      expect(await read()).toEqual({ ids: [tip, tip, tip], status: everywhere, written: tip });

      const next = await commitFiles(child, { third: 'third' }, 'third');
      expect(await read()).toEqual({ ids: [tip, tip, next], status: everywhere | WDModified, written: tip });
      submodule.addToIndex(true);
      expect(await read()).toEqual({ ids: [tip, next, next], status: everywhere | IndexModified, written: next });
    });

    it.each([false, undefined])('addToIndex(%s) leaves writing the index to the caller', async writeIndex => {
      const { parentPath, parent, submodule, tip } = await createParent();
      const writtenId = async () => (await openRepository(parentPath)).index().getByPath('child')?.id;

      submodule.addToIndex(writeIndex);
      expect(await writtenId()).toBeUndefined();
      parent.index().write();
      expect(await writtenId()).toBe(tip);
    });

    it('leaves out of the status what the ignore rule covers', async () => {
      const { parent, submodule, child } = await createParent();
      submodule.addFinalize();
      await commitFiles(parent, {}, 'add submodule');
      await fs.writeFile(path.join(child.workdir()!, 'first'), 'edited');
      await fs.writeFile(path.join(child.workdir()!, 'untracked'), 'untracked');

      const status = (ignore: SubmoduleIgnore) => parent.submoduleStatus('child', ignore);
      expect(status('None')).toBe(everywhere | WDWDModified | WDUntracked);
      expect(status('Untracked')).toBe(everywhere | WDWDModified);
      expect(status('Dirty')).toBe(everywhere);

      await commitFiles(child, { third: 'third' }, 'third');
      expect(status('Dirty')).toBe(everywhere | WDModified);
      expect(status('All')).toBe(everywhere);
    });

    it('submoduleStatusContains needs every given flag', () => {
      expect(submoduleStatusContains(everywhere, InHead | InWD)).toBe(true);
      expect(submoduleStatusContains(everywhere, InHead | WDModified)).toBe(false);
    });
  });

  it('sync copies the URL in .gitmodules to the config and to the origin of the submodule', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const submodule = repo.submodule('https://example.com/previous.git', 'child', true);
    await submodule.init();
    repo.submoduleSetUrl('child', 'https://example.com/new.git');
    await submodule.reload({ force: true });
    expect(submodule.url()).toEqual('https://example.com/new.git');

    await submodule.sync();

    expect(repo.config().getString('submodule.child.url')).toEqual('https://example.com/new.git');
    expect((await submodule.open()).getRemote('origin').url()).toEqual('https://example.com/new.git');
  });

  it('keeps the working tree when a submodule is cloned again', async () => {
    const childPath = await useFixture('commits');
    const parentPath = await useFixture('commits');
    const parentRepo = await openRepository(parentPath);
    const submodule = parentRepo.submodule(pathToFileURL(childPath).toString(), 'child', true);
    await submodule.clone();
    await fs.writeFile(path.join(parentPath, 'child', 'unsaved'), 'unsaved');
    const files = await fs.readdir(path.join(parentPath, 'child'));

    await expect(submodule.clone()).rejects.toThrowError(/the repository is not empty/);
    expect(await fs.readdir(path.join(parentPath, 'child'))).toEqual(files);
  });

  it('clones a submodule from an empty repository', async () => {
    const childPath = await makeTmpDir('submodule-empty');
    await initRepository(childPath);
    const parentRepo = await openRepository(await useFixture('commits'));
    const submodule = parentRepo.submodule(pathToFileURL(childPath).toString(), 'child', true);

    const repo = await submodule.clone();

    expect(repo.isEmpty()).toBe(true);
  });

  describe('the first clone or update', () => {
    const author = { name: 'es-git', email: 'es-git@example.com' };

    async function createSource() {
      const childPath = await useFixture('commits');
      const child = await openRepository(childPath);
      const branch = child.head().shorthand();
      const tip = child.head().target()!;
      const tree = child.getCommit(tip).tree();
      const commitWithoutRef = (message: string) =>
        child.commit(tree, message, { author, committer: author, parents: [tip] });
      const tagged = commitWithoutRef('tagged');
      child.createLightweightTag('tag', child.getObject(tagged));
      return { child, childPath, branch, tip, tagged, commitWithoutRef };
    }

    async function createParent(childUrl: string, recorded: string) {
      const sourcePath = await useFixture('commits');
      const source = await openRepository(sourcePath);
      const added = source.submodule(childUrl, 'child', true);
      const checkout = await added.clone();
      checkout.setHeadDetached(checkout.getCommit(recorded));
      added.addToIndex(true);
      added.addFinalize();
      const tree = source.getTree(source.index().writeTree());
      const parents = [source.head().target()!];
      source.commit(tree, 'add submodule', { updateRef: 'HEAD', author, committer: author, parents });
      return cloneRepository(pathToFileURL(sourcePath).toString(), await makeTmpDir('submodule-update'));
    }

    function describeRepository(repo: Repository, branch: string) {
      return {
        head: repo.head().target(),
        branch: repo.getReference(`refs/heads/${branch}`).target(),
        upstream: repo.getBranch(branch, 'Local').getUpstream().name(),
        remoteHead: repo.getReference('refs/remotes/origin/HEAD').symbolicTarget(),
        tag: repo.getReference('refs/tags/tag').target(),
        status: [...repo.statuses().iter()].map(x => x.path()),
      };
    }

    const updateTips = (callback: (refname: string) => void) => ({ fetch: { callbacks: { updateTips: callback } } });

    it.each([
      'no failure',
      'an unreachable remote',
      'an empty URL',
      'a callback that throws',
      'a locked index',
      'a locked HEAD',
      'a locked config',
    ])('completes after %s', async failure => {
      const { childPath, branch, tip, tagged } = await createSource();
      const childUrl = pathToFileURL(childPath).toString();
      const parent = await createParent(childUrl, tagged);
      const other = await openRepository(await useFixture('commits'));
      const added = other.submodule(childUrl, 'child', true);
      const submodule = parent.getSubmodule('child');
      if (failure === 'an unreachable remote' || failure === 'an empty URL') {
        const missing = pathToFileURL(path.join(childPath, 'missing')).toString();
        parent.config().setString('submodule.child.url', failure === 'an empty URL' ? '' : missing);
        await expect(submodule.update({ init: true })).rejects.toThrowError();
        parent.config().setString('submodule.child.url', childUrl);
      }
      if (failure === 'a callback that throws') {
        const options = updateTips(() => {
          throw new Error('stop');
        });
        await expect(submodule.update({ ...options, init: true })).rejects.toThrowError('stop');
        await expect(added.clone(options)).rejects.toThrowError('stop');
      }
      if (failure === 'a locked index' || failure === 'a locked HEAD') {
        const file = failure === 'a locked index' ? 'index.lock' : 'HEAD.lock';
        const lockOf = (repo: Repository) => path.join(repo.path(), 'modules', 'child', file);
        const lock = (repo: Repository) => updateTips(() => writeFileSync(lockOf(repo), ''));
        await expect(submodule.update({ ...lock(parent), init: true })).rejects.toThrowError(/lock/);
        await expect(added.clone(lock(other))).rejects.toThrowError(/lock/);
        await Promise.all([parent, other].map(repo => fs.rm(lockOf(repo))));
      }
      if (failure === 'a locked config') {
        const directory = path.join(parent.path(), 'modules', 'child');
        await fs.mkdir(directory, { recursive: true });
        await fs.writeFile(path.join(directory, 'config.lock'), '');
        await expect(submodule.update({ init: true })).rejects.toThrowError(/lock/);
        await fs.rm(path.join(directory, 'config.lock'));
      }

      await submodule.update({ init: true });
      const cloned = await added.clone();

      const expected = {
        branch: tip,
        upstream: `origin/${branch}`,
        remoteHead: `refs/remotes/origin/${branch}`,
        tag: tagged,
        status: [],
      };
      const updated = await submodule.open();
      expect(updated.isHeadDetached()).toBe(true);
      expect(submodule.workdirId()).toBe(tagged);
      expect(describeRepository(updated, branch)).toEqual({ ...expected, head: tagged });
      expect(cloned.isHeadDetached()).toBe(false);
      expect(describeRepository(cloned, branch)).toEqual({ ...expected, head: tip });
    });

    it.each(['update', 'clone'] as const)('%s keeps an ignored file that appears during the fetch', async operation => {
      const { childPath, tip } = await createSource();
      const childUrl = pathToFileURL(childPath).toString();
      const parent =
        operation === 'update' ? await createParent(childUrl, tip) : await openRepository(await useFixture('commits'));
      const submodule =
        operation === 'update' ? parent.getSubmodule('child') : parent.submodule(childUrl, 'child', true);
      const directory = path.join(parent.workdir()!, 'child');
      const options = updateTips(() => {
        writeFileSync(path.join(directory, '.gitignore'), 'first\n');
        writeFileSync(path.join(directory, 'first'), 'mine');
      });

      const result = operation === 'update' ? submodule.update({ ...options, init: true }) : submodule.clone(options);

      await expect(result).rejects.toThrowError(/'first' already exists and differs/);
      expect(await fs.readFile(path.join(directory, 'first'), 'utf8')).toBe('mine');
      expect(await fs.readdir(directory)).not.toContain('second');
    });

    it.each(['update', 'clone'] as const)('%s overwrites a differing file with force', async operation => {
      const { childPath, tip } = await createSource();
      const childUrl = pathToFileURL(childPath).toString();
      const parent =
        operation === 'update' ? await createParent(childUrl, tip) : await openRepository(await useFixture('commits'));
      const submodule =
        operation === 'update' ? parent.getSubmodule('child') : parent.submodule(childUrl, 'child', true);
      const file = path.join(parent.workdir()!, 'child', 'first');
      await fs.writeFile(file, 'mine');

      const options = { checkout: { force: true } };
      await (operation === 'update' ? submodule.update({ ...options, init: true }) : submodule.clone(options));

      expect((await fs.readFile(file, 'utf8')).trimEnd()).toBe('first');
    });

    it('leaves out tags of other commits with a depth', { skip: !hasGit }, async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(`${await serveGitRepositories(childPath)}/.git`, tip);
      const submodule = parent.getSubmodule('child');

      await submodule.update({ init: true, fetch: { depth: 1 } });

      const repo = await submodule.open();
      expect(repo.isShallow()).toBe(true);
      expect(repo.tagNames()).toEqual([]);
    });

    it('needs init before update, or the init option', async () => {
      const { childPath, tip } = await createSource();
      const submodule = (await createParent(pathToFileURL(childPath).toString(), tip)).getSubmodule('child');

      await expect(submodule.update()).rejects.toThrowError('submodule is not initialized');
      expect(submodule.workdirId()).toBeNull();

      await submodule.init();
      await submodule.update();
      expect(submodule.workdirId()).toBe(tip);
    });

    it('reads the config that the environment names if the parent was opened with fromEnv', async () => {
      const { childPath, tip } = await createSource();
      const childUrl = pathToFileURL(childPath).toString();
      const parent = await createParent(childUrl, tip);
      const config = path.join(await makeTmpDir('submodule-env'), 'gitconfig');
      await fs.writeFile(config, `[submodule "child"]\n\turl = ${childUrl}\n`);
      onTestFinished(() => void vi.unstubAllEnvs());
      vi.stubEnv('GIT_CONFIG_GLOBAL', config);
      // Set if the tests run in a git hook.
      vi.stubEnv('GIT_INDEX_FILE', undefined);
      const submodule = (await openRepository(parent.path(), { fromEnv: true })).getSubmodule('child');

      await submodule.update();

      expect(submodule.workdirId()).toBe(tip);
    });

    it('keeps a link to a repository that it cannot open', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      const link = path.join(parent.workdir()!, 'child/.git');
      await fs.mkdir(path.dirname(link), { recursive: true });
      await fs.writeFile(link, 'gitdir: ../elsewhere\n');

      await expect(parent.getSubmodule('child').update({ init: true })).rejects.toThrowError();

      expect(await fs.readFile(link, 'utf8')).toBe('gitdir: ../elsewhere\n');
    });

    it('keeps an ignored file with force if overwriteIgnored is false', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      const directory = path.join(parent.workdir()!, 'child');
      await fs.writeFile(path.join(directory, '.gitignore'), 'first\n');
      await fs.writeFile(path.join(directory, 'first'), 'mine');

      const result = parent
        .getSubmodule('child')
        .update({ init: true, checkout: { force: true, overwriteIgnored: false } });

      await expect(result).rejects.toThrowError(/conflict/);
      expect(await fs.readFile(path.join(directory, 'first'), 'utf8')).toBe('mine');
    });

    it('keeps a file whose name differs only in the case of a letter outside ASCII', async context => {
      const { child, childPath, tip } = await createSource();
      const directory = await makeTmpDir('submodule-case');
      await fs.writeFile(path.join(directory, 'Ä.txt'), 'mine');
      const isCaseInsensitive = await fs.access(path.join(directory, 'ä.txt')).then(
        () => true,
        () => false
      );
      if (!isCaseInsensitive) {
        context.skip();
      }
      await fs.writeFile(path.join(childPath, 'ä.txt'), 'theirs');
      child.index().addPath('ä.txt');
      const tree = child.getTree(child.index().writeTree());
      child.commit(tree, 'add ä.txt', { updateRef: 'HEAD', author, committer: author, parents: [tip] });
      const parent = await openRepository(await useFixture('commits'));
      const submodule = parent.submodule(pathToFileURL(childPath).toString(), 'child', true);
      const checkoutPath = path.join(parent.workdir()!, 'child');
      await fs.writeFile(path.join(checkoutPath, 'Ä.txt'), 'mine');

      await expect(submodule.clone()).rejects.toThrowError(/'ä.txt' already exists and differs/);

      expect(await fs.readFile(path.join(checkoutPath, 'Ä.txt'), 'utf8')).toBe('mine');
      expect((await fs.readdir(checkoutPath)).sort()).toEqual(['.git', 'Ä.txt']);
    });

    describe('after an attempt that left references', () => {
      async function createUnfinished(childPath: string) {
        const parent = await openRepository(await useFixture('commits'));
        const submodule = parent.submodule(pathToFileURL(childPath).toString(), 'child', true);
        const options = updateTips(refname => {
          if (refname.startsWith('refs/remotes/')) {
            throw new Error('stop');
          }
        });
        await expect(submodule.clone(options)).rejects.toThrowError('stop');
        return { submodule, config: (await submodule.open()).config() };
      }

      it('clones an empty remote', async () => {
        const { childPath, branch, tip, tagged } = await createSource();
        const { submodule, config } = await createUnfinished(childPath);
        const unfinished = await submodule.open();
        expect(unfinished.getReference(`refs/remotes/origin/${branch}`).target()).toBe(tip);
        expect(unfinished.getReference('refs/tags/tag').target()).toBe(tagged);
        const emptyPath = await makeTmpDir('submodule-empty');
        await initRepository(emptyPath);
        config.setString('remote.origin.url', pathToFileURL(emptyPath).toString());
        config.setString('remote.origin.fetch', '+refs/heads/other:refs/remotes/origin/other');

        const repo = await submodule.clone();

        expect(() => repo.head()).toThrowError(expect.objectContaining({ code: 'UnbornBranch' }));
      });

      it('clones a remote that has a detached HEAD and no branch', async () => {
        const { child, childPath, branch, tagged } = await createSource();
        const { submodule } = await createUnfinished(childPath);
        child.setHeadDetached(child.getCommit(tagged));
        child.getBranch(branch, 'Local').delete();

        const repo = await submodule.clone();

        expect(repo.isHeadDetached()).toBe(true);
        expect(repo.head().target()).toBe(tagged);
        expect(await fs.readdir(repo.path())).not.toContain('FETCH_HEAD');
      });
    });

    it('stores the absolute path of a relative URL', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      parent.config().setString('submodule.child.url', path.relative(process.cwd(), childPath));

      await parent.getSubmodule('child').update({ init: true });

      const url = (await parent.getSubmodule('child').open()).getRemote('origin').url();
      expect(path.isAbsolute(url)).toBe(true);
      expect(await fs.realpath(url)).toBe(await fs.realpath(childPath));
    });

    describe('in a repository that the caller created', () => {
      const missingUrl = pathToFileURL(path.join(os.tmpdir(), 'es-git-missing')).toString();

      async function createCallerRepository(originUrl: string) {
        const { childPath, tip } = await createSource();
        const childUrl = pathToFileURL(childPath).toString();
        const parent = await createParent(childUrl, tip);
        const submodule = parent.getSubmodule('child');
        await submodule.init();
        const repo = await submodule.repoInit({ useGitlink: true });
        repo.config().setString('remote.origin.url', originUrl || childUrl);
        return { childUrl, parent, submodule, repo, tip };
      }

      it('keeps a staged change of a file that equals the one to check out', async () => {
        const { submodule, repo } = await createCallerRepository('');
        const file = path.join(repo.workdir()!, 'first');
        await fs.writeFile(file, 'staged\n');
        const index = repo.index();
        index.addPath('first');
        index.write();
        const stagedId = index.getByPath('first')!.id;
        await fs.writeFile(file, 'first\n');

        await expect(submodule.update()).rejects.toThrowError(/already exists and differs/);

        index.read(true);
        expect(index.getByPath('first')!.id).toBe(stagedId);
      });

      it('does not fetch a missing commit if allowFetch is false', async () => {
        const { submodule } = await createCallerRepository('');

        await expect(submodule.update({ allowFetch: false })).rejects.toThrowError(/object not found/);
      });

      it.each([undefined, false])('does not fetch if the commit is there, with allowFetch %s', async allowFetch => {
        const { childUrl, parent, submodule, repo, tip } = await createCallerRepository(missingUrl);
        parent.config().setString('submodule.child.url', missingUrl);
        const remote = await repo.createRemote('other', childUrl);
        await remote.fetch([]);

        await submodule.update({ allowFetch });

        expect(submodule.workdirId()).toBe(tip);
        expect(repo.statuses().isEmpty()).toBe(true);
      });

      describe('clone with an existing branch of the name that the remote has as its default', () => {
        async function createWithBranch(pickTarget: (repo: Repository, tip: string) => string) {
          const { childPath, branch, tip } = await createSource();
          const parent = await openRepository(await useFixture('commits'));
          const submodule = parent.submodule(pathToFileURL(childPath).toString(), 'child', true);
          const repo = await submodule.open();
          await repo.createRemote('other', childPath).fetch([]);
          repo.setHead('refs/heads/unborn');
          const target = pickTarget(repo, tip);
          repo.createBranch(branch, repo.getCommit(target));
          return { submodule, repo, name: `refs/heads/${branch}`, target, tip };
        }

        it('keeps the commits that only the branch has', async () => {
          const { submodule, repo, name, target } = await createWithBranch((x, tip) =>
            x.commit(x.getCommit(tip).tree(), 'local', { author, committer: author, parents: [tip] })
          );

          await expect(submodule.clone()).rejects.toThrowError(/already exists and has commits/);

          expect(repo.getReference(name).target()).toBe(target);
        });

        it.each([
          ['is the same', (_: Repository, tip: string) => tip],
          ['is behind', (repo: Repository, tip: string) => repo.revparseSingle(`${tip}~1`)],
        ])('uses a branch that %s', async (_, pickTarget) => {
          const { submodule, name, tip } = await createWithBranch(pickTarget);

          const cloned = await submodule.clone();

          expect(cloned.head().name()).toBe(name);
          expect(cloned.head().target()).toBe(tip);
        });
      });

      it('fetches a missing commit from the URL of its own origin', async () => {
        const { parent, submodule, tip } = await createCallerRepository('');
        parent.config().setString('submodule.child.url', missingUrl);

        await submodule.update();

        expect(submodule.workdirId()).toBe(tip);
      });
    });

    it('writes no origin/HEAD if a custom refspec maps the default branch to another name', async () => {
      const { childPath, branch, tip } = await createSource();
      const parent = await openRepository(await useFixture('commits'));
      const submodule = parent.submodule(pathToFileURL(childPath).toString(), 'child', true);
      const config = (await submodule.open()).config();
      config.setString('remote.origin.fetch', `+refs/heads/${branch}:refs/remotes/renamed/${branch}`);

      const repo = await submodule.clone();

      expect(repo.head().target()).toBe(tip);
      expect(repo.findReference('refs/remotes/origin/HEAD')).toBeNull();
    });

    it('completes a later update after a locked HEAD', async () => {
      const { child, childPath, tip } = await createSource();
      await fs.writeFile(path.join(childPath, 'third'), 'third');
      child.index().addPath('third');
      const tree = child.getTree(child.index().writeTree());
      const next = child.commit(tree, 'third', { updateRef: 'HEAD', author, committer: author, parents: [tip] });
      const parent = await createParent(pathToFileURL(childPath).toString(), next);
      const submodule = parent.getSubmodule('child');
      await submodule.update({ init: true });
      const repo = await submodule.open();
      repo.setHeadDetached(repo.getCommit(tip));
      repo.checkoutHead({ force: true, removeUntracked: true });
      const lock = path.join(repo.path(), 'HEAD.lock');
      await fs.writeFile(lock, '');
      await expect(submodule.update()).rejects.toThrowError(/lock/);
      await fs.rm(lock);

      await submodule.update();

      expect(submodule.workdirId()).toBe(next);
      expect([...(await submodule.open()).statuses().iter()]).toEqual([]);
    });

    describe('a later update', () => {
      /** A submodule checked out at `tip`, whose parent records the commit `next` that changes the file `first`. */
      async function createOutdated() {
        const { child, childPath, tip } = await createSource();
        const next = await commitFiles(child, { first: 'next' }, 'next');
        const parent = await createParent(pathToFileURL(childPath).toString(), next);
        const submodule = parent.getSubmodule('child');
        await submodule.update({ init: true });
        const repo = await submodule.open();
        repo.setHeadDetached(repo.getCommit(tip));
        repo.checkoutHead({ force: true });
        await submodule.reload({ force: true });
        const read = (name: string) => fs.readFile(path.join(repo.workdir()!, name), 'utf8');
        const write = (name: string) => fs.writeFile(path.join(repo.workdir()!, name), 'mine');
        return { parent, submodule, repo, tip, next, read, write };
      }

      it('keeps edited files that it does not change', async () => {
        const { submodule, next, read, write } = await createOutdated();
        await write('second');

        await submodule.update();

        expect(submodule.workdirId()).toBe(next);
        expect([await read('first'), await read('second')]).toEqual(['next', 'mine']);
      });

      it('overwrites an edited file only with force', async () => {
        const { submodule, tip, next, read, write } = await createOutdated();
        await write('first');

        await expect(submodule.update()).rejects.toThrowError(expect.objectContaining({ code: 'Conflict' }));
        expect(submodule.workdirId()).toBe(tip);
        expect(await read('first')).toBe('mine');

        await submodule.update({ checkout: { force: true } });
        expect(submodule.workdirId()).toBe(next);
        expect(await read('first')).toBe('next');
      });

      it('fetches from the remote that the checked out branch tracks', async () => {
        const { childPath, branch } = await createSource();
        const forkPath = await useFixture('commits');
        const forkUrl = pathToFileURL(forkPath).toString();
        const onlyInFork = await commitFiles(await openRepository(forkPath), { forked: 'forked' }, 'forked');
        const parent = await createParent(forkUrl, onlyInFork);
        const repo = await cloneRepository(childPath, path.join(parent.workdir()!, 'child'));
        repo.createRemote('fork', forkUrl);
        repo.config().setString(`branch.${branch}.remote`, 'fork');
        const submodule = parent.getSubmodule('child');

        await submodule.update();

        expect(submodule.workdirId()).toBe(onlyInFork);
      });
    });

    it('checks out a commit that no reference of a local repository reaches', async () => {
      const { child, childPath, commitWithoutRef } = await createSource();
      const unreachable = commitWithoutRef('unreachable');
      child.createBranch('temporary', child.getCommit(unreachable));
      const parent = await createParent(childPath, unreachable);
      child.getBranch('temporary', 'Local').delete();

      await parent.getSubmodule('child').update({ init: true });

      expect((await parent.getSubmodule('child').open()).head().target()).toBe(unreachable);
    });

    it('rejects an update after the submodule was removed from an index that is not written yet', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      const submodule = parent.getSubmodule('child');
      parent.index().removePath('child');

      await expect(submodule.update({ init: true })).rejects.toThrow();
      expect(submodule.workdirId()).toBeNull();
    });

    it('shows the state of the working directory after a rejected call', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      const submodule = parent.getSubmodule('child');
      await submodule.update({ init: true });
      expect(submodule.workdirId()).toBe(tip);
      await fs.rm(path.join(parent.workdir()!, 'child'), { recursive: true });

      await expect(submodule.open()).rejects.toThrow();
      expect(submodule.workdirId()).toBeNull();
    });

    it('creates the directory of a submodule if it is missing', async () => {
      const { childPath, tip } = await createSource();
      const parent = await createParent(pathToFileURL(childPath).toString(), tip);
      await fs.rmdir(path.join(parent.workdir()!, 'child'));

      await parent.getSubmodule('child').update({ init: true });

      expect((await parent.getSubmodule('child').open()).head().target()).toBe(tip);
    });

    it('clones a remote whose HEAD points to a branch that does not exist', async () => {
      const { childPath, branch, tip } = await createSource();
      await fs.writeFile(path.join(childPath, '.git', 'HEAD'), 'ref: refs/heads/missing\n');
      const parent = await openRepository(await useFixture('commits'));

      const repo = await parent.submodule(pathToFileURL(childPath).toString(), 'child', true).clone();

      expect(repo.findReference('HEAD')).toBeTruthy();
      expect(repo.getReference(`refs/remotes/origin/${branch}`).target()).toBe(tip);
    });
  });

  it.each(['update', 'clone'] as const)('rejects a missing password before submodule %s', async operation => {
    const childPath = await useFixture('commits');
    const parentPath = await useFixture('commits');
    const parentRepo = await openRepository(parentPath);
    const submodule = parentRepo.submodule(pathToFileURL(childPath).toString(), 'child', true);
    const options = { fetch: { credential: { type: 'Plain' } as any } };
    const result = operation === 'update' ? submodule.update({ ...options, init: true }) : submodule.clone(options);
    await expect(result).rejects.toMatchObject({
      code: 'InvalidArg',
      message: 'credential.password is required for Plain credentials',
    });
  });

  it('works on a submodule whose path starts with a dot', async () => {
    const parent = await initRepository(await makeTmpDir('submodule-dot'));
    await fs.writeFile(
      path.join(parent.workdir()!, '.gitmodules'),
      '[submodule "name"]\n\tpath = ./child\n\turl = ./lib\n'
    );

    await parent.getSubmodule('name').init();

    expect(parent.config().getString('submodule.name.url')).toMatch(/lib$/);
  });

  it('init replaces an existing entry only with the overwrite option', async () => {
    const repo = await openRepository(await useFixture('empty'));
    const submodule = repo.submodule('https://example.com/new.git', 'child', true);
    // libgit2 rereads a config file only if its size or time changes, so the two URLs differ in length.
    repo.config().setString('submodule.child.url', 'https://example.com/previous.git');

    await submodule.init();
    expect(repo.config().getString('submodule.child.url')).toBe('https://example.com/previous.git');
    await submodule.init({ overwrite: true });
    expect(repo.config().getString('submodule.child.url')).toBe('https://example.com/new.git');
  });

  it('repo init submodule', async () => {
    const childUrl = pathToFileURL(await useFixture('commits')).toString();
    const parentPath = await useFixture('commits');
    const parent = await openRepository(parentPath);
    const added = parent.submodule(childUrl, 'child', true);
    await added.clone();
    added.addToIndex(false);
    added.addFinalize();
    await commitFiles(parent, {}, 'add submodule');
    const cloned = await cloneRepository(pathToFileURL(parentPath).toString(), await makeTmpDir('submodule'));
    expect(cloned.submodules()).toHaveLength(1);
    const submodule = cloned.getSubmodule('child');
    await submodule.init();
    expect(submodule.url()).toEqual(childUrl);
    await expect(submodule.open()).rejects.toThrowError(expect.objectContaining({ code: 'NotFound' }));

    await submodule.repoInit({ useGitlink: true });

    const repo = await submodule.open();
    expect(repo.isEmpty()).toBe(true);
    expect(repo.getRemote('origin').url()).toEqual(childUrl);
  });
});
