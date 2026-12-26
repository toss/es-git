import { execFile } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PROBE = path.join(__dirname, 'teardown-probe.cjs');

describe('teardown during a remote operation', () => {
  it.each([
    'exitWhileCredentialIsPending',
    'terminateWorkerWhileCredentialIsPending',
    'exitInsideProgressCallback',
    'terminateWorkerWhileProgressPromiseIsPending',
  ])('%s does not deadlock', async name => {
    const source = await useFixture('commits');
    const dest = await makeTmpDir('teardown');
    const probe = promisify(execFile)(process.execPath, [PROBE, name, source, dest], {
      timeout: 30_000,
      killSignal: 'SIGKILL',
    });
    await expect(probe).resolves.toEqual({ stdout: '', stderr: '' });
  });
});
