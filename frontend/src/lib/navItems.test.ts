import { describe, it, expect, beforeEach } from 'vitest';
import { navItems, primaryNavItem, getNavigationConfig } from '$lib/navItems';
import { setSessionPermissionsForTest, resetSessionPermissions } from '$lib/stores/session.svelte';
import { GENERATED_NAV_ITEMS } from '$lib/generated/nav';

describe('Navigation permissions filtering (P16.2)', () => {
  beforeEach(() => {
    resetSessionPermissions();
  });

  it('super role permissions ("*") returns all navigation items', () => {
    setSessionPermissionsForTest(['*']);
    const items = navItems();
    expect(items.length).toBe(GENERATED_NAV_ITEMS.length);
    expect(items.some((i) => i.key === 'notes')).toBe(true);
  });

  it('viewer role permissions ("notes:view") only returns permitted items', () => {
    setSessionPermissionsForTest(['notes:view']);
    const items = navItems();
    expect(items.length).toBeGreaterThan(0);
    expect(items.every((i) => i.permission === 'notes:view' || !i.permission)).toBe(true);
  });

  it('empty permissions returns no restricted items', () => {
    setSessionPermissionsForTest([]);
    const items = navItems();
    expect(items.length).toBe(0);
  });

  it('primary action is pinned to the top of navigation', () => {
    setSessionPermissionsForTest(['*']);
    const config = getNavigationConfig();
    const primary = primaryNavItem();
    if (config.primaryAction) {
      expect(primary).not.toBeNull();
      expect(primary?.key).toBe(config.primaryAction);
      const items = navItems();
      expect(items[0]?.key).toBe(config.primaryAction);
      expect(items[0]?.isPrimary).toBe(true);
    }
  });
});

describe('Bundled template pages are reachable', () => {
  const TEMPLATE_KEYS = [
    'dashboard',
    'table',
    'form',
    'cards',
    'analytics',
    'landing',
    'blog',
    'changelog',
    'docs'
  ];

  beforeEach(() => {
    resetSessionPermissions();
  });

  it('every bundled template has a menu entry that points at its route', () => {
    setSessionPermissionsForTest(['*']);
    const byKey = new Map(navItems().map((i) => [i.key, i]));
    for (const key of TEMPLATE_KEYS) {
      expect(byKey.get(key)?.href, `missing menu entry for "${key}"`).toBe(`/${key}`);
    }
  });

  it('a menu label is translated, not shown as a raw nav.<key> id', () => {
    setSessionPermissionsForTest(['*']);
    for (const item of navItems()) {
      expect(item.label, item.key).not.toMatch(/^nav\./);
    }
  });

  it('each template route exists on disk', async () => {
    const pages = import.meta.glob('/src/routes/*/+page.svelte');
    for (const key of TEMPLATE_KEYS) {
      expect(pages[`/src/routes/${key}/+page.svelte`], `no route for "${key}"`).toBeTruthy();
    }
  });

  it('a viewer sees the templates but not restricted entries', () => {
    setSessionPermissionsForTest(['notes:view', 'docs:view']);
    expect(navItems().map((i) => i.key).sort()).toEqual(['docs', 'notes']);
  });
});

describe('Menu order and routes', () => {
  beforeEach(() => {
    resetSessionPermissions();
  });

  it('the primary action (dashboard) is the first menu entry', () => {
    setSessionPermissionsForTest(['*']);
    expect(navItems()[0]?.key).toBe(getNavigationConfig().primaryAction);
    expect(navItems()[0]?.key).toBe('dashboard');
  });

  it('every entry routes to /<key>; no entry owns the root path', () => {
    setSessionPermissionsForTest(['*']);
    for (const item of navItems()) {
      expect(item.href).toBe(`/${item.key}`);
    }
  });
});
