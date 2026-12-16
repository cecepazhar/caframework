// Literal class map for theme accents.
// Guard requirement (P16.3): NO Tailwind class may be built from a template string (e.g. `bg-${accent}-500`).
// Every class must be written as a static literal string so the Tailwind compiler detects and includes it.

import { APP_ACCENT } from '$lib/appInfo';

export interface AccentTheme {
  name: string;
  primary: string;
  primaryHover: string;
  bgSubtle: string;
  text: string;
  textSubtle: string;
  border: string;
  borderSubtle: string;
  ring: string;
  dot: string;
}

/**
 * One theme for every accent: the colour itself comes from CAUI's `--ca-brand` token, which
 * `applyAccent()` selects through `<html data-accent>`. Literal classes only (guard P16.3).
 */
export const BRAND_THEME: AccentTheme = {
  name: APP_ACCENT,
  primary: 'bg-[var(--ca-brand)] text-[var(--ca-brand-contrast)]',
  primaryHover: 'hover:opacity-90',
  bgSubtle: 'bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]',
  text: 'text-[var(--ca-brand)]',
  textSubtle: 'text-[var(--ca-brand)]/80',
  border: 'border-[var(--ca-brand)]',
  borderSubtle: 'border-[var(--ca-brand)]/20',
  ring: 'focus:ring-[var(--ca-brand)] focus:border-[var(--ca-brand)]',
  dot: 'bg-[var(--ca-brand)]'
};

/** The app's accent theme. Kept as a function so call sites need no change. */
export function getAppAccent(): AccentTheme {
  return BRAND_THEME;
}

/**
 * Applies the app.toml `[app] accent` to CAUI's `--ca-brand` token, through `<html data-accent>`.
 * Every CAUI component and token-based page then uses one brand colour.
 */
export function applyAccent(root: HTMLElement = document.documentElement): void {
  root.dataset.accent = APP_ACCENT;
}
