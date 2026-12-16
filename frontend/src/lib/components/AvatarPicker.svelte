<script lang="ts">
  import { t } from '$lib/i18n/index.svelte';
  import ProfileAvatar, { AVATARS } from './ProfileAvatar.svelte';
  import { onMount } from 'svelte';

  let { value = $bindable('rocket'), size = 48, centered = true }: { value: string; size?: number; centered?: boolean } = $props();

  let isOpen = $state(false);
  let containerRef = $state<HTMLDivElement | null>(null);

  function togglePicker(e: MouseEvent) {
    e.stopPropagation();
    isOpen = !isOpen;
  }

  function selectAvatar(id: string, e: MouseEvent) {
    e.stopPropagation();
    value = id;
    isOpen = false;
  }

  function handleClickOutside(e: MouseEvent) {
    if (isOpen && containerRef && !containerRef.contains(e.target as Node)) {
      isOpen = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && isOpen) {
      isOpen = false;
    }
  }

  onMount(() => {
    document.addEventListener('click', handleClickOutside);
    document.addEventListener('keydown', handleKeydown);
    return () => {
      document.removeEventListener('click', handleClickOutside);
      document.removeEventListener('keydown', handleKeydown);
    };
  });
</script>

<div
  bind:this={containerRef}
  class="relative inline-flex flex-col {centered ? 'items-center justify-center' : 'items-start'} no-drag"
>
  <!-- Main Centered Avatar Button -->
  <button
    type="button"
    onclick={togglePicker}
    aria-haspopup="dialog"
    aria-expanded={isOpen}
    aria-label={t('avatars.pickerLabel')}
    title={t('avatars.pickerLabel')}
    class="relative group rounded-full p-1 ring-2 ring-transparent hover:ring-[var(--ca-brand)]/50 focus:outline-none focus:ring-[var(--ca-brand)] transition-all duration-200 cursor-pointer"
  >
    <div class="relative flex items-center justify-center">
      <ProfileAvatar avatar={value} {size} />
      <!-- Edit Badge Icon -->
      <div
        class="absolute -bottom-1 -right-1 w-5 h-5 rounded-full bg-[var(--ca-brand)] text-[var(--ca-brand-contrast)] flex items-center justify-center shadow-md border-2 border-white group-hover:scale-110 group-hover:bg-[var(--ca-brand)]/90 transition-transform"
        aria-hidden="true"
      >
        <svg class="w-2.5 h-2.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z" />
        </svg>
      </div>
    </div>
  </button>

  <!-- Dropdown / Popover for selecting avatars -->
  {#if isOpen}
    <div
      class="absolute top-full mt-3 z-50 p-3 bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-2xl shadow-2xl animate-in fade-in zoom-in-95 duration-150 w-72 max-h-80 overflow-y-auto scrollbar-none"
      role="dialog"
      aria-label={t('avatars.pickerLabel')}
    >
      <div class="text-[11px] font-semibold uppercase tracking-wider text-[var(--ca-text-muted)] mb-2 px-1 text-center">
        {t('avatars.pickerLabel')} (30 Avatars)
      </div>
      <div class="grid grid-cols-5 gap-2.5 p-1" role="radiogroup">
        {#each AVATARS as option (option.id)}
          <button
            type="button"
            role="radio"
            aria-checked={value === option.id}
            aria-label={option.label}
            title={option.pro ? `${option.label} (Pro Exclusive)` : option.label}
            onclick={(e) => selectAvatar(option.id, e)}
            class="relative justify-self-center flex items-center justify-center rounded-full p-1 ring-2 ring-offset-2 ring-offset-white ring-offset-[color:var(--ca-border-strong)] transition-all cursor-pointer {value === option.id ? 'ring-[var(--ca-brand)] scale-110 shadow-sm' : 'ring-transparent hover:ring-[var(--ca-border)] hover:scale-105'}"
          >
            <ProfileAvatar avatar={option.id} size={32} />
            {#if option.pro}
              <!-- Pro Exclusive Gold Badge -->
              <span
                class="absolute -top-1 -right-1 px-1 py-0.2 min-w-[14px] h-3.5 rounded-full text-[8px] font-black tracking-tight bg-[var(--ca-warning)] text-[var(--ca-text-primary)] flex items-center justify-center shadow-xs border border-white"
                title="Pro Exclusive"
              >
                PRO
              </span>
            {/if}
          </button>
        {/each}
      </div>
    </div>
  {/if}
</div>
