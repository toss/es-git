// Fails unless the built binding uses Schannel for HTTPS. Usage: node schannel-verify.mjs <target triple>
import { execFileSync } from 'node:child_process';
import { globSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// Error messages that only `streams/schannel.c` and `transports/winhttp.c` contain.
const SCHANNEL_MARKER = 'could not decrypt tls message';
const WINHTTP_MARKER = 'failed to parse supported auth schemes';

function check(condition, message) {
  if (!condition) {
    throw new Error(`Check failed: ${message}`);
  }
  console.log(`ok: ${message}`);
}

function only(files, what) {
  if (files.length !== 1) {
    throw new Error(`Expected one ${what}, found ${files.length}: ${files.join(', ')}`);
  }
  return files[0];
}

const target = process.argv[2];
if (!target) {
  throw new Error('Pass the target triple');
}

const features = readFileSync(
  only(globSync(`target/${target}/release/build/libgit2-sys-*/out/include/git2_features.h`), 'git2_features.h'),
  'utf8'
);
check(features.includes('#define GIT_SCHANNEL 1'), 'libgit2 was compiled with GIT_SCHANNEL');
check(!features.includes('GIT_WINHTTP'), 'libgit2 was compiled without GIT_WINHTTP');

const binding = only(globSync('es-git.*.node'), 'es-git.*.node');
const bytes = readFileSync(binding);
check(bytes.includes(SCHANNEL_MARKER), `${binding} contains the Schannel stream`);
check(!bytes.includes(WINHTTP_MARKER), `${binding} does not contain the WinHTTP transport`);

const vswhere = join(process.env['ProgramFiles(x86)'], 'Microsoft Visual Studio', 'Installer', 'vswhere.exe');
const dumpbin = execFileSync(
  vswhere,
  ['-latest', '-products', '*', '-find', 'VC\\Tools\\MSVC\\**\\bin\\Hostx64\\x64\\dumpbin.exe'],
  { encoding: 'utf8' }
)
  .split(/\r?\n/)
  .filter(Boolean)
  .at(-1);
if (!dumpbin) {
  throw new Error('vswhere found no dumpbin.exe');
}
const dependents = execFileSync(dumpbin, ['/nologo', '/dependents', binding], { encoding: 'utf8' });
console.log(dependents);
check(/\bKERNEL32\.dll\b/i.test(dependents), 'dumpbin listed the imported DLLs');
check(!/\bWINHTTP\.dll\b/i.test(dependents), `${binding} does not import WINHTTP.dll`);
