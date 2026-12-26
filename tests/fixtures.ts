import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import glob from 'fast-glob';
import type { Repository } from '../index';
import { makeTmpDir } from './tmp';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

export async function useFixture(name: string) {
  const src = path.join(__dirname, 'fixtures', name);
  const dest = await makeTmpDir(name);
  await copy(src, dest);
  return dest;
}

export const signature = { name: 'Test User', email: 'test@example.com' };

/**
 * Writes `files` to the working directory, stages them and commits the index.
 *
 * Commits on top of HEAD unless `options` is given; without `updateRef` no reference points to the commit.
 */
export async function commitFiles(
  repo: Repository,
  files: Record<string, string>,
  message = 'commit',
  options: { updateRef?: string; parents: string[] } = { updateRef: 'HEAD', parents: [repo.head().target()!] }
) {
  const workdir = repo.workdir()!;
  const index = repo.index();
  for (const [name, content] of Object.entries(files)) {
    await fs.writeFile(path.join(workdir, name), content);
    index.addPath(name);
  }
  index.write();
  const tree = repo.getTree(index.writeTree());
  return repo.commit(tree, message, { ...options, author: signature, committer: signature });
}

/** Checks out `branch` after creating it on the commit `target`, if given. */
export function switchBranch(repo: Repository, branch: string, target?: string) {
  if (target != null) {
    repo.createBranch(branch, repo.getCommit(target));
  }
  repo.setHead(`refs/heads/${branch}`);
  repo.checkoutHead({ force: true });
}

async function copy(src: string, dest: string) {
  const files = await glob('**/*', {
    cwd: src,
    onlyFiles: true,
    dot: true,
  });
  await Promise.all(
    files.map(async filepath => {
      const source = path.join(src, filepath);
      const destination = path.join(dest, filepath.replace('_git', '.git'));
      await fs.mkdir(path.dirname(destination), { recursive: true });
      return fs.copyFile(source, destination);
    })
  );
}
