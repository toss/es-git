import fs from 'node:fs/promises';
import path from 'node:path';
import { Command, Option, UsageError } from 'clipanion';
import micromatch from 'micromatch';
import OpenAI from 'openai';
import {
  isUntranslated,
  markUntranslated,
  parseReferencePage,
  type ReferenceSection,
  renderReferencePage,
  toReferenceSection,
} from '../doc';
import { findRootDir, readFileOrEmpty } from '../fs';
import { LanguageOption } from '../lang';
import { translate } from '../translate';
import { collectReferencePages, type ReferenceEntry, type ReferencePage, runTypedoc } from '../typedoc';

export class ReferenceCommand extends Command {
  static paths = [['reference']];

  readonly patterns = Option.Array('-p,--pattern', [], {
    description: 'Glob for "<page>/<name>", such as "Commit/*". Only the matching pages are written.',
  });
  readonly lang = LanguageOption;
  readonly withOutput = Option.Boolean('--with-output', true);
  readonly translate = Option.Boolean('--translate', false, {
    description: 'Replace the text of every matching entry with a translation by OpenAI. Needs a token and "--lang".',
  });
  readonly translateAiToken = Option.String('--translate-ai-token', {
    description: 'OpenAI API key for "--translate".',
    env: 'TRANSLATE_AI_TOKEN',
  });
  readonly translateAiModel = Option.String('--translate-ai-model', {
    description: 'AI model for when translating documentation with OpenAI. Default model is "gpt-5.2".',
    env: 'TRANSLATE_AI_MODEL',
  });
  readonly translateAiBaseUrl = Option.String('--translate-ai-base-url', {
    description: 'Base url for Open AI.',
    env: 'TRANSLATE_AI_BASE_URL',
  });

  async execute() {
    if (this.translate && (this.translateAiToken == null || this.lang === 'en')) {
      throw new UsageError('"--translate" needs an OpenAI API key and a language other than "en".');
    }
    const rootDir = await findRootDir();
    const { app, project } = await runTypedoc({
      entryPoints: [path.join(rootDir, 'index.d.ts')],
      tsconfig: path.join(rootDir, 'tsconfig.json'),
    });
    if (this.withOutput) {
      await app.generateJson(project, path.join(rootDir, 'docs', 'typedoc-generated.json'));
    }
    const pages = collectReferencePages(project)
      .map(page => ({ page, selected: page.entries.filter(entry => this.isSelected(page, entry)) }))
      .filter(({ selected }) => selected.length > 0);

    const ai = this.translate ? new OpenAI({ apiKey: this.translateAiToken, baseURL: this.translateAiBaseUrl }) : null;

    for (const [i, { page, selected }] of pages.entries()) {
      const filename = path.join(this.lang === 'en' ? '' : this.lang, 'reference', `${page.name}.md`);
      const filepath = path.join(rootDir, 'docs', filename);
      // English comes from the source alone. Other languages keep their committed text unless it is translated again.
      const existing = this.lang === 'en' ? [] : parseReferencePage(await readFileOrEmpty(filepath));
      const sections: ReferenceSection[] = [];
      for (const entry of page.entries) {
        const kept = existing.find(x => x.name === entry.name);
        if (ai != null && selected.includes(entry)) {
          const doc = await translate(ai, entry.doc, this.lang, { model: this.translateAiModel as OpenAI.ChatModel });
          sections.push(toReferenceSection(doc, this.lang));
        } else if (kept != null && !isUntranslated(kept)) {
          sections.push(kept);
        } else {
          const section = toReferenceSection(entry.doc, this.lang);
          if (this.lang === 'en') {
            sections.push(section);
          } else {
            console.warn(`${page.name}/${entry.name} is not translated to "${this.lang}"`);
            sections.push(markUntranslated(section));
          }
        }
      }
      await fs.mkdir(path.dirname(filepath), { recursive: true });
      await fs.writeFile(filepath, renderReferencePage(page.name, sections), 'utf8');
      console.log(`[${i + 1}/${pages.length}] ${filename} generated`);
    }
  }

  private isSelected(page: ReferencePage, entry: ReferenceEntry): boolean {
    return (
      this.patterns.length === 0 ||
      this.patterns.some(pattern => micromatch.isMatch(`${page.name}/${entry.name}`, pattern))
    );
  }
}
