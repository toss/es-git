import { type ExecFileOptions, execFile } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/**
 * Runs `tests/<file>` with `args` and gives the JSON that it prints.
 *
 * It is a process of its own, so that a crash or a flag such as `--expose-gc` does not reach the test runner.
 */
export async function runProbe(
  file: string,
  args: string[],
  { execArgv = [], ...options }: ExecFileOptions & { execArgv?: string[] } = {}
) {
  try {
    const command = [...execArgv, path.join(__dirname, file), ...args];
    const { stdout } = await promisify(execFile)(process.execPath, command, { ...options, encoding: 'utf8' });
    return JSON.parse(stdout);
  } catch (e: any) {
    throw new Error(`${file} ${args[0]} exited with code ${e.code}, signal ${e.signal}\n${e.stderr ?? e.stack}`);
  }
}
