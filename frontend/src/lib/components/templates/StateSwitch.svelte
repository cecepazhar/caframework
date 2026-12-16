<script lang="ts">
  // Lets a template page preview its four states. Product pages drop this and derive the state
  // from their own data loading.
  import { SegmentedControl } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import type { ViewState } from './states';

  let { value = $bindable('data') }: { value?: ViewState } = $props();

  const options = $derived([
    { value: 'data', label: t('tpl.common.stateData') },
    { value: 'loading', label: t('tpl.common.stateLoading') },
    { value: 'empty', label: t('tpl.common.stateEmpty') },
    { value: 'error', label: t('tpl.common.stateError') }
  ]);
</script>

<div class="flex items-center gap-2" data-testid="state-switch">
  <span class="hidden text-xs text-[var(--ca-text-muted)] sm:inline">{t('tpl.common.state')}</span>
  <SegmentedControl {options} bind:value size="sm" />
</div>
