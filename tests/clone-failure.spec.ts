import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';
import { makeTmpDir } from './tmp';

const PROBE = path.join(path.dirname(fileURLToPath(import.meta.url)), 'clone-failure-probe.cjs');

describe('a clone that fails', () => {
  it.each([
    { name: 'update from another directory' },
    { name: 'update with files in the submodule directory', retried: ['.git', 'file', 'precious'] },
    { name: 'recursive clone from another directory' },
    { name: 'recursive clone with a nested submodule' },
    { name: 'relative clone while the working directory changes' },
    { name: 'submodule clone with files in the submodule directory', retried: ['.git', 'file', 'precious'] },
  ])('deletes no other files and can be retried: $name', async ({ name, retried = ['.git', 'file'] }) => {
    const root = await fs.realpath(await makeTmpDir('clone-failure'));

    const { stdout } = await promisify(execFile)(process.execPath, [PROBE, name, root], { cwd: root });

    const result = JSON.parse(stdout);
    expect(result.error).toMatchObject({ message: expect.stringContaining('404'), errorClass: 'Http' });
    expect(result.files).toContain('precious');
    expect(result.retried).toEqual(retried);
  });
});
