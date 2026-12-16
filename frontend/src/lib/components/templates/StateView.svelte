<script lang="ts">
  // Renders one of the four states of a data view with CAUI components, so every page shows
  // loading, empty and error the same way.
  import type { Snippet } from 'svelte';
  import { Skeleton, EmptyState, Alert, Button } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import type { ViewState } from './states';

  interface Props {
    state: ViewState;
    emptyTitle: string;
    emptyBody: string;
    /** Skeleton rows while loading. */
    rows?: number;
    onretry?: () => void;
    children: Snippet;
  }

  let { state, emptyTitle, emptyBody, rows = 4, onretry, children }: Props = $props();
</script>

{#if state === 'loading'}
  <div class="space-y-3" aria-busy="true" aria-label={t('tpl.common.stateLoading')} data-testid="state-loading">
    {#each Array.from({ length: rows }) as _, i (i)}
      <Skeleton variant="rectangular" class="h-10 w-full rounded-[var(--ca-radius-md)]" />
    {/each}
  </div>
{:else if state === 'empty'}
  <div data-testid="state-empty">
    <EmptyState title={emptyTitle} description={emptyBody} icon="inbox" />
  </div>
{:else if state === 'error'}
  <div data-testid="state-error">
    <Alert variant="danger" title={t('tpl.common.errorTitle')} description={t('tpl.common.errorBody')}>
      {#snippet action()}
        {#if onretry}
          <Button size="sm" variant="outline" onclick={onretry}>{t('tpl.common.retry')}</Button>
        {/if}
      {/snippet}
    </Alert>
  </div>
{:else}
  {@render children()}
{/if}
