<script lang="ts">
  import { t } from '$lib/i18n/index.svelte';
  import Logo from './Logo.svelte';
  import { APP_CONFIG } from '$lib/generated/app';
  import { BRAND_CONFIG } from '$lib/generated/brand';

  let { onClose }: { onClose: () => void } = $props();
  const currentYear = new Date().getFullYear().toString();
  const copyrightText = BRAND_CONFIG.copyright.replace('{year}', currentYear);
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onClose()} />

<div class="fixed inset-0 z-[100] flex items-center justify-center p-4">
  <button
    type="button"
    class="absolute inset-0 bg-black/60 backdrop-blur-sm cursor-default"
    aria-label={t('about.closeDialog')}
    onclick={onClose}
  ></button>

  <div
    role="dialog"
    aria-modal="true"
    aria-labelledby="about-title"
    class="no-drag relative w-full max-w-sm rounded-2xl border border-[var(--ca-border)] bg-[var(--ca-surface)] shadow-2xl p-6 text-center"
  >
    <button
      type="button"
      onclick={onClose}
      class="absolute top-3 right-3 p-1.5 rounded-lg text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
      aria-label={t('common.close')}
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
    </button>

    <div class="flex justify-center mb-3">
      <Logo size={48} mode="brand" />
    </div>
    <h2 id="about-title" class="text-lg font-bold text-[var(--ca-text-primary)]">{APP_CONFIG.name}</h2>
    <p class="mt-1 text-xs font-mono text-[var(--ca-brand)]">v{APP_CONFIG.caframeworkVersion}</p>
    <p class="mt-3 text-sm text-[var(--ca-text-muted)]">
      {t('about.tagline')}
    </p>

    <dl class="mt-5 text-xs text-left divide-y divide-[var(--ca-border)] border-y border-[var(--ca-border)]">
      <div class="flex justify-between py-2">
        <dt class="text-[var(--ca-text-muted)]">{t('about.license')}</dt>
        <dd class="text-[var(--ca-text-primary)] font-medium">MIT</dd>
      </div>
      {#if BRAND_CONFIG.company}
        <div class="flex justify-between py-2">
          <dt class="text-[var(--ca-text-muted)]">Studio / Company</dt>
          <dd class="text-[var(--ca-text-primary)] font-medium">{BRAND_CONFIG.company}</dd>
        </div>
      {/if}
      <div class="flex justify-between py-2">
        <dt class="text-[var(--ca-text-muted)]">{t('about.website')}</dt>
        <dd>
          <a href={BRAND_CONFIG.website} target="_blank" rel="noreferrer" class="text-[var(--ca-brand)] hover:underline font-mono truncate max-w-[180px] inline-block">{BRAND_CONFIG.website}</a>
        </dd>
      </div>
      <div class="flex justify-between py-2">
        <dt class="text-[var(--ca-text-muted)]">Email</dt>
        <dd>
          <a href={`mailto:${BRAND_CONFIG.email}`} class="text-[var(--ca-brand)] hover:underline font-mono">{BRAND_CONFIG.email}</a>
        </dd>
      </div>
      <div class="flex justify-between py-2">
        <dt class="text-[var(--ca-text-muted)]">{t('about.builtBy')}</dt>
        <dd>
          <a href={BRAND_CONFIG.website} target="_blank" rel="noreferrer" class="text-[var(--ca-brand)] hover:underline font-medium">{BRAND_CONFIG.developer}</a>
        </dd>
      </div>
    </dl>

    <!-- Dedication Card -->
    <div class="mt-4 p-3 rounded-xl bg-[var(--ca-brand)]/5 border border-[var(--ca-brand)]/20 text-left">
      <div class="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-wider text-[var(--ca-brand)] mb-1">
        <svg class="w-3 h-3 text-[var(--ca-brand)] shrink-0" fill="currentColor" viewBox="0 0 24 24">
          <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
        </svg>
        <span>{t('about.dedication')}</span>
      </div>
      <p class="text-xs text-[var(--ca-text-secondary)] italic leading-relaxed">
        {t('about.dedicationText')}
      </p>
    </div>

    <div class="mt-4 text-[11px] text-[var(--ca-text-muted)] flex flex-col items-center justify-center gap-1">
      <div>
        {copyrightText}
      </div>
      <div class="flex items-center gap-1.5 text-[var(--ca-text-muted)]">
        <span>{t('about.builtWithLove')}</span>
        <svg class="w-3 h-3 text-[var(--ca-danger)] fill-[var(--ca-danger)] inline-block shrink-0" viewBox="0 0 24 24" aria-label={t('about.love')}>
          <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
        </svg>
        <span>{t('about.fromIndonesia')}</span>
        <span class="inline-flex items-center justify-center overflow-hidden rounded-sm border border-[var(--ca-border)] w-4 h-2.5 shrink-0" title={"Indonesia"}>
          <svg viewBox="0 0 3 2" class="w-full h-full">
            <rect width="3" height="1" fill="#e70011"/>
            <rect y="1" width="3" height="1" fill="#ffffff"/>
          </svg>
        </span>
      </div>
    </div>
  </div>
</div>
