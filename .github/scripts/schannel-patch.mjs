// Makes libgit2-sys build libgit2 with Schannel instead of WinHTTP on Windows, by editing its unpacked `build.rs`.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const WINHTTP = '#define GIT_WINHTTP 1';
const SCHANNEL = '#define GIT_SCHANNEL 1';

// `cargo metadata` downloads and unpacks every locked package, so the sources exist before the build.
const metadata = JSON.parse(
  execFileSync('cargo', ['metadata', '--locked', '--format-version', '1'], {
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'inherit'],
  })
);
const packages = metadata.packages.filter(({ name }) => name === 'libgit2-sys');
if (packages.length !== 1) {
  throw new Error(`Expected one libgit2-sys package, found ${packages.length}`);
}

const buildScript = join(dirname(packages[0].manifest_path), 'build.rs');
const parts = readFileSync(buildScript, 'utf8').split(WINHTTP);
if (parts.length !== 2) {
  throw new Error(`Expected "${WINHTTP}" once in ${buildScript}, found ${parts.length - 1}`);
}
writeFileSync(buildScript, parts.join(SCHANNEL));
console.log(`libgit2-sys ${packages[0].version}: "${WINHTTP}" is now "${SCHANNEL}" in ${buildScript}`);
