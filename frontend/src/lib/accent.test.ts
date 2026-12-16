import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { CA_ACCENTS } from '@cecepazhar/caui';
import { applyAccent, getAppAccent } from '$lib/accent';
import { APP_ACCENT } from '$lib/appInfo';

/** The accents app.toml may name, read from the Rust validator so the two cannot drift. */
function allowedAccents(): string[] {
  const src = readFileSync(resolve(__dirname, '../../../crates/caf-template/src/validation.rs'), 'utf8');
  const m = src.match(/ALLOWED_ACCENTS: &\[&str\] = &\[([\s\S]*?)\];/);
  if (!m) throw new Error('ALLOWED_ACCENTS not found in validation.rs');
  return [...m[1].matchAll(/"([a-z]+)"/g)].map((x) => x[1]);
}

describe('app accent → CAUI brand token', () => {
  it('every accent app.toml may name has a CAUI data-accent theme', () => {
    const allowed = allowedAccents();
    expect(allowed.length).toBeGreaterThan(0);
    for (const key of allowed) {
      expect(CA_ACCENTS as readonly string[], `CAUI has no data-accent="${key}"`).toContain(key);
    }
  });

  it('applyAccent sets <html data-accent> to the configured accent', () => {
    const el = document.createElement('html');
    applyAccent(el);
    expect(el.getAttribute('data-accent')).toBe(APP_ACCENT);
  });

  it('the accent theme uses the brand token, not a fixed palette', () => {
    const { primary, bgSubtle, text, border, ring, dot } = getAppAccent();
    for (const cls of [primary, bgSubtle, text, border, ring, dot]) {
      expect(cls).toContain('var(--ca-brand');
      expect(cls).not.toMatch(/(sky|indigo|emerald|rose|violet|amber)-\d/);
    }
  });
});
