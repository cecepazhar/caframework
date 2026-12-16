<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    Badge,
    Button,
    StatCard,
    BarChart,
    ProgressBar,
    Table,
    Icon,
    type IconName
  } from '@cecepazhar/caui';
  import { t, intlLocale } from '$lib/i18n/index.svelte';
  import StateSwitch from '$lib/components/templates/StateSwitch.svelte';
  import StateView from '$lib/components/templates/StateView.svelte';
  import type { ViewState } from '$lib/components/templates/states';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  let viewState = $state<ViewState>('data');

  const money = (v: number) =>
    new Intl.NumberFormat(intlLocale(), { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }).format(v);
  // Signed percentage in the active locale, e.g. +12.4% (en) or +12,4% (id).
  const delta = (v: number) =>
    new Intl.NumberFormat(intlLocale(), { style: 'percent', maximumFractionDigits: 1, signDisplay: 'always' }).format(v);
  const num = (v: number) => new Intl.NumberFormat(intlLocale()).format(v);
  const month = (i: number) =>
    new Intl.DateTimeFormat(intlLocale(), { month: 'short' }).format(new Date(2026, i, 1));

  const monthly = [18, 22, 21, 26, 24, 29, 31, 30, 34, 38, 41, 46].map((v) => v * 1000);
  const chart = $derived(monthly.map((value, i) => ({ label: month(i), value })));

  const stats = $derived<
    { label: string; value: string; icon: IconName; delta: string; trend: 'up' | 'down' | 'neutral' }[]
  >([
    { label: t('tpl.dashboard.revenue'), value: money(46200), icon: 'chart', delta: delta(0.124), trend: 'up' },
    { label: t('tpl.dashboard.orders'), value: num(1429), icon: 'cart', delta: delta(0.081), trend: 'up' },
    { label: t('tpl.dashboard.customers'), value: num(862), icon: 'users', delta: delta(0.032), trend: 'up' },
    { label: t('tpl.dashboard.conversion'), value: new Intl.NumberFormat(intlLocale(), { style: 'percent', maximumFractionDigits: 1 }).format(0.034), icon: 'activity', delta: delta(-0.004), trend: 'down' }
  ]);

  const goals = $derived([
    { label: t('tpl.dashboard.goalRevenue'), value: 77, detail: `${money(46200)} / ${money(60000)}` },
    { label: t('tpl.dashboard.goalCustomers'), value: 64, detail: '128 / 200' },
    { label: t('tpl.dashboard.goalTickets'), value: 91, detail: '182 / 200' }
  ]);

  type OrderStatus = 'paid' | 'pending' | 'refunded' | 'failed';
  const STATUS: Record<OrderStatus, { key: string; variant: 'success' | 'warning' | 'neutral' | 'danger' }> = {
    paid: { key: 'tpl.dashboard.statusPaid', variant: 'success' },
    pending: { key: 'tpl.dashboard.statusPending', variant: 'warning' },
    refunded: { key: 'tpl.dashboard.statusRefunded', variant: 'neutral' },
    failed: { key: 'tpl.dashboard.statusFailed', variant: 'danger' }
  };

  const orders: { id: string; customer: string; date: Date; total: number; status: OrderStatus }[] = [
    { id: '#10482', customer: 'Sari Wulandari', date: new Date(2026, 11, 16), total: 249, status: 'paid' },
    { id: '#10481', customer: 'Budi Santoso', date: new Date(2026, 11, 16), total: 89, status: 'pending' },
    { id: '#10480', customer: 'Maya Lestari', date: new Date(2026, 11, 15), total: 1290, status: 'paid' },
    { id: '#10479', customer: 'Andi Pratama', date: new Date(2026, 11, 15), total: 39, status: 'refunded' },
    { id: '#10478', customer: 'Rina Kusuma', date: new Date(2026, 11, 14), total: 420, status: 'failed' }
  ];

  const columns = $derived([
    { key: 'id', label: t('tpl.dashboard.colOrder') },
    { key: 'customer', label: t('tpl.dashboard.colCustomer') },
    { key: 'date', label: t('tpl.dashboard.colDate') },
    { key: 'status', label: t('tpl.common.status') },
    { key: 'total', label: t('tpl.dashboard.colTotal'), align: 'right' as const }
  ]);

  const activity = $derived<{ icon: IconName; text: string; when: string }[]>([
    { icon: 'credit-card', text: t('tpl.dashboard.actPayment', { name: 'Sari W.', ref: 'INV-2291' }), when: t('tpl.dashboard.minutesAgo', { count: 4 }) },
    { icon: 'user', text: t('tpl.dashboard.actSignup', { name: 'Dimas A.' }), when: t('tpl.dashboard.minutesAgo', { count: 27 }) },
    { icon: 'refresh', text: t('tpl.dashboard.actRefund', { ref: '#10479' }), when: t('tpl.dashboard.hoursAgo', { count: 1 }) },
    { icon: 'star', text: t('tpl.dashboard.actReview', { name: 'Maya L.' }), when: t('tpl.dashboard.hoursAgo', { count: 3 }) },
    { icon: 'download', text: t('tpl.dashboard.actExport'), when: t('tpl.dashboard.hoursAgo', { count: 5 }) }
  ]);

  const dateFmt = (d: Date) => new Intl.DateTimeFormat(intlLocale(), { day: 'numeric', month: 'short' }).format(d);
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  <PageHeader
    title={t('tpl.dashboard.title')}
    subtitle={t('tpl.dashboard.subtitle')}
    icon={menuIcon('dashboard')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  >
    {#snippet actions()}
      <StateSwitch bind:value={viewState} />
      <Button variant="outline" size="sm"><Icon name="download" size={14} /> {t('tpl.dashboard.export')}</Button>
      <Button variant="primary" size="sm"><Icon name="plus" size={14} /> {t('tpl.dashboard.newReport')}</Button>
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

    <section class="grid grid-cols-1 gap-4 lg:grid-cols-3">
      <Card class="lg:col-span-2" title={t('tpl.dashboard.revenueChart')} description={t('tpl.dashboard.revenueChartHint')}>
        <BarChart data={chart} label={t('tpl.dashboard.revenueChart')} format={money} height={220} />
      </Card>
      <Card title={t('tpl.dashboard.goals')}>
        <ul class="space-y-5">
          {#each goals as g (g.label)}
            <li>
              <div class="mb-1.5 flex items-baseline justify-between gap-2 text-sm">
                <span class="text-[var(--ca-text-primary)]">{g.label}</span>
                <span class="text-xs tabular-nums text-[var(--ca-text-muted)]">{g.value}%</span>
              </div>
              <ProgressBar value={g.value} variant="brand" size="sm" label={g.label} />
              <p class="mt-1 text-xs tabular-nums text-[var(--ca-text-muted)]">{g.detail}</p>
            </li>
          {/each}
        </ul>
      </Card>
    </section>

    <section class="grid grid-cols-1 gap-4 lg:grid-cols-3">
      <Card class="lg:col-span-2" title={t('tpl.dashboard.recentOrders')} description={t('tpl.dashboard.recentOrdersHint')}>
        {#snippet headerAction()}
          <a href="/table" class="text-xs font-medium text-[var(--ca-brand)] hover:underline">{t('tpl.common.viewAll')}</a>
        {/snippet}
        <Table {columns} data={orders} compact>
          {#snippet cell({ item, column })}
            {@const o = item as (typeof orders)[number]}
            {#if column.key === 'status'}
              <Badge variant={STATUS[o.status].variant}>{t(STATUS[o.status].key)}</Badge>
            {:else if column.key === 'total'}
              <span class="tabular-nums">{money(o.total)}</span>
            {:else if column.key === 'date'}
              {dateFmt(o.date)}
            {:else if column.key === 'id'}
              <span class="font-mono text-xs text-[var(--ca-text-secondary)]">{o.id}</span>
            {:else}
              {o.customer}
            {/if}
          {/snippet}
        </Table>
      </Card>
      <Card title={t('tpl.dashboard.activity')} description={t('tpl.dashboard.activityHint')}>
        <ol class="space-y-4">
          {#each activity as a, i (i)}
            <li class="flex gap-3">
              <span class="mt-0.5 inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)]">
                <Icon name={a.icon} size={14} />
              </span>
              <div class="min-w-0">
                <p class="text-sm text-[var(--ca-text-primary)]">{a.text}</p>
                <p class="text-xs text-[var(--ca-text-muted)]">{a.when}</p>
              </div>
            </li>
          {/each}
        </ol>
      </Card>
    </section>
  </StateView>
</PageContainer>
