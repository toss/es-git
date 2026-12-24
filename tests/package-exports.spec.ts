import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { beforeAll, describe, expect, it } from 'vitest';
import { makeTmpDir } from './tmp';

const execFileAsync = promisify(execFile);
const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

describe('package exports', () => {
  let consumerDir: string;

  beforeAll(async () => {
    consumerDir = await makeTmpDir('package-exports');
    await fs.mkdir(path.join(consumerDir, 'node_modules'));
    // A junction does not need extra privileges on Windows; other platforms ignore the type.
    await fs.symlink(rootDir, path.join(consumerDir, 'node_modules', 'es-git'), 'junction');
  });

  it.each([
    {
      name: 'require() from CommonJS',
      filename: 'require.cjs',
      source: "const { openRepository } = require('es-git');\nconsole.log(typeof openRepository);",
      expected: 'function',
    },
    {
      name: 'named import from ESM',
      filename: 'import.mjs',
      source: "import { openRepository } from 'es-git';\nconsole.log(typeof openRepository);",
      expected: 'function',
    },
    {
      name: 'package.json subpath',
      filename: 'package-json.cjs',
      source: "console.log(require('es-git/package.json').name);",
      expected: 'es-git',
    },
    {
      name: 'index.js subpath',
      filename: 'index-js.cjs',
      source: "console.log(require('es-git/index.js') === require('es-git'));",
      expected: 'true',
    },
    {
      name: 'deep import of a path that is not exported',
      filename: 'deep-import.cjs',
      source: "try {\n  require('es-git/index');\n  console.log('resolved');\n} catch (e) {\n  console.log(e.code);\n}",
      expected: 'ERR_PACKAGE_PATH_NOT_EXPORTED',
    },
  ])('$name', async ({ filename, source, expected }) => {
    await fs.writeFile(path.join(consumerDir, filename), source, 'utf8');
    const { stdout } = await execFileAsync(process.execPath, [filename], { cwd: consumerDir });
    expect(stdout.trim()).toBe(expected);
  });
});
