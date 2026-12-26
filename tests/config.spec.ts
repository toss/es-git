import './no-git-config';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { openConfig, openRepository, parseConfigBool, parseConfigI32, parseConfigI64 } from '../index';
import { useFixture } from './fixtures';
import { cleanGitEnv, hasGit } from './http-server';
import { makeTmpDir } from './tmp';

/** The environment with every variable that libgit2 looks up the home and XDG directories with. */
function homeEnv(home: string): NodeJS.ProcessEnv {
  return {
    ...process.env,
    HOME: home,
    USERPROFILE: home,
    HOMEDRIVE: home.slice(0, 2),
    HOMEPATH: home.slice(2),
    XDG_CONFIG_HOME: path.join(home, 'xdg'),
    APPDATA: path.join(home, 'xdg'),
    LOCALAPPDATA: path.join(home, 'xdg'),
  };
}

describe('config', () => {
  it('opens the global config of the user', async () => {
    const home = await makeTmpDir('config-home');
    await fs.writeFile(path.join(home, '.gitconfig'), '[user]\n\tname = Global User\n');
    // libgit2 looks up the home directory once per process.
    const name = execFileSync(
      process.execPath,
      ['-e', "process.stdout.write(require('./index').openDefaultConfig().getString('user.name'))"],
      { cwd: path.join(__dirname, '..'), env: homeEnv(home), encoding: 'utf8' }
    );
    expect(name).toBe('Global User');
  });

  it('finds the config files of the user', async () => {
    const home = await makeTmpDir('config-home');
    const run = () =>
      JSON.parse(
        execFileSync(
          process.execPath,
          [
            '-e',
            `const git = require('./index');
            const paths = [git.findGlobalConfigPath(), git.findXdgConfigPath()];
            const levels = [...git.openDefaultConfig()]
              .filter(x => x.name === 'user.name' && ['Global', 'XDG'].includes(x.level))
              .map(x => [x.level, x.value]);
            process.stdout.write(JSON.stringify({ paths, levels }));`,
          ],
          {
            cwd: path.join(__dirname, '..'),
            env: homeEnv(home),
            encoding: 'utf8',
          }
        )
      );
    expect(run()).toEqual({ paths: [null, null], levels: [] });

    const files = [path.join(home, '.gitconfig'), path.join(home, 'xdg', 'git', 'config')];
    await fs.mkdir(path.dirname(files[1]!), { recursive: true });
    await fs.writeFile(files[0]!, '[user]\n\tname = Global User\n');
    await fs.writeFile(files[1]!, '[user]\n\tname = XDG User\n');

    const { paths, levels } = run();
    expect(paths.map((x: string) => path.normalize(x))).toEqual(files);
    expect(levels.sort()).toEqual([
      ['Global', 'Global User'],
      ['XDG', 'XDG User'],
    ]);
  });

  async function openConfigFile(content: string) {
    const file = path.join(await makeTmpDir('config'), 'config');
    await fs.writeFile(file, content);
    return { file, config: openConfig(file) };
  }

  it('writes values that git and other handles read', { skip: !hasGit }, async () => {
    const { file, config } = await openConfigFile('[a]\n\told = 1\n');

    config.setString('a.text', 'x "y" #z');
    config.setI32('a.small', -5);
    config.setI64('a.big', 2 ** 40);
    config.setBool('a.flag', false);
    config.remove('a.old');

    const listed = execFileSync('git', ['config', '--file', file, '--null', '--list'], {
      env: cleanGitEnv(path.dirname(file)),
      encoding: 'utf8',
    });
    expect(listed.split('\0').filter(Boolean).sort()).toEqual([
      'a.big\n1099511627776',
      'a.flag\nfalse',
      'a.small\n-5',
      'a.text\nx "y" #z',
    ]);
    const other = openConfig(file);
    expect(other.getString('a.text')).toBe('x "y" #z');
    expect(other.getI32('a.small')).toBe(-5);
    expect(other.getI64('a.big')).toBe(2 ** 40);
    expect(other.getBool('a.flag')).toBe(false);
  });

  it('reads and changes the values of a multivar that match a pattern', async () => {
    const { file, config } = await openConfigFile('[a]\n\tkey = 1\n\tkey = 2\n\tkey = 13\n');
    const values = (pattern?: string) => [...config.multivar('a.key', pattern)].map(entry => entry.value);
    expect(values()).toEqual(['1', '2', '13']);
    expect(values('^1')).toEqual(['1', '13']);

    config.setMultivar('a.key', '^1$', 'one');
    config.setMultivar('a.key', '^nothing$', 'added');
    expect(values()).toEqual(['one', '2', '13', 'added']);

    config.removeMultivar('a.key', '^(one|2)$');
    expect(values()).toEqual(['13', 'added']);
    expect([...openConfig(file).multivar('a.key')].map(entry => entry.value)).toEqual(['13', 'added']);
  });

  it('describes an entry, also one without a value and one of an included file', async () => {
    const { file, config } = await openConfigFile('[a]\n\tflag\n\tempty =\n[include]\n\tpath = included\n');
    await fs.writeFile(path.join(path.dirname(file), 'included'), '[b]\n\tkey = value\n');
    const reopened = openConfig(file);

    const flag = config.getEntry('a.flag');
    expect(flag).toMatchObject({ name: 'a.flag', level: 'Local', includeDepth: 0 });
    expect(flag.value ?? null).toBeNull();
    expect(config.getBool('a.flag')).toBe(true);
    expect(config.getEntry('a.empty')).toEqual({ name: 'a.empty', value: '', level: 'Local', includeDepth: 0 });
    expect(reopened.getEntry('b.key')).toEqual({ name: 'b.key', value: 'value', level: 'Local', includeDepth: 1 });
    expect([...reopened.entries('^a\\.')].map(entry => entry.name)).toEqual(['a.flag', 'a.empty']);
  });

  it('expands the home directory in a path', async () => {
    const home = await makeTmpDir('config-home');
    const { file } = await openConfigFile('[a]\n\tpath = ~/some/file\n');
    const expanded = execFileSync(
      process.execPath,
      ['-e', "process.stdout.write(require('./index').openConfig(process.argv[1]).getPath('a.path'))", file],
      { cwd: path.join(__dirname, '..'), env: homeEnv(home), encoding: 'utf8' }
    );
    expect(path.normalize(expanded)).toBe(path.join(home, 'some', 'file'));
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
