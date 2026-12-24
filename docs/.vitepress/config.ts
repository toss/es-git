import path from 'node:path';
import { defineConfig } from 'vitepress';
import { writeLlmsFiles } from '../gen/llms';
import { en } from './en';
import { ko } from './ko';
import { shared } from './shared';

export default defineConfig({
  ...shared,
  locales: {
    root: { label: 'English', ...en },
    ko: { label: '한국어', ...ko },
  },
  ignoreDeadLinks: [/\/index/],
  async buildEnd(siteConfig) {
    // Generated from `index.d.ts` on every build so the published files match the deployed reference.
    await writeLlmsFiles(path.resolve(siteConfig.root, '..'), siteConfig.outDir);
  },
});
