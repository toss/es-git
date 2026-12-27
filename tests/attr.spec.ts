import './no-git-config';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { type AttrOptions, openRepository } from '../index';
import { useFixture } from './fixtures';

describe('attr', () => {
  it('get attribute value', async () => {
    const p = await useFixture('attr');
    const repo = await openRepository(p);
    expect(repo.getAttr('a.txt', 'text')).toEqual('auto');
    expect(repo.getAttr('a.txt', 'eol')).toEqual('lf');
    expect(repo.getAttr('b', 'binary')).toEqual(true);
    expect(repo.getAttr('c', 'linguist-generated')).toEqual('true');
    expect(repo.getAttr('c', 'not_exists')).toEqual(null);
    expect(repo.getAttr('not_exists', 'text')).toEqual(null);
  });

  it('tells an attribute that is off or not valid utf8 from one that is not there', async () => {
    const p = await useFixture('attr');
    await fs.writeFile(path.join(p, '.gitattributes'), Buffer.from('* off -set !unset bytes=\xff\n* -off\n', 'latin1'));
    const repo = await openRepository(p);
    expect(repo.getAttr('file', 'off')).toBe(false);
    expect(repo.getAttr('file', 'set')).toBe(false);
    expect(repo.getAttr('file', 'unset')).toBeNull();
    expect(repo.getAttr('file', 'bytes')).toEqual(Buffer.from([0xff]));
  });

  it.each<[AttrOptions, string, boolean | null]>([
    [{ checkIndexThenFile: true }, 'index', true],
    [{ checkIndexOnly: true }, 'index', null],
    [{ checkIndexThenFile: true, checkIndexOnly: false }, 'index', true],
  ])('reads the attributes from the place that %j gives', async (options, source, onlyInFile) => {
    const p = await useFixture('attr');
    const repo = await openRepository(p);
    const write = (content: string) => fs.writeFile(path.join(p, '.gitattributes'), content);
    await write('* source=index\n');
    const index = repo.index();
    index.addPath('.gitattributes');
    index.write();
    await write('* source=file\nother.txt only-in-file\n');
    expect(repo.getAttr('other.txt', 'source', options)).toBe(source);
    expect(repo.getAttr('other.txt', 'only-in-file', options)).toBe(onlyInFile);
  });
});
