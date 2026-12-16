<script lang="ts">
  import { t } from '$lib/i18n/index.svelte';
  import { getToasts, removeToast, getConfirmDialog, resolveConfirm } from '$lib/stores/uiNotifications.svelte';
  import UpdateToast from './UpdateToast.svelte';

  const toasts = $derived(getToasts());
  const confirm = $derived(getConfirmDialog());
</script>

<!-- Toast Container (Bottom-Right) -->
<div class="fixed bottom-5 right-5 z-[9999] flex flex-col gap-2 max-w-sm pointer-events-none">
  {#each toasts as toast (toast.id)}
    <div
      class="pointer-events-auto p-4 rounded-xl shadow-2xl border text-sm flex items-start gap-3 backdrop-blur-md transition-all duration-300 transform translate-y-0
      {toast.type === 'success'
        ? 'bg-white/95 border-[var(--ca-success)]/40'
        : toast.type === 'error'
          ? 'bg-white/95 border-[var(--ca-danger)]/40'
          : 'bg-white/95 border-[var(--ca-brand)]/40'}"
    >
      <div class="shrink-0 mt-0.5">
        {#if toast.type === 'success'}
          <svg class="w-4 h-4 text-[var(--ca-success)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path></svg>
        {:else if toast.type === 'error'}
          <svg class="w-4 h-4 text-[var(--ca-danger)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg>
        {:else}
          <svg class="w-4 h-4 text-[var(--ca-brand)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
        {/if}
      </div>
      <div class="flex-1 text-xs leading-relaxed text-[var(--ca-text-secondary)]">
        {toast.message}
      </div>
      <button
        onclick={() => removeToast(toast.id)}
        class="shrink-0 text-[var(--ca-text-muted)] hover:text-[var(--ca-text-secondary)] p-0.5 rounded transition-colors"
        aria-label={t('notify.closeNotification')}
      >
        <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg>
      </button>
    </div>
  {/each}
  <!-- Last in the column so transient toasts stack above it instead of covering it. -->
  <UpdateToast />
</div>

<!-- Global Confirm Dialog Modal -->
{#if confirm.isOpen}
  <div class="fixed inset-0 z-[99999] bg-black/40 dark:bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
    <div class="bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-2xl p-6 max-w-md w-full shadow-2xl space-y-4 animate-in fade-in zoom-in-95 duration-150">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl flex items-center justify-center shrink-0 {confirm.danger ? 'bg-[var(--ca-danger)]/10 text-[var(--ca-danger)] border border-[var(--ca-danger)]/20' : 'bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] border border-[var(--ca-brand)]/20'}">
          {#if confirm.danger}
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"></path></svg>
          {:else}
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
          {/if}
        </div>
        <div>
          <h3 class="font-bold text-[var(--ca-text-primary)] text-base">{confirm.title}</h3>
        </div>
      </div>

      <p class="text-xs text-[var(--ca-text-secondary)] leading-relaxed pl-13">
        {confirm.message}
      </p>

      <div class="flex justify-end gap-2 pt-3 border-t border-[var(--ca-border)]">
        <button
          onclick={() => resolveConfirm(false)}
          class="px-4 py-2 bg-[var(--ca-surface-elevated)] hover:bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)] rounded-lg text-xs font-medium transition-colors"
        >
          {confirm.cancelText}
        </button>
        <button
          onclick={() => resolveConfirm(true)}
          class="px-4 py-2 rounded-lg text-xs font-medium transition-colors {confirm.danger ? 'bg-[var(--ca-danger)] hover:bg-[var(--ca-danger)]/90 text-[var(--ca-brand-contrast)] shadow-lg shadow-[color:var(--ca-danger)]/20' : 'bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] shadow-lg shadow-[color:var(--ca-brand)]/20'}"
        >
          {confirm.confirmText}
        </button>
      </div>
    </div>
  </div>
{/if}
