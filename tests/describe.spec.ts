import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository } from '../index';
import { isTarget } from './env';
import { useFixture } from './fixtures';

describe('describe', () => {
  it('get describe from "HEAD"', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const describe = repo.describe({ describeAll: true });
    expect(describe.format()).toEqual('heads/main');
  });

  it('get describe from commit', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const obj = repo.getCommit('a01e9888e46729ef4aa68953ba19b02a7a64eb82').asObject();
    const describe = obj.describe({ describeAll: true });
    expect(describe.format()).toEqual('heads/main');
  });

  // On Windows, libgit2 fails to look up a reference with such a name.
  it('throws when the described name is not valid utf8', { skip: isTarget('win32') }, async () => {
    const p = await useFixture('commits');
    const oid = 'a01e9888e46729ef4aa68953ba19b02a7a64eb82';
    await fs.appendFile(path.join(p, '.git', 'packed-refs'), Buffer.from(`${oid} refs/tags/v\xff\n`, 'latin1'));
    const describe = (await openRepository(p)).describe({ describeTags: true });
    expect(() => describe.format()).toThrowError('the described name is not valid utf8');
  });
});
