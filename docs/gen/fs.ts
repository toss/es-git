import fs from 'node:fs/promises';
import path from 'node:path';

let rootDir: string | null = null;

export async function findRootDir(): Promise<string> {
  if (rootDir != null) {
    return rootDir;
  }
  let current = process.cwd();
  while (true) {
    const files = await fs.readdir(current);
    if (files.includes('yarn.lock')) {
      break;
    }
    const parent = path.dirname(current);
    if (parent === current) {
      throw new Error('Cannot find root directory.');
    }
    current = parent;
  }
  rootDir = current;
  return rootDir;
}

export async function readFileOrEmpty(filepath: string): Promise<string> {
  try {
    return await fs.readFile(filepath, 'utf8');
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return '';
    }
    throw error;
  }
}
