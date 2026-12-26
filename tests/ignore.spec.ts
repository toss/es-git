import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { useFixture } from './fixtures';

describe('ignore', () => {
  it.each([
    {
      name: 'added rules',
      rules: '*.log\n!logs/important.log\n/build/\n# comment.txt\ntemp.txt',
      ignored: ['server.log', 'logs/error.log', 'build/output.js', 'temp.txt'],
      kept: ['logs/important.log', 'src/build/output.js', 'comment.txt'],
    },
    { name: 'a/**/c/*.txt', rules: 'a/**/c/*.txt', ignored: ['a/b/c/file.txt'], kept: ['a/b/file.txt'] },
    { name: 'test[[]*.js', rules: 'test[[]*.js', ignored: ['test[1].js'], kept: ['test1.js'] },
    { name: 'logs-*/', rules: 'logs-*/', ignored: ['logs-2025-04-23/app.log'], kept: ['logs/app.log'] },
    {
      name: '.gitignore',
      gitignore: 'dist/\n*.js\n!src/main.js',
      ignored: ['dist/bundle.js', 'src/other.js'],
      kept: ['src/main.js'],
    },
    {
      name: 'added rules and .gitignore',
      rules: 'logs/',
      gitignore: 'dist/',
      ignored: ['dist/bundle.js', 'logs/server.log'],
      kept: ['src/main.js'],
    },
    { name: 'an empty rule', rules: '', ignored: [], kept: ['test.js'] },
  ])('ignores paths that match $name', async ({ rules, gitignore, ignored, kept }) => {
    const p = await useFixture('empty');
    if (gitignore != null) {
      await fs.writeFile(path.join(p, '.gitignore'), gitignore);
    }
    const repo = await openRepository(p);
    if (rules != null) {
      repo.addIgnoreRule(rules);
    }

    expect([...ignored, ...kept].filter(x => repo.isPathIgnored(x))).toEqual(ignored);
  });

  it('clears added rules but not the internal ones', async () => {
    const repo = await openRepository(await useFixture('empty'));
    repo.addIgnoreRule('*.log');
    expect(repo.isPathIgnored('server.log')).toBe(true);

    repo.clearIgnoreRules();

    expect(repo.isPathIgnored('server.log')).toBe(false);
    expect(repo.isPathIgnored('.git/config')).toBe(true);
  });

  // libgit2 always ignores `.`, `..` and `.git`.
  it.each([
    ['', false],
    ['/absolute/path', false],
    ['../outside', true],
  ])('gives the path %j as ignored: %s', async (name, ignored) => {
    const repo = await openRepository(await useFixture('empty'));
    expect(repo.isPathIgnored(name)).toBe(ignored);
  });

  it.each([null, undefined])('rejects %s as a path', async name => {
    const repo = await openRepository(await useFixture('empty'));
    expect(() => repo.isPathIgnored(name as never)).toThrow(expect.objectContaining({ code: 'StringExpected' }));
  });
});
