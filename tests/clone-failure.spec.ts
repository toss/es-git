import fs from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import { runProbe } from './probe';
import { makeTmpDir } from './tmp';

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

    const result = await runProbe('clone-failure-probe.cjs', [name, root], { cwd: root });

    expect(result.error).toMatchObject({ message: expect.stringContaining('404'), errorClass: 'Http' });
    expect(result.files).toContain('precious');
    expect(result.retried).toEqual(retried);
  });
});
