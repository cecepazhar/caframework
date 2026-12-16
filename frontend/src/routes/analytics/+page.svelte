<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    StatCard,
    BarChart,
    ProgressBar,
    Table,
    SegmentedControl,
    Icon,
    type IconName
  } from '@cecepazhar/caui';
  import { t, intlLocale } from '$lib/i18n/index.svelte';
  import StateSwitch from '$lib/components/templates/StateSwitch.svelte';
  import StateView from '$lib/components/templates/StateView.svelte';
  import type { ViewState } from '$lib/components/templates/states';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  let viewState = $state<ViewState>('data');
  let range = $state('30');

  const rangeOptions = $derived([
    { value: '7', label: t('tpl.analytics.range7') },
    { value: '30', label: t('tpl.analytics.range30') },
    { value: '90', label: t('tpl.analytics.range90') }
  ]);

  // Signed percentage in the active locale, e.g. +12.4% (en) or +12,4% (id).
  const delta = (v: number) =>
    new Intl.NumberFormat(intlLocale(), { style: 'percent', maximumFractionDigits: 1, signDisplay: 'always' }).format(v);
  const num = (v: number) => new Intl.NumberFormat(intlLocale()).format(Math.round(v));
  const pct = (v: number) => new Intl.NumberFormat(intlLocale(), { style: 'percent', maximumFractionDigits: 1 }).format(v);

  // A smooth, deterministic series: the same numbers every run for a given range.
  const days = $derived(Number(range));
  const series = $derived(
    Array.from({ length: days }, (_, i) => Math.round(820 + 260 * Math.sin(i / 3.1) + 9 * i + ((i * 37) % 90)))
  );
  // Bucket long ranges so the chart keeps readable bar widths.
  const chart = $derived.by(() => {
    const size = days <= 7 ? 1 : days <= 30 ? 2 : 6;
    const out: { label: string; value: number }[] = [];
    for (let i = 0; i < series.length; i += size) {
      const slice = series.slice(i, i + size);
      const day = new Date(2026, 11, 16 - (series.length - i) + 1);
      out.push({
        label: new Intl.DateTimeFormat(intlLocale(), { day: 'numeric', month: 'short' }).format(day),
        value: Math.round(slice.reduce((a, b) => a + b, 0) / slice.length)
      });
    }
    return out;
  });

  const totalVisitors = $derived(series.reduce((a, b) => a + b, 0));
  const stats = $derived<
    { label: string; value: string; icon: IconName; delta: string; trend: 'up' | 'down' | 'neutral' }[]
  >([
    { label: t('tpl.analytics.visitors'), value: num(totalVisitors), icon: 'users', delta: delta(0.098), trend: 'up' },
    { label: t('tpl.analytics.pageviews'), value: num(totalVisitors * 2.7), icon: 'eye', delta: delta(0.061), trend: 'up' },
    { label: t('tpl.analytics.duration'), value: '3m 42s', icon: 'clock', delta: delta(0.003), trend: 'neutral' },
    { label: t('tpl.analytics.bounce'), value: pct(0.384), icon: 'activity', delta: delta(-0.024), trend: 'up' }
  ]);

  const channels = $derived([
    { label: t('tpl.analytics.chSearch'), value: 0.41 },
    { label: t('tpl.analytics.chDirect'), value: 0.27 },
    { label: t('tpl.analytics.chSocial'), value: 0.16 },
    { label: t('tpl.analytics.chReferral'), value: 0.11 },
    { label: t('tpl.analytics.chEmail'), value: 0.05 }
  ]);

  const devices = $derived<{ label: string; value: number; icon: IconName }[]>([
    { label: t('tpl.analytics.devDesktop'), value: 0.58, icon: 'terminal' },
    { label: t('tpl.analytics.devMobile'), value: 0.36, icon: 'grid' },
    { label: t('tpl.analytics.devTablet'), value: 0.06, icon: 'layers' }
  ]);

  const pages = $derived(
    [
      { page: '/', views: 0.31, time: '1m 12s' },
      { page: '/pricing', views: 0.18, time: '2m 40s' },
      { page: '/docs/getting-started', views: 0.14, time: '5m 03s' },
      { page: '/blog/encrypted-vault', views: 0.09, time: '4m 21s' },
      { page: '/changelog', views: 0.06, time: '1m 55s' }
    ].map((p) => ({ ...p, views: num(p.views * totalVisitors * 2.7) }))
  );
  const columns = $derived([
    { key: 'page', label: t('tpl.analytics.colPage') },
    { key: 'views', label: t('tpl.analytics.colViews'), align: 'right' as const },
    { key: 'time', label: t('tpl.analytics.colAvgTime'), align: 'right' as const }
  ]);
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  <PageHeader
    title={t('tpl.analytics.title')}
    subtitle={t('tpl.analytics.subtitle')}
    icon={menuIcon('analytics')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  >
    {#snippet actions()}
      <StateSwitch bind:value={viewState} />
      <SegmentedControl options={rangeOptions} bind:value={range} size="sm" />
    {/snippet}
  </PageHeader>

  <StateView
    state={viewState}
    rows={8}
    emptyTitle={t('tpl.dashboard.emptyTitle')}
    emptyBody={t('tpl.dashboard.emptyBody')}
    onretry={() => (viewState = 'data')}
  >
    <section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {#each stats as s (s.label)}
        <StatCard {...s} hint={t('tpl.common.vsLastPeriod')} />
      {/each}
    </section>

    <Card title={t('tpl.analytics.traffic')}>
      <BarChart data={chart} label={t('tpl.analytics.traffic')} format={num} height={240} />
    </Card>

    <section class="grid grid-cols-1 gap-4 lg:grid-cols-3">
      <Card title={t('tpl.analytics.channels')}>
        <ul class="space-y-4">
          {#each channels as c (c.label)}
            <li>
              <div class="mb-1.5 flex justify-between text-sm">
                <span class="text-[var(--ca-text-primary)]">{c.label}</span>
                <span class="tabular-nums text-[var(--ca-text-muted)]">{pct(c.value)}</span>
              </div>
              <ProgressBar value={c.value * 100} variant="brand" size="sm" label={c.label} />
            </li>
          {/each}
        </ul>
      </Card>

      <Card title={t('tpl.analytics.devices')}>
        <ul class="space-y-4">
          {#each devices as d (d.label)}
            <li class="flex items-center gap-3">
              <span class="inline-flex h-9 w-9 items-center justify-center rounded-[var(--ca-radius-md)] bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)]">
                <Icon name={d.icon} size={16} />
              </span>
              <div class="flex-1">
                <div class="mb-1 flex justify-between text-sm">
                  <span class="text-[var(--ca-text-primary)]">{d.label}</span>
                  <span class="tabular-nums text-[var(--ca-text-muted)]">{pct(d.value)}</span>
                </div>
                <ProgressBar value={d.value * 100} variant="brand" size="sm" label={d.label} />
              </div>
            </li>
          {/each}
        </ul>
      </Card>

      <Card title={t('tpl.analytics.topPages')}>
        <Table {columns} data={pages} compact>
          {#snippet cell({ item, column })}
            {@const p = item as (typeof pages)[number]}
            {#if column.key === 'page'}
              <span class="font-mono text-xs">{p.page}</span>
            {:else if column.key === 'views'}
              <span class="tabular-nums">{p.views}</span>
            {:else}
              <span class="tabular-nums text-[var(--ca-text-muted)]">{p.time}</span>
            {/if}
          {/snippet}
        </Table>
      </Card>
    </section>
  </StateView>
</PageContainer>
