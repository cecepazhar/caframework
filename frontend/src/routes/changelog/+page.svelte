<script lang="ts">
  import { PageContainer, PageHeader, Card, Badge, Button, Tabs, Icon } from '@cecepazhar/caui';
  import { t, intlLocale } from '$lib/i18n/index.svelte';
  import { openExternalUrl } from '$lib/utils/url';
  import { REPO_URL } from '$lib/appInfo';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  type Kind = 'added' | 'improved' | 'fixed';
  interface Release {
    version: string;
    date: Date;
    changes: { kind: Kind; key: string }[];
  }

  // Sample releases; a product fills this from its own release notes.
  const releases: Release[] = [
    {
      version: '0.1.1',
      date: new Date(2026, 11, 16),
      changes: [
        { kind: 'added', key: 'c1' },
        { kind: 'added', key: 'c2' },
        { kind: 'improved', key: 'c3' },
        { kind: 'fixed', key: 'c4' },
        { kind: 'fixed', key: 'c6' }
      ]
    },
    {
      version: '0.1.0',
      date: new Date(2026, 11, 14),
      changes: [
        { kind: 'added', key: 'c5' },
        { kind: 'added', key: 'c7' },
        { kind: 'improved', key: 'c8' },
        { kind: 'fixed', key: 'c9' }
      ]
    },
    {
      version: '0.0.9',
      date: new Date(2026, 10, 28),
      changes: [
        { kind: 'added', key: 'c10' },
        { kind: 'added', key: 'c11' },
        { kind: 'added', key: 'c12' }
      ]
    }
  ];

  const KIND: Record<Kind, { key: string; variant: 'success' | 'info' | 'warning'; icon: 'plus' | 'zap' | 'check' }> = {
    added: { key: 'tpl.changelog.added', variant: 'success', icon: 'plus' },
    improved: { key: 'tpl.changelog.improved', variant: 'info', icon: 'zap' },
    fixed: { key: 'tpl.changelog.fixed', variant: 'warning', icon: 'check' }
  };

  let filter = $state('all');
  const tabs = $derived([
    { id: 'all', label: t('tpl.changelog.filterAll') },
    { id: 'added', label: t('tpl.changelog.filterAdded') },
    { id: 'improved', label: t('tpl.changelog.filterImproved') },
    { id: 'fixed', label: t('tpl.changelog.filterFixed') }
  ]);

  const visible = $derived(
    releases
      .map((r) => ({ ...r, changes: r.changes.filter((c) => filter === 'all' || c.kind === filter) }))
      .filter((r) => r.changes.length > 0)
  );

  const date = (d: Date) => new Intl.DateTimeFormat(intlLocale(), { dateStyle: 'long' }).format(d);
</script>

<PageContainer surface="none" width="normal" class="space-y-6">
  <PageHeader
    title={t('tpl.changelog.title')}
    subtitle={t('tpl.changelog.subtitle')}
    icon={menuIcon('changelog')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  >
    {#snippet actions()}
      <Button variant="outline" size="sm" onclick={() => openExternalUrl(`${REPO_URL}/releases`)}>
        <Icon name="external-link" size={14} /> {t('tpl.changelog.subscribe')}
      </Button>
    {/snippet}
  </PageHeader>

  <Tabs items={tabs} bind:value={filter} variant="underline" size="sm" />

  <ol class="relative space-y-8 border-l border-[var(--ca-border)] pl-6">
    {#each visible as r, i (r.version)}
      <li class="relative">
        <span
          class="absolute -left-[31px] top-1 h-3.5 w-3.5 rounded-full border-2 border-[var(--ca-surface)] {i === 0 && filter === 'all'
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-border-strong)]'}"
          aria-hidden="true"
        ></span>
        <div class="mb-3 flex flex-wrap items-center gap-2">
          <h2 class="font-mono text-lg font-semibold text-[var(--ca-text-primary)]">v{r.version}</h2>
          {#if r.version === releases[0].version}
            <Badge variant="brand" size="xs">{t('tpl.changelog.latest')}</Badge>
          {/if}
          <time class="text-sm text-[var(--ca-text-muted)]">{date(r.date)}</time>
        </div>
        <Card>
          <ul class="space-y-3">
            {#each r.changes as c (c.key)}
              <li class="flex items-start gap-3 text-sm">
                <Badge variant={KIND[c.kind].variant} size="xs" class="mt-0.5 w-24 shrink-0 justify-center">
                  {t(KIND[c.kind].key)}
                </Badge>
                <span class="text-[var(--ca-text-primary)]">{t(`tpl.changelog.${c.key}`)}</span>
              </li>
            {/each}
          </ul>
        </Card>
      </li>
    {/each}
  </ol>
</PageContainer>
