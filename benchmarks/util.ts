import { exec as execChildProcess } from 'node:child_process';
import { promisify } from 'node:util';
import { Repository as SimpleGitRepository } from '@napi-rs/simple-git';
import { Repository as NodeGitRepository } from 'nodegit';
import { bench } from 'vitest';
import { openRepository } from '../index';

export async function exec(command: string, cwd: string): Promise<string> {
  const { stdout } = await promisify(execChildProcess)(command, { cwd });
  return stdout;
}

/** Benchmarks operations on a repository that is opened before the measurement. */
function benchWithRepository<T>(open: () => T | Promise<T>) {
  return (name: string, operation: (repo: T) => unknown) => {
    let repo: T;
    bench(
      name,
      async () => {
        await operation(repo);
      },
      {
        setup: async () => {
          repo = await open();
        },
      }
    );
  };
}

export function createBenchmark(gitDir: string) {
  return {
    esGit: benchWithRepository(() => openRepository(gitDir)),
    nodegit: benchWithRepository(() => NodeGitRepository.open(gitDir)),
    simpleGit: benchWithRepository(() => new SimpleGitRepository(gitDir)),
    childProcess: (name: string, operation: () => Promise<unknown>) => {
      bench(name, async () => {
        await operation();
      });
    },
  };
}
