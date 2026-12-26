import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { hashFileOid, hashObjectOid, isValidOid, isZeroOid, zeroOid } from '../index';
import { makeTmpDir } from './tmp';

describe('oid', () => {
  it('check is valid oid', () => {
    expect(isValidOid('')).toBe(false);
    expect(isValidOid('가나다')).toBe(false);
    expect(isValidOid('123')).toBe(true);
    expect(isValidOid('abc')).toBe(true);
    expect(isValidOid('ABC')).toBe(true);
    expect(isValidOid('37124c3d9881d6eaa0d423729f634c51262d3da5')).toBe(true);
    expect(isValidOid('37124c3d9881d6eaa0d423729f634c51262d3da537124c3d9881d6eaa0d423729f634c51262d3da5')).toBe(false);
  });

  it('check is zero oid', () => {
    expect(isZeroOid('가나다')).toBe(false);
    expect(isZeroOid('37124c3')).toBe(false);
    expect(isZeroOid('0')).toBe(true);
    expect(isZeroOid('0000000')).toBe(true);
    expect(isZeroOid('0000000000000000000000000000000000000000')).toBe(true);
  });

  it('get zero oid', () => {
    expect(zeroOid()).toEqual('0000000000000000000000000000000000000000');
  });

  it('get hash object oid', () => {
    expect(hashObjectOid('Blob', Buffer.from('hello world'))).toEqual('95d09f2b10159347eece71399a7e2e907ea3df4f');
  });

  // From `git hash-object --literally -t <type> --stdin`.
  it.each([
    ['Commit', '8dabe13dbd732218b362574ea7c9598dd0825868'],
    ['Tree', '7770fb3a94fe18d965914fcb60fd92e68f77b65d'],
    ['Tag', '3e4c0ecfac310d455e2974eb236429ed3b57a45e'],
  ] as const)('hashes the type %s with the content', (type, oid) => {
    expect(hashObjectOid(type, Buffer.from('content'))).toBe(oid);
  });

  it('get hash file oid', async () => {
    const file = path.join(await makeTmpDir('oid'), 'file');
    await fs.writeFile(file, 'hello world');
    expect(hashFileOid('Blob', file)).toEqual('95d09f2b10159347eece71399a7e2e907ea3df4f');
  });
});
