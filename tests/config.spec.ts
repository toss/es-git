import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openRepository, parseConfigBool, parseConfigI32, parseConfigI64 } from '../index';
import { useFixture } from './fixtures';
import { makeTmpDir } from './tmp';

describe('config', () => {
  it('opens the global config of the user', async () => {
    const home = await makeTmpDir('config-home');
    await fs.writeFile(path.join(home, '.gitconfig'), '[user]\n\tname = Global User\n');
    // libgit2 looks up the home directory once per process.
    const name = execFileSync(
      process.execPath,
      ['-e', "process.stdout.write(require('./index').openDefaultConfig().getString('user.name'))"],
      { cwd: path.join(__dirname, '..'), env: { ...process.env, HOME: home, USERPROFILE: home }, encoding: 'utf8' }
    );
    expect(name).toBe('Global User');
  });

  it('set config boolean value', async () => {
    const p = await useFixture('empty');
    const repo = await openRepository(p);
    const config = repo.config();
    config.setBool('core.autocrlf', true);
    expect(config.getBool('core.autocrlf')).toBe(true);
  });

  it('throws error if config entry is not exists', async () => {
    const p = await useFixture('commits');
    const repo = await openRepository(p);
    const config = repo.config();
    const error = expect.objectContaining({ code: 'InvalidSpec', errorClass: 'Config' });
    expect(() => config.remove('unknown_config_variable')).toThrowError(error);
    expect(() => config.getString('unknown_config_variable')).toThrowError(error);
  });

  it('parse boolean config value', () => {
    expect(parseConfigBool('true')).toBe(true);
    expect(parseConfigBool('yes')).toBe(true);
    expect(parseConfigBool('on')).toBe(true);
    expect(parseConfigBool('1')).toBe(true);
    expect(parseConfigBool('false')).toBe(false);
    expect(parseConfigBool('no')).toBe(false);
    expect(parseConfigBool('off')).toBe(false);
    expect(parseConfigBool('0')).toBe(false);
    expect(() => parseConfigBool('not_a_bool')).toThrowError("failed to parse 'not_a_bool' as a boolean value");
  });

  it('parse i32 config value', () => {
    expect(parseConfigI32('1')).toBe(1);
    expect(parseConfigI32('0')).toBe(0);
    expect(parseConfigI32('1024M')).toBe(1073741824);
    expect(() => parseConfigI32('not_a_i32')).toThrowError("failed to parse 'not_a_i32' as a 32-bit integer");
  });

  it('parse i64 config value', () => {
    expect(parseConfigI64('1')).toBe(1);
    expect(parseConfigI64('0')).toBe(0);
    expect(parseConfigI64('1024M')).toBe(1073741824);
    expect(() => parseConfigI64('not_a_i64')).toThrowError("failed to parse 'not_a_i64' as an integer");
  });
});
