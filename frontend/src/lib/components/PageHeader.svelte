<script module lang="ts">
  /**
   * One literal Tailwind class string per accent, never built from a template — Tailwind's JIT
   * scanner only picks up classes it can see verbatim in source, so `bg-${color}-500/10` would
   * silently produce no styles at all in a production build.
   */
  const ACCENTS = {
    violet: 'bg-[var(--ca-brand)]/10 border-[var(--ca-brand)]/30 text-[var(--ca-brand)]',
    sky: 'bg-[var(--ca-brand)]/10 border-[var(--ca-brand)]/30 text-[var(--ca-brand)]',
    emerald: 'bg-[var(--ca-success)]/10 border-[var(--ca-success)]/30 text-[var(--ca-success)]',
    amber: 'bg-[var(--ca-warning)]/10 border-[var(--ca-warning)]/30 text-[var(--ca-warning)]',
    rose: 'bg-[var(--ca-danger)]/10 border-[var(--ca-danger)]/30 text-[var(--ca-danger)]',
    cyan: 'bg-[var(--ca-brand)]/10 border-[var(--ca-brand)]/30 text-[var(--ca-brand)]',
    indigo: 'bg-[var(--ca-brand)]/10 border-[var(--ca-brand)]/30 text-[var(--ca-brand)]',
    teal: 'bg-[var(--ca-success)]/10 border-[var(--ca-success)]/30 text-[var(--ca-success)]',
    orange: 'bg-[var(--ca-warning)]/10 border-[var(--ca-warning)]/30 text-[var(--ca-warning)]',
    pink: 'bg-[var(--ca-brand)]/10 border-[var(--ca-brand)]/30 text-[var(--ca-brand)]'
  } as const;
  export type PageHeaderAccent = keyof typeof ACCENTS;
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    icon,
    accent = 'sky',
    title,
    badge,
    subtitle,
    actions
  }: {
    /** SVG path `d` attribute(s) — a single string, or several for a multi-path icon. */
    icon: string | string[];
    accent?: PageHeaderAccent;
    title: string;
    /** Small pill next to the title, e.g. "AI Ops Assistant". */
    badge?: string;
    subtitle?: string;
    /** Right-aligned controls (host pickers, primary buttons…), same slot Prompt Studio uses. */
    actions?: Snippet;
  } = $props();

  const paths = $derived(Array.isArray(icon) ? icon : [icon]);
  const accentClass = $derived(ACCENTS[accent]);
</script>

<!-- The header pattern every workspace page shares (originally Prompt Studio's): an accent icon
     tile, title + optional pill badge, a one-line subtitle, and room for page-specific actions
     on the right. Kept as one component so the pattern can't drift page to page. -->
<header class="flex flex-col md:flex-row md:items-center justify-between gap-4 pb-4 border-b border-[var(--ca-border)]">
  <div class="flex items-center gap-3 min-w-0">
    <div class="w-10 h-10 rounded-xl border flex items-center justify-center shrink-0 {accentClass}">
      <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        {#each paths as d}
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" {d} />
        {/each}
      </svg>
    </div>
    <div class="min-w-0">
      <div class="flex items-center gap-2 flex-wrap">
        <h1 class="text-xl md:text-2xl font-bold text-[var(--ca-text-primary)] tracking-tight">{title}</h1>
        {#if badge}
          <span class="text-xs px-2 py-0.5 rounded-full font-semibold border {accentClass}">{badge}</span>
        {/if}
      </div>
      {#if subtitle}
        <p class="text-xs md:text-sm text-[var(--ca-text-muted)]">{subtitle}</p>
      {/if}
    </div>
  </div>

  {#if actions}
    <div class="flex items-center gap-3 shrink-0">
      {@render actions()}
    </div>
  {/if}
</header>
