import { describe, it, expect } from 'vitest';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import en from '$lib/i18n/locales/en';
import { GUIDE_SECTIONS } from './guides';

const DOCS = resolve(__dirname, '../../../../docs');

describe('/docs guide list', () => {
  const guides = GUIDE_SECTIONS.flatMap((s) => s.guides);

  it('every linked guide exists in docs/', () => {
    for (const g of guides) {
      expect(existsSync(resolve(DOCS, g.file)), `docs/${g.file} is missing`).toBe(true);
    }
  });

  it('every guide has a title and a summary in the dictionary', () => {
    const docs = en.tpl.docs as Record<string, string>;
    for (const g of guides) {
      expect(docs[g.id], `tpl.docs.${g.id}`).toBeTruthy();
      expect(docs[`${g.id}x`], `tpl.docs.${g.id}x`).toBeTruthy();
    }
  });
});
