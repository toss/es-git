import { execFile } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';
import { makeTmpDir } from './tmp';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PROBE = path.join(__dirname, 'lifetime-probe.cjs');

interface ProbeResult {
  total: number;
  bad: number;
  mismatches: Array<{ expected: string; actual: unknown }>;
}

async function runProbe(name: string) {
  const dir = await makeTmpDir('lifetime');
  try {
    const { stdout } = await promisify(execFile)(process.execPath, ['--expose-gc', PROBE, name, dir]);
    return JSON.parse(stdout) as ProbeResult;
  } catch (e: any) {
    throw new Error(`probe "${name}" exited with code ${e.code}, signal ${e.signal}\n${e.stderr}`);
  }
}

describe('lifetime', () => {
  it.each([
    'diffDeltas',
    'statusEntries',
    'statusEntryDeltas',
    'treeEntries',
    'reflogEntries',
    'reflogEntriesAfterRemove',
    'diffDeltasAfterMerge',
    'diffDeltasAfterFindSimilar',
    'objectPeel',
    'objectPeelToCommit',
    'objectAsCommit',
    'commitAsObject',
    'tagTarget',
    'tagPeel',
    'branchRename',
    'branchUpstream',
    'repositoryIndex',
    'repositoryConfig',
    'reflogWrite',
    'submoduleOverlap',
  ])('values from %s stay valid after their native owner is freed or changed', async name => {
    const result = await runProbe(name);
    expect(result.total).toBeGreaterThan(0);
    expect(result.mismatches).toEqual([]);
  });
});
