<script lang="ts">
  // The root route has no page of its own: open the first menu entry the session may see
  // (the `[navigation] primary_action` from app.toml is pinned first), or Settings when none.
  import { goto } from '$app/navigation';
  import { navItems, settingsNavItem } from '$lib/navItems';

  $effect(() => {
    const target = navItems()[0]?.href ?? settingsNavItem().href;
    goto(target, { replaceState: true });
  });
</script>
