import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { useFixture } from './fixtures';

describe('apply', () => {
  it.each([
    { options: undefined, content: 'A modified' },
    { options: { check: true }, content: 'A\n' },
  ])('apply with $options gives the expected content in the working directory', async ({ options, content }) => {
    const p = await useFixture('diff');
    const repo = await openRepository(p);
    const headTree = repo.head().peelToTree();
    await fs.writeFile(path.join(p, 'A'), 'A modified');
    const index = repo.index();
    index.addPath('A');
    index.write();
    const diff = repo.diffTreeToTree(headTree, repo.getTree(index.writeTree()));
    repo.checkoutHead({ force: true });

    repo.apply(diff, 'WorkDir', options);

    expect(await fs.readFile(path.join(p, 'A'), 'utf8')).toEqual(content);
  });
});
