import type { PageHeaderAccent } from '@cecepazhar/caui';
import { GENERATED_NAV_ITEMS } from '$lib/generated/nav';
import { APP_ACCENT } from '$lib/appInfo';

/** The page header icon is the menu icon from app.toml, so the sidebar and the page always match. */
export function menuIcon(key: string): string | undefined {
  return GENERATED_NAV_ITEMS.find((item) => item.key === key)?.icon;
}

/** Page headers use the app accent from app.toml. */
export const headerAccent = APP_ACCENT as PageHeaderAccent;
