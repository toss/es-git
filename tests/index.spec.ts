import './no-git-config';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { type Index, type IndexEntry, type IndexOnMatchCallbackArgs, openRepository, type Repository } from '../index';
import { isTarget } from './env';
import { commitFiles, switchBranch, useFixture } from './fixtures';
import { cleanGitEnv, hasGit } from './http-server';

function entryPath(entry: IndexEntry): string {
  return entry.path;
}

describe('index', () => {
  it('can get index of repository', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const index = repo.index();
    expect(index.count()).toBe(2);
    expect(index.isEmpty()).toBe(false);
    // Regardless of the current platform, the directory separator is an ASCII forward slash(`/`),
    // so we have to match ends of index path.
    expect(index.path()).toMatch('.git/index');
  });

  it('get entries of index', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const index = repo.index();
    expect([...index.entries()].map(entryPath)).toEqual(['first', 'second']);
  });

  it('exposes the path of an entry as text and as the stored bytes', { skip: !hasGit }, async () => {
    const p = await useFixture('empty');
    const blob = '9c59e24b8393179a5d712de4f990178df5734d99';
    const paths = [Buffer.from('dir/\uD55C\uAE00'), Buffer.from('x\xfe', 'latin1'), Buffer.from('x\xff', 'latin1')];
    execFileSync('git', ['update-index', '-z', '--index-info'], {
      cwd: p,
      env: cleanGitEnv(p),
      input: Buffer.concat(paths.flatMap(name => [Buffer.from(`100644 ${blob}\t`), name, Buffer.from([0])])),
    });
    const entries = [...(await openRepository(p)).index().entries()];
    expect(entries.map(entry => entry.path)).toEqual(['dir/\uD55C\uAE00', 'x\uFFFD', 'x\uFFFD']);
    expect(entries.map(entry => entry.pathBytes)).toEqual(paths);
  });

  it('add with path', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), 'A');
    index.addPath('A');
    expect([...index.entries()].map(entryPath)).toEqual(['A']);
  });

  it('add all with pathspecs', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), 'A');
    await fs.writeFile(path.join(p, 'B'), 'B');
    const onMatch = vi.fn().mockReturnValue(0);
    index.addAll(['*'], { onMatch });
    expect([...index.entries()].map(entryPath)).toEqual(['A', 'B']);
    expect(onMatch).toHaveBeenCalledTimes(2);
    const calls = onMatch.mock.calls;
    expect(calls).toEqual(expect.arrayContaining([[{ path: 'A', pathspec: '*' }], [{ path: 'B', pathspec: '*' }]]));
  });

  // The expected paths are those that `git --literal-pathspecs add` stages.
  describe('add all with options', () => {
    async function useFiles() {
      const p = await useFixture('empty');
      await fs.mkdir(path.join(p, 'd'));
      await fs.mkdir(path.join(p, '[d]'));
      for (const file of ['a', 'b', '[ab]', '!a', '#a', 'd/f', 'd/x.log', '[d]/f', 'x.log', '[x].log']) {
        await fs.writeFile(path.join(p, file), file);
      }
      await fs.writeFile(path.join(p, '.gitignore'), '*.log\n');
      return (await openRepository(p)).index();
    }

    it.each([
      { pathspecs: ['[ab]'], expected: ['[ab]'] },
      { pathspecs: ['*'], expected: [] },
      { pathspecs: ['!a'], expected: ['!a'] },
      { pathspecs: ['#a'], expected: ['#a'] },
      { pathspecs: ['A'], expected: [] },
      { pathspecs: ['./a', 'd'], expected: ['a', 'd/f'] },
      { pathspecs: ['[d]'], expected: ['[d]/f'] },
      { pathspecs: ['[d]/', 'x.log'], expected: ['[d]/f'] },
      { pathspecs: ['a/', 'b/.', 'd/./f'], expected: ['d/f'] },
      { pathspecs: ['d/../a', '../b', 'd/../../b'], expected: ['a'] },
      { pathspecs: ['/', '..'], expected: [] },
      { pathspecs: ['.'], expected: ['!a', '#a', '.gitignore', '[ab]', '[d]/f', 'a', 'b', 'd/f'] },
    ])('takes $pathspecs literally with disablePathspecMatch', async ({ pathspecs, expected }) => {
      const index = await useFiles();
      index.addAll(pathspecs, { disablePathspecMatch: true });
      expect([...index.entries()].map(entryPath)).toEqual(expected);
    });

    it('passes the literal pathspec that matched to onMatch', async () => {
      const index = await useFiles();
      const onMatch = vi.fn();
      index.addAll(['b', '[d]'], { disablePathspecMatch: true, onMatch });
      expect(onMatch.mock.calls).toEqual([[{ path: '[d]/f', pathspec: '[d]' }], [{ path: 'b', pathspec: 'b' }]]);
    });

    it('takes a literal name with a trailing slash for a submodule', async () => {
      const p = await useFixture('empty');
      await fs.cp(await useFixture('commits'), path.join(p, 'child'), { recursive: true });
      const index = (await openRepository(p)).index();
      index.addPath('child');
      const id = await commitFiles(await openRepository(path.join(p, 'child')), { third: 'third' });

      index.addAll(['child/'], { disablePathspecMatch: true });

      expect(index.getByPath('child')?.id).toBe(id);
    });

    it('checks literal pathspecs for ignored files', async () => {
      const index = await useFiles();
      const options = { disablePathspecMatch: true, checkPathspec: true };
      expect(() => index.addAll(['a', '[x].log'], options)).toThrow(
        expect.objectContaining({ code: 'InvalidSpec', message: "pathspec contains ignored file '[x].log'" })
      );
      expect(index.count()).toBe(0);

      index.addPath('[x].log');
      index.addPath('d/x.log');
      index.addAll(['[x].log', 'd/./x.log', '!x.log', 'a'], options);
      expect([...index.entries()].map(entryPath)).toEqual(['[x].log', 'a', 'd/x.log']);
    });

    it('keeps a literal path that has the skip-worktree bit', { skip: !hasGit }, async () => {
      const p = await useFixture('commits');
      execFileSync('git', ['update-index', '--skip-worktree', 'first'], { cwd: p });
      await fs.rm(path.join(p, 'first'));
      await fs.rm(path.join(p, 'second'));
      const index = (await openRepository(p)).index();
      index.addAll(['first', 'second'], { disablePathspecMatch: true });
      expect([...index.entries()].map(entryPath)).toEqual(['first']);
    });

    it('skips an ignored file without force', async () => {
      const index = await useFiles();
      index.addAll(['x.log'], {});
      expect(index.count()).toBe(0);
    });

    it.each([
      {},
      { checkPathspec: true },
      { disablePathspecMatch: true },
    ])('adds ignored files with force and %o', async options => {
      const index = await useFiles();
      index.addAll(['x.log'], { ...options, force: true });
      expect([...index.entries()].map(entryPath)).toEqual(['x.log']);
    });
  });

  it('add all with checkPathspec throws for the exact path of an ignored file, and adds nothing', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    repo.addIgnoreRule('*.log');
    await fs.writeFile(path.join(p, 'kept'), 'kept');
    await fs.writeFile(path.join(p, 'ignored.log'), 'ignored');
    const index = repo.index();

    expect(() => index.addAll(['kept', 'ignored.log'], { checkPathspec: true })).toThrow(
      expect.objectContaining({ code: 'InvalidSpec' })
    );
    expect(index.isEmpty()).toBe(true);

    index.addAll(['*'], { checkPathspec: true });
    expect([...index.entries()].map(entryPath)).toEqual(['kept']);
  });

  it('records the stat data of the staged file', { skip: isTarget('win32') }, async () => {
    const p = await useFixture('empty');
    const file = path.join(p, 'script');
    await fs.writeFile(file, 'content');
    await fs.chmod(file, 0o755);
    await fs.utimes(file, new Date('2020-01-01T00:00:00Z'), new Date('2021-02-03T04:05:06Z'));
    const index = (await openRepository(p)).index();

    index.addPath('script');

    const { ctimeNs, ino, uid, gid } = await fs.stat(file, { bigint: true });
    const entry = index.getByPath('script')!;
    expect(entry).toMatchObject({
      mtime: new Date('2021-02-03T04:05:06Z'),
      ino: Number(ino & 0xffffffffn),
      uid: Number(uid),
      gid: Number(gid),
      mode: 0o100755,
      fileSize: 'content'.length,
      id: '6b584e8ece562ebffc15d38808cd6b98fc3d97ea',
    });
    expect(entry.ctime.getTime()).toBe(Number(ctimeNs / 1_000_000n));
  });

  it('marks an entry of `git add --intent-to-add`', { skip: !hasGit }, async () => {
    const p = await useFixture('empty');
    await fs.writeFile(path.join(p, 'new'), 'new');
    execFileSync('git', ['add', '--intent-to-add', 'new'], { cwd: p, env: cleanGitEnv(p) });
    expect((await openRepository(p)).index().getByPath('new')!.flagsExtended).toBe(0x2000);
  });

  it('read keeps unsaved changes if the file on disk did not change, unless forced', async () => {
    const p = await useFixture('commits');
    const index = (await openRepository(p)).index();
    index.removePath('first');

    index.read();
    expect([...index.entries()].map(entryPath)).toEqual(['second']);
    index.read(true);
    expect([...index.entries()].map(entryPath)).toEqual(['first', 'second']);
  });

  it('read discards unsaved changes if another handle changed the file on disk', async () => {
    const p = await useFixture('commits');
    const index = (await openRepository(p)).index();
    index.removePath('first');
    const other = (await openRepository(p)).index();
    other.removePath('second');
    other.write();

    index.read();

    expect([...index.entries()].map(entryPath)).toEqual(['first']);
  });

  it('a forced read empties the index if there is no file on disk', async () => {
    const p = await useFixture('commits');
    const index = (await openRepository(p)).index();
    expect(index.isEmpty()).toBe(false);
    await fs.rm(path.join(p, '.git', 'index'));
    index.read(true);
    expect(index.isEmpty()).toBe(true);
  });

  it('writes the index in the version that was set', async () => {
    const p = await useFixture('commits');
    const index = (await openRepository(p)).index();
    expect(index.version()).toBe(2);
    expect(() => index.setVersion(5)).toThrow(expect.objectContaining({ errorClass: 'Index' }));

    index.setVersion(4);
    index.write();

    const VERSION_OFFSET = 4;
    const written = await fs.readFile(path.join(p, '.git', 'index'));
    expect(written.readUInt32BE(VERSION_OFFSET)).toBe(4);
    const reopened = (await openRepository(p)).index();
    expect(reopened.version()).toBe(4);
    expect([...reopened.entries()].map(entryPath)).toEqual(['first', 'second']);
  });

  describe('with a conflict', () => {
    async function createConflict() {
      const p = await useFixture('empty');
      const repo = await openRepository(p);
      const base = await commitFiles(repo, { file: 'base' });
      const ours = await commitFiles(repo, { file: 'ours' });
      switchBranch(repo, 'other', base);
      const theirs = await commitFiles(repo, { file: 'theirs' });
      return { repo, index: repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs)) };
    }

    const contentOf = (repo: Repository, entry: IndexEntry | null) =>
      entry && Buffer.from(repo.getObject(entry.id).peelToBlob().content()).toString();
    const stageOf = (entry: IndexEntry) => (entry.flags & 0x3000) >> 12;

    it('gets the sides of the conflict by their stage', async () => {
      const { repo, index } = await createConflict();
      expect(index.path()).toBeNull();
      expect([...index.entries()].map(entry => [stageOf(entry), contentOf(repo, entry)])).toEqual([
        [1, 'base'],
        [2, 'ours'],
        [3, 'theirs'],
      ]);
      expect(contentOf(repo, index.getByPath('file', 'Ancestor'))).toBe('base');
      expect(contentOf(repo, index.getByPath('file', 'Ours'))).toBe('ours');
      expect(contentOf(repo, index.getByPath('file', 'Theirs'))).toBe('theirs');
      expect(index.getByPath('file', 'Normal')).toBeNull();
      expect(index.getByPath('file')).toBeNull();
    });

    it.each([
      { options: { stage: 'Ours' }, left: [1, 3] },
      { options: { stage: 'Theirs' }, left: [1, 2] },
      { options: { stage: 'Ancestor' }, left: [2, 3] },
      { options: undefined, left: [] },
    ] as const)('removePath with $options leaves the stages $left', async ({ options, left }) => {
      const { index } = await createConflict();
      index.removePath('file', options);
      expect([...index.entries()].map(stageOf)).toEqual(left);
      expect(index.hasConflicts()).toBe(left.length > 0);
    });
  });

  it('rethrows an error thrown from onMatch', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), 'A');
    const onMatch = () => {
      throw new Error('onMatch failed');
    };
    expect(() => index.addAll(['*'], { onMatch })).toThrow('onMatch failed');
    expect(index.count()).toBe(0);
  });

  it('remove all with pathspecs', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), 'A');
    index.addAll(['*']);
    expect(index.count()).toBe(1);
    index.removeAll(['A']);
    expect(index.count()).toBe(0);
  });

  it('remove all asks for an entry that its callback replaced with another capitalization, but not for one it removed', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    repo.config().setBool('core.ignorecase', true);
    const index = repo.index();
    for (const name of ['a.txt', 'b.txt', 'c.txt']) {
      await fs.writeFile(path.join(p, name), name);
      index.addPath(name);
    }
    await fs.rename(path.join(p, 'b.txt'), path.join(p, 'B.txt'));

    const asked: string[] = [];
    const onMatch = (args: IndexOnMatchCallbackArgs) => {
      asked.push(args.path);
      index.removePath('b.txt');
      index.addPath('B.txt');
      index.removePath('c.txt');
    };
    index.removeAll(['*'], { onMatch });

    expect(asked).toEqual(['a.txt', 'b.txt']);
  });

  it('update all with pathspecs', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const index = repo.index();
    await fs.writeFile(path.join(p, 'A'), 'A');
    index.addAll(['*']);
    expect(index.getByPath('A')?.fileSize).toBe(1);
    await fs.writeFile(path.join(p, 'A'), 'AA');
    index.updateAll(['*']);
    expect(index.getByPath('A')?.fileSize).toBe(2);
  });

  it.each<{ source: string; merge: (repo: Repository, base: string, ours: string, theirs: string) => Index }>([
    {
      source: 'mergeCommits()',
      merge: (repo, _, ours, theirs) => repo.mergeCommits(repo.getCommit(ours), repo.getCommit(theirs)),
    },
    {
      source: 'mergeTrees()',
      merge: (repo, base, ours, theirs) =>
        repo.mergeTrees(repo.getCommit(base).tree(), repo.getCommit(ours).tree(), repo.getCommit(theirs).tree()),
    },
  ])('write the in-memory index of $source to a repository', async ({ merge }) => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const signature = { name: 'Test User', email: 'test@example.com' };
    const base = repo.head().target()!;
    const commitOnBase = async (files: Record<string, string>) => {
      const index = repo.index();
      index.removeAll(['*']);
      for (const [name, content] of Object.entries(files)) {
        await fs.writeFile(path.join(p, name), content);
        index.addPath(name);
      }
      return repo.commit(repo.getTree(index.writeTree()), 'commit', {
        author: signature,
        committer: signature,
        parents: [base],
      });
    };
    const ours = await commitOnBase({ A: 'a' });
    const theirs = await commitOnBase({ B: 'b' });
    const conflicting = await commitOnBase({ A: 'other' });

    const merged = merge(repo, base, ours, theirs);
    expect(() => merged.writeTree()).toThrow();
    const tree = repo.getTree(merged.writeTreeTo(repo));
    expect([...tree.iter()].map(entry => entry.name())).toEqual(['A', 'B']);

    const conflicted = merge(repo, base, ours, conflicting);
    expect(conflicted.hasConflicts()).toBe(true);
    expect(() => conflicted.writeTreeTo(repo)).toThrow(/not fully merged/);
  });

  it('writes the tree to a second repository after the first', async () => {
    const openWithBlobs = async () => {
      const dir = await useFixture('empty');
      const index = (await openRepository(dir)).index();
      for (const name of ['A', 'B']) {
        await fs.writeFile(path.join(dir, name), name);
        index.addPath(name);
      }
      return { repo: await openRepository(dir), index };
    };
    const { repo, index } = await openWithBlobs();
    const treeWithout = (name: string) => {
      index.removePath(name);
      const tree = repo.getTree(index.writeTree());
      index.addPath(name);
      return tree;
    };
    const merged = repo.mergeTrees(repo.head().peelToTree(), treeWithout('B'), treeWithout('A'));

    for (const target of [repo, (await openWithBlobs()).repo]) {
      const tree = target.getTree(merged.writeTreeTo(target));
      expect([...tree.iter()].map(entry => entry.name())).toEqual(['A', 'B']);
    }
  });

  describe('with the stage `Any`', () => {
    async function createIndex() {
      const p = await useFixture('empty');
      const repo = await openRepository(p);
      const treeOf = async (content: string) =>
        repo.getCommit(await commitFiles(repo, { conflict: content, ordinary: 'same' })).tree();
      const [base, ours, theirs] = [await treeOf('base'), await treeOf('ours'), await treeOf('theirs')];
      return repo.mergeTrees(base, ours, theirs);
    }

    const list = (index: Index) => [...index.entries()].map(entry => `${entry.path} ${(entry.flags & 0x3000) >> 12}`);

    it('getByPath returns the first entry of the path', async () => {
      const index = await createIndex();
      const stageOf = (name: string) => {
        const entry = index.getByPath(name, 'Any');
        return entry && (entry.flags & 0x3000) >> 12;
      };
      expect(list(index)).toEqual(['conflict 1', 'conflict 2', 'conflict 3', 'ordinary 0']);
      expect(stageOf('ordinary')).toBe(0);
      expect(stageOf('missing')).toBeNull();
      expect(stageOf('conflict')).toBe(1);
      index.removePath('conflict', { stage: 'Ancestor' });
      expect(stageOf('conflict')).toBe(2);
      index.removePath('conflict', { stage: 'Ours' });
      expect(stageOf('conflict')).toBe(3);
    });

    it.each([
      { name: 'conflict', left: ['ordinary 0'] },
      { name: 'missing', left: ['conflict 1', 'conflict 2', 'conflict 3', 'ordinary 0'] },
    ])('removePath of $name leaves $left', async ({ name, left }) => {
      const index = await createIndex();
      index.removePath(name, { stage: 'Any' });
      expect(list(index)).toEqual(left);
    });
  });

  describe('while a method runs its callback', () => {
    const uses: Record<string, (repo: Repository, index: Index) => unknown> = {
      'a read': (_, index) => [...index].length + index.count() + (index.getByPath('first')?.fileSize ?? 0),
      'a change': (_, index) => index.removePath('second'),
      'a change through another object': repo => repo.index().removePath('second'),
      'a forced read from disk': (_, index) => index.read(true),
      'the same method': (_, index) => index.addAll(['*']),
      'the status': repo => repo.statuses().len(),
      'a checkout': repo => repo.checkoutIndex(null, { updateOnly: true }),
      close: repo => repo.close(),
    };
    const methods = ['addAll', 'updateAll', 'removeAll'] as const;

    it.each(
      methods.flatMap(method => Object.keys(uses).map(use => [method, use] as const))
    )('`%s()` allows %s', async (method, use) => {
      const dir = await useFixture('commits');
      const repo = await openRepository(dir);
      const index = repo.index();
      const paths = [...index].map(entry => entry.path);
      for (const file of paths) {
        await fs.writeFile(path.join(dir, file), 'changed');
      }
      const seen: string[] = [];

      index[method](['*'], {
        onMatch: match => {
          if (seen.push(match.path) === 1) {
            uses[use]!(repo, index);
          }
        },
      });

      expect(paths.length).toBeGreaterThan(1);
      expect(seen[0]).toBe(paths[0]);
      if (use === 'close') {
        expect(seen).toEqual(paths);
        expect(() => index.count()).toThrow('the repository is closed');
        return;
      }
      const changedBlob = createHash('sha1').update('blob 7\0changed').digest('hex');
      expect(index.getByPath('first')?.id).toBe(method === 'removeAll' ? undefined : changedBlob);
    });

    it('allows the status of a file during `addAll()`', async () => {
      const dir = await useFixture('commits');
      const repo = await openRepository(dir);
      await fs.writeFile(path.join(dir, 'new'), 'new');
      const onMatch = vi.fn(({ path }) => (repo.getStatusFile(path).wtNew ? 0 : 1));

      repo.index().addAll(['*'], { onMatch });

      expect(onMatch).toHaveReturnedWith(0);
      expect(repo.index().getByPath('new')).not.toBeNull();
    });
  });
});
