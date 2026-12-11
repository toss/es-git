import path from 'node:path';
import { Command, Option } from 'clipanion';
import { findRootDir } from '../fs';
import { writeLlmsFiles } from '../llms';

export class LlmsCommand extends Command {
  static paths = [['llms']];

  readonly outDir = Option.String('--out-dir', {
    description: 'Directory to write llms.txt and llms-full.txt to. Default is "docs/public".',
  });

  async execute() {
    const rootDir = await findRootDir();
    const outDir = this.outDir != null ? path.resolve(this.outDir) : path.join(rootDir, 'docs', 'public');
    const written = await writeLlmsFiles(rootDir, outDir);
    for (const filepath of written) {
      console.log(`${path.relative(rootDir, filepath)} generated`);
    }
  }
}
