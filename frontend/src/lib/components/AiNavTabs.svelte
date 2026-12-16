<script lang="ts">
  let { active }: { active: 'routing' | 'personas' | 'habits' | 'skills' | 'quick' } = $props();
</script>

<div class="border-b border-[var(--ca-border)] flex gap-4 overflow-x-auto text-sm font-medium" role="tablist">
  <a
    href="/settings/ai-routing"
    role="tab"
    aria-selected={active === 'routing'}
    class="pb-3 whitespace-nowrap transition-colors border-b-2 {active === 'routing'
      ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
      : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
  >
    Providers & Routing Matrix
  </a>
  <a
    href="/settings/ai-skills"
    role="tab"
    aria-selected={active === 'skills'}
    class="pb-3 whitespace-nowrap transition-colors border-b-2 {active === 'skills'
      ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
      : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
  >
    Custom Skills (@skills)
  </a>
  <a
    href="/settings/ai-personas"
    role="tab"
    aria-selected={active === 'personas'}
    class="pb-3 whitespace-nowrap transition-colors border-b-2 {active === 'personas'
      ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
      : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
  >
    Personas & Prompt Rules
  </a>
  <a
    href="/settings/ai-habits"
    role="tab"
    aria-selected={active === 'habits'}
    class="pb-3 whitespace-nowrap transition-colors border-b-2 {active === 'habits'
      ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
      : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
  >
    Persistent Habit Memory (FTS5)
  </a>
  <a
    href="/settings?tab=ai"
    role="tab"
    aria-selected={active === 'quick'}
    class="pb-3 whitespace-nowrap transition-colors border-b-2 {active === 'quick'
      ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
      : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
  >
    Quick AI Config
  </a>
</div>
