import { describe, expect, it } from 'vitest';
import { runProbe } from './probe';
import { makeTmpDir } from './tmp';

interface ProbeResult {
  total: number;
  mismatches: Array<{ expected: string; actual: unknown }>;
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
    const args = [name, await makeTmpDir('lifetime')];
    const result: ProbeResult = await runProbe('lifetime-probe.cjs', args, { execArgv: ['--expose-gc'] });
    expect(result.total).toBeGreaterThan(0);
    expect(result.mismatches).toEqual([]);
  });
});
