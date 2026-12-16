<script lang="ts">
  import { t } from '$lib/i18n/index.svelte';

  interface Props {
    title?: string;
    message?: string;
    retryLabel?: string;
    onretry?: () => void;
  }

  let {
    title = 'Backend Service Unavailable',
    message = 'Cannot communicate with the core background service. Please verify the application process is running.',
    retryLabel = 'Reconnect',
    onretry
  }: Props = $props();
</script>

<div class="flex flex-col items-center justify-center py-16 px-4 text-center">
  <div class="w-16 h-16 rounded-2xl bg-[var(--ca-warning)]/10 border border-[var(--ca-warning)]/20 flex items-center justify-center text-[var(--ca-warning)] mb-4 shadow-inner">
    <svg class="w-8 h-8" fill="none" viewBox="0 0 24 24" stroke="currentColor">
      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M18.364 5.636a9 9 0 010 12.728m0 0l-2.829-2.829m2.829 2.829L21 21M15.536 8.464a5 5 0 010 7.072m0 0l-2.829-2.829m-4.243 4.243a9 9 0 01-12.728 0m0 0l2.829-2.829m-2.829 2.829L3 21m2.828-12.536a5 5 0 017.072 0m-4.243 4.243L8.464 9.88" />
    </svg>
  </div>

  <h3 class="text-base font-medium text-[var(--ca-text-primary)]">{title}</h3>
  <p class="text-sm text-[var(--ca-text-muted)] mt-1 max-w-sm">{message}</p>

  {#if onretry}
    <button
      onclick={onretry}
      class="mt-5 inline-flex items-center gap-2 px-4 py-2 bg-[var(--ca-text-primary)] hover:opacity-90 text-[var(--ca-canvas)] rounded-lg text-sm font-medium transition border border-[var(--ca-border-strong)] cursor-pointer"
    >
      <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
      </svg>
      {retryLabel}
    </button>
  {/if}
</div>

