<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    Badge,
    Button,
    Table,
    Pagination,
    SearchInput,
    Select,
    Modal,
    Input,
    Avatar,
    EmptyState,
    Icon
  } from '@cecepazhar/caui';
  import { t, intlLocale } from '$lib/i18n/index.svelte';
  import { showToast } from '$lib/stores/uiNotifications.svelte';
  import StateSwitch from '$lib/components/templates/StateSwitch.svelte';
  import StateView from '$lib/components/templates/StateView.svelte';
  import type { ViewState } from '$lib/components/templates/states';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  type Status = 'active' | 'trial' | 'inactive';
  type Plan = 'free' | 'pro' | 'team';
  interface Customer {
    id: number;
    name: string;
    email: string;
    city: string;
    plan: Plan;
    status: Status;
    spent: number;
    joined: Date;
  }

  const FIRST = ['Sari', 'Budi', 'Maya', 'Andi', 'Rina', 'Dimas', 'Lina', 'Agus', 'Putri', 'Eko', 'Nina', 'Hendra'];
  const LAST = ['Wulandari', 'Santoso', 'Lestari', 'Pratama', 'Kusuma', 'Saputra', 'Hidayat', 'Rahman'];
  const CITIES = ['Jakarta', 'Bandung', 'Surabaya', 'Yogyakarta', 'Medan', 'Makassar', 'Denpasar', 'Semarang'];
  const PLANS: Plan[] = ['free', 'pro', 'team'];
  const STATUSES: Status[] = ['active', 'active', 'trial', 'inactive'];

  // Deterministic sample data: the same rows on every run, so screenshots and tests are stable.
  let customers = $state<Customer[]>(
    Array.from({ length: 48 }, (_, i) => {
      const first = FIRST[i % FIRST.length];
      const last = LAST[Math.floor(i / FIRST.length) % LAST.length];
      return {
        id: i + 1,
        name: `${first} ${last}`,
        email: `${first}.${last}${i}@example.com`.toLowerCase(),
        city: CITIES[(i * 3) % CITIES.length],
        plan: PLANS[(i * 7) % PLANS.length],
        status: STATUSES[(i * 3) % STATUSES.length],
        spent: ((i * 7919) % 2400) + 15,
        joined: new Date(2026, (i * 5) % 12, ((i * 11) % 27) + 1)
      };
    })
  );

  let viewState = $state<ViewState>('data');
  let query = $state('');
  let statusFilter = $state('all');
  let planFilter = $state('all');
  let sortKey = $state('name');
  let sortDir = $state<'asc' | 'desc'>('asc');
  let page = $state(1);
  let pageSize = $state(10);

  const STATUS_BADGE: Record<Status, 'success' | 'info' | 'neutral'> = { active: 'success', trial: 'info', inactive: 'neutral' };
  const statusLabel = (s: Status) =>
    t(s === 'active' ? 'tpl.table.statusActive' : s === 'trial' ? 'tpl.table.statusTrial' : 'tpl.table.statusInactive');
  const planLabel = (p: Plan) =>
    t(p === 'free' ? 'tpl.table.planFree' : p === 'pro' ? 'tpl.table.planPro' : 'tpl.table.planTeam');

  const money = (v: number) =>
    new Intl.NumberFormat(intlLocale(), { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }).format(v);
  const date = (d: Date) => new Intl.DateTimeFormat(intlLocale(), { dateStyle: 'medium' }).format(d);

  const statusOptions = $derived([
    { value: 'all', label: t('tpl.common.all') },
    { value: 'active', label: t('tpl.table.statusActive') },
    { value: 'trial', label: t('tpl.table.statusTrial') },
    { value: 'inactive', label: t('tpl.table.statusInactive') }
  ]);
  const planOptions = $derived([
    { value: 'all', label: t('tpl.common.all') },
    { value: 'free', label: t('tpl.table.planFree') },
    { value: 'pro', label: t('tpl.table.planPro') },
    { value: 'team', label: t('tpl.table.planTeam') }
  ]);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const rows = customers.filter(
      (c) =>
        (statusFilter === 'all' || c.status === statusFilter) &&
        (planFilter === 'all' || c.plan === planFilter) &&
        (!q || c.name.toLowerCase().includes(q) || c.email.includes(q) || c.city.toLowerCase().includes(q))
    );
    const dir = sortDir === 'asc' ? 1 : -1;
    return rows.sort((a, b) => {
      const av = a[sortKey as keyof Customer];
      const bv = b[sortKey as keyof Customer];
      return (av < bv ? -1 : av > bv ? 1 : 0) * dir;
    });
  });

  const pageRows = $derived(filtered.slice((page - 1) * pageSize, page * pageSize));

  // Any filter change goes back to the first page.
  $effect(() => {
    void query;
    void statusFilter;
    void planFilter;
    page = 1;
  });

  const columns = $derived([
    { key: 'name', label: t('tpl.table.colName'), sortable: true },
    { key: 'city', label: t('tpl.table.colCity'), sortable: true },
    { key: 'plan', label: t('tpl.table.colPlan'), sortable: true },
    { key: 'status', label: t('tpl.common.status'), sortable: true },
    { key: 'joined', label: t('tpl.table.colJoined'), sortable: true },
    { key: 'spent', label: t('tpl.table.colSpent'), sortable: true, align: 'right' as const }
  ]);

  function clearFilters() {
    query = '';
    statusFilter = 'all';
    planFilter = 'all';
  }

  // Detail and add dialogs
  let selected = $state<Customer | null>(null);
  let adding = $state(false);
  let form = $state({ name: '', email: '', city: '' });
  let submitted = $state(false);
  const errors = $derived({
    name: form.name.trim().length < 2 ? t('tpl.table.errName') : '',
    email: /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(form.email) ? '' : t('tpl.table.errEmail')
  });

  function openAdd() {
    form = { name: '', email: '', city: '' };
    submitted = false;
    adding = true;
  }

  function saveCustomer() {
    submitted = true;
    if (errors.name || errors.email) return;
    customers = [
      {
        id: customers.length + 1,
        name: form.name.trim(),
        email: form.email.trim().toLowerCase(),
        city: form.city.trim() || '—',
        plan: 'free',
        status: 'trial',
        spent: 0,
        joined: new Date()
      },
      ...customers
    ];
    adding = false;
    showToast(t('tpl.table.added'), 'success');
  }

  const initials = (name: string) =>
    name
      .split(' ')
      .map((p) => p[0])
      .join('')
      .slice(0, 2)
      .toUpperCase();
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  <PageHeader
    title={t('tpl.table.title')}
    subtitle={t('tpl.table.subtitle')}
    icon={menuIcon('table')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  >
    {#snippet actions()}
      <StateSwitch bind:value={viewState} />
      <Button variant="primary" size="sm" onclick={openAdd}><Icon name="plus" size={14} /> {t('tpl.table.add')}</Button>
    {/snippet}
  </PageHeader>

  <Card>
    <div class="mb-4 flex flex-col gap-3 md:flex-row md:items-end">
      <SearchInput bind:value={query} placeholder={t('tpl.table.searchPlaceholder')} label={t('tpl.common.search')} class="md:flex-1" />
      <Select options={statusOptions} bind:value={statusFilter} label={t('tpl.table.filterStatus')} class="md:w-44" />
      <Select options={planOptions} bind:value={planFilter} label={t('tpl.table.filterPlan')} class="md:w-44" />
    </div>

    <StateView
      state={viewState}
      rows={pageSize}
      emptyTitle={t('tpl.table.emptyTitle')}
      emptyBody={t('tpl.table.emptyBody')}
      onretry={() => (viewState = 'data')}
    >
      {#if filtered.length === 0}
        <EmptyState icon="search" title={t('tpl.table.noResults')} description={t('tpl.table.noResultsBody')}>
          {#snippet action()}
            <Button variant="outline" size="sm" onclick={clearFilters}>{t('tpl.table.clearFilters')}</Button>
          {/snippet}
        </EmptyState>
      {:else}
        <p class="mb-2 text-xs text-[var(--ca-text-muted)]" aria-live="polite">
          {t('tpl.table.results', { count: filtered.length })}
        </p>
        <Table
          {columns}
          data={pageRows}
          {sortKey}
          sortDirection={sortDir}
          onSort={(key, dir) => {
            sortKey = key;
            sortDir = dir;
          }}
          onRowClick={(row) => (selected = row as Customer)}
        >
          {#snippet cell({ item, column })}
            {@const c = item as Customer}
            {#if column.key === 'name'}
              <div class="flex items-center gap-3">
                <Avatar size="sm" fallback={initials(c.name)} />
                <div class="min-w-0">
                  <p class="truncate font-medium text-[var(--ca-text-primary)]">{c.name}</p>
                  <p class="truncate text-xs text-[var(--ca-text-muted)]">{c.email}</p>
                </div>
              </div>
            {:else if column.key === 'status'}
              <Badge variant={STATUS_BADGE[c.status]}>{statusLabel(c.status)}</Badge>
            {:else if column.key === 'plan'}
              {planLabel(c.plan)}
            {:else if column.key === 'joined'}
              {date(c.joined)}
            {:else if column.key === 'spent'}
              <span class="tabular-nums">{money(c.spent)}</span>
            {:else}
              {c.city}
            {/if}
          {/snippet}
          {#snippet actions({ item })}
            <Button variant="ghost" size="sm" onclick={() => (selected = item as Customer)}>{t('tpl.table.view')}</Button>
          {/snippet}
        </Table>
        <Pagination
          class="mt-4"
          {page}
          {pageSize}
          total={filtered.length}
          pageSizeOptions={[10, 25, 50]}
          onPageChange={(p) => (page = p)}
          onPageSizeChange={(s) => {
            pageSize = s;
            page = 1;
          }}
        />
      {/if}
    </StateView>
  </Card>
</PageContainer>

<Modal open={selected !== null} title={t('tpl.table.detailTitle')} onclose={() => (selected = null)} size="md">
  {#if selected}
    <div class="flex items-center gap-4">
      <Avatar size="lg" fallback={initials(selected.name)} />
      <div>
        <p class="text-lg font-semibold text-[var(--ca-text-primary)]">{selected.name}</p>
        <p class="text-sm text-[var(--ca-text-muted)]">{selected.email}</p>
      </div>
    </div>
    <dl class="mt-6 grid grid-cols-2 gap-4 text-sm">
      <div><dt class="text-xs text-[var(--ca-text-muted)]">{t('tpl.table.colCity')}</dt><dd>{selected.city}</dd></div>
      <div><dt class="text-xs text-[var(--ca-text-muted)]">{t('tpl.table.colPlan')}</dt><dd>{planLabel(selected.plan)}</dd></div>
      <div>
        <dt class="text-xs text-[var(--ca-text-muted)]">{t('tpl.common.status')}</dt>
        <dd><Badge variant={STATUS_BADGE[selected.status]}>{statusLabel(selected.status)}</Badge></dd>
      </div>
      <div><dt class="text-xs text-[var(--ca-text-muted)]">{t('tpl.table.colSpent')}</dt><dd class="tabular-nums">{money(selected.spent)}</dd></div>
      <div><dt class="text-xs text-[var(--ca-text-muted)]">{t('tpl.table.colJoined')}</dt><dd>{date(selected.joined)}</dd></div>
    </dl>
  {/if}
  {#snippet footer()}
    <Button variant="outline" onclick={() => (selected = null)}>{t('tpl.common.close')}</Button>
  {/snippet}
</Modal>

<Modal open={adding} title={t('tpl.table.addTitle')} description={t('tpl.table.addBody')} onclose={() => (adding = false)} size="md">
  <form
    id="add-customer"
    class="space-y-4"
    onsubmit={(e) => {
      e.preventDefault();
      saveCustomer();
    }}
  >
    <Input label={t('tpl.table.fieldName')} bind:value={form.name} error={submitted ? errors.name : ''} required autofocus />
    <Input label={t('tpl.table.fieldEmail')} type="email" bind:value={form.email} error={submitted ? errors.email : ''} required />
    <Input label={t('tpl.table.fieldCity')} bind:value={form.city} />
  </form>
  {#snippet footer()}
    <Button variant="outline" onclick={() => (adding = false)}>{t('tpl.common.cancel')}</Button>
    <Button variant="primary" type="submit" form="add-customer">{t('tpl.common.save')}</Button>
  {/snippet}
</Modal>
