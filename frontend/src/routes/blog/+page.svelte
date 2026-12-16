<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    Badge,
    Button,
    Avatar,
    SearchInput,
    Tabs,
    Breadcrumb,
    Input,
    EmptyState,
    Icon
  } from '@cecepazhar/caui';
  import { t, intlLocale } from '$lib/i18n/index.svelte';
  import StateSwitch from '$lib/components/templates/StateSwitch.svelte';
  import StateView from '$lib/components/templates/StateView.svelte';
  import type { ViewState } from '$lib/components/templates/states';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  type Category = 'guides' | 'product' | 'security';
  interface Post {
    id: string;
    category: Category;
    author: string;
    date: Date;
    minutes: number;
  }

  const posts: Post[] = [
    { id: 'p1', category: 'guides', author: 'Sari Wulandari', date: new Date(2026, 11, 12), minutes: 6 },
    { id: 'p2', category: 'security', author: 'Budi Santoso', date: new Date(2026, 11, 8), minutes: 9 },
    { id: 'p3', category: 'guides', author: 'Andi Pratama', date: new Date(2026, 11, 2), minutes: 7 },
    { id: 'p4', category: 'product', author: 'Maya Lestari', date: new Date(2026, 10, 27), minutes: 4 },
    { id: 'p5', category: 'security', author: 'Agus Rahman', date: new Date(2026, 10, 19), minutes: 8 },
    { id: 'p6', category: 'guides', author: 'Rina Kusuma', date: new Date(2026, 10, 11), minutes: 5 }
  ];

  const CAT_KEY: Record<Category, string> = {
    guides: 'tpl.blog.catGuides',
    product: 'tpl.blog.catProduct',
    security: 'tpl.blog.catSecurity'
  };
  const CAT_BADGE: Record<Category, 'info' | 'brand' | 'success'> = { guides: 'info', product: 'brand', security: 'success' };

  let viewState = $state<ViewState>('data');
  let query = $state('');
  let category = $state('all');
  let reading = $state<Post | null>(null);
  let email = $state('');
  let subscribed = $state(false);

  const title = (p: Post) => t(`tpl.blog.${p.id}`);
  const excerpt = (p: Post) => t(`tpl.blog.${p.id}x`);
  const date = (d: Date) => new Intl.DateTimeFormat(intlLocale(), { dateStyle: 'long' }).format(d);
  const initials = (n: string) => n.split(' ').map((p) => p[0]).join('').slice(0, 2);

  const tabs = $derived([
    { id: 'all', label: t('tpl.blog.catAll') },
    { id: 'guides', label: t('tpl.blog.catGuides') },
    { id: 'product', label: t('tpl.blog.catProduct') },
    { id: 'security', label: t('tpl.blog.catSecurity') }
  ]);

  const visible = $derived(
    posts.filter((p) => {
      const q = query.trim().toLowerCase();
      return (
        (category === 'all' || p.category === category) &&
        (!q || `${title(p)} ${excerpt(p)}`.toLowerCase().includes(q))
      );
    })
  );
  const featured = $derived(visible[0]);
  const rest = $derived(visible.slice(1));

  function subscribe(e: SubmitEvent) {
    e.preventDefault();
    if (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) subscribed = true;
  }
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  {#if reading}
    <article class="mx-auto max-w-3xl space-y-6">
      <Breadcrumb items={[{ label: t('tpl.blog.title'), href: '/blog' }, { label: t(CAT_KEY[reading.category]) }]} />
      <Badge variant={CAT_BADGE[reading.category]}>{t(CAT_KEY[reading.category])}</Badge>
      <h1 class="text-3xl font-bold tracking-tight text-[var(--ca-text-primary)]">{title(reading)}</h1>
      <div class="flex items-center gap-3 text-sm text-[var(--ca-text-muted)]">
        <Avatar size="sm" fallback={initials(reading.author)} />
        <span class="text-[var(--ca-text-primary)]">{reading.author}</span>
        <span>·</span>
        <span>{date(reading.date)}</span>
        <span>·</span>
        <span>{t('tpl.blog.minRead', { count: reading.minutes })}</span>
      </div>
      <div class="space-y-4 text-[var(--ca-text-secondary)] leading-relaxed">
        <p class="text-lg text-[var(--ca-text-primary)]">{excerpt(reading)}</p>
        <p>{t('tpl.blog.body1')}</p>
        <p>{t('tpl.blog.body2')}</p>
      </div>
      <Button variant="outline" onclick={() => (reading = null)}>
        <Icon name="chevron-left" size={14} /> {t('tpl.blog.back')}
      </Button>
    </article>
  {:else}
    <PageHeader
      title={t('tpl.blog.title')}
      subtitle={t('tpl.blog.subtitle')}
      icon={menuIcon('blog')}
      accent={headerAccent}
      badge={t('tpl.common.demoData')}
    >
      {#snippet actions()}
        <StateSwitch bind:value={viewState} />
      {/snippet}
    </PageHeader>

    <div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
      <Tabs items={tabs} bind:value={category} variant="pills" size="sm" />
      <SearchInput bind:value={query} placeholder={t('tpl.blog.searchPlaceholder')} class="md:w-72" />
    </div>

    <StateView
      state={viewState}
      rows={5}
      emptyTitle={t('tpl.blog.emptyTitle')}
      emptyBody={t('tpl.blog.emptyBody')}
      onretry={() => (viewState = 'data')}
    >
      {#if !featured}
        <EmptyState icon="search" title={t('tpl.blog.emptyTitle')} description={t('tpl.blog.emptyBody')} />
      {:else}
        <Card>
          <div class="grid gap-6 md:grid-cols-5">
            <div
              class="flex aspect-video items-center justify-center rounded-[var(--ca-radius-lg)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] md:col-span-2"
              aria-hidden="true"
            >
              <Icon name="file-text" size={48} />
            </div>
            <div class="flex flex-col md:col-span-3">
              <div class="flex items-center gap-2">
                <Badge variant="brand" size="xs">{t('tpl.blog.featured')}</Badge>
                <Badge variant={CAT_BADGE[featured.category]} size="xs">{t(CAT_KEY[featured.category])}</Badge>
              </div>
              <h2 class="mt-3 text-2xl font-bold text-[var(--ca-text-primary)]">{title(featured)}</h2>
              <p class="mt-2 text-[var(--ca-text-secondary)]">{excerpt(featured)}</p>
              <p class="mt-4 text-xs text-[var(--ca-text-muted)]">
                {featured.author} · {date(featured.date)} · {t('tpl.blog.minRead', { count: featured.minutes })}
              </p>
              <div class="mt-auto pt-5">
                <Button variant="primary" size="sm" onclick={() => (reading = featured)}>
                  {t('tpl.blog.readMore')} <Icon name="arrow-right" size={14} />
                </Button>
              </div>
            </div>
          </div>
        </Card>

        <section class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {#each rest as p (p.id)}
            <Card class="flex flex-col">
              <Badge variant={CAT_BADGE[p.category]} size="xs" class="self-start">{t(CAT_KEY[p.category])}</Badge>
              <h3 class="mt-3 font-semibold text-[var(--ca-text-primary)]">{title(p)}</h3>
              <p class="mt-1 text-sm text-[var(--ca-text-secondary)]">{excerpt(p)}</p>
              <div class="mt-auto flex items-center justify-between pt-5">
                <span class="text-xs text-[var(--ca-text-muted)]">{date(p.date)} · {t('tpl.blog.minRead', { count: p.minutes })}</span>
                <Button variant="ghost" size="sm" onclick={() => (reading = p)}>{t('tpl.blog.readMore')}</Button>
              </div>
            </Card>
          {/each}
        </section>
      {/if}
    </StateView>

    <Card>
      <div class="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
        <div>
          <h2 class="font-semibold text-[var(--ca-text-primary)]">{t('tpl.blog.subscribeTitle')}</h2>
          <p class="text-sm text-[var(--ca-text-secondary)]">{t('tpl.blog.subscribeBody')}</p>
        </div>
        {#if subscribed}
          <p class="flex items-center gap-2 text-sm text-[var(--ca-success)]" role="status">
            <Icon name="check-circle" size={16} /> {t('tpl.blog.subscribed')}
          </p>
        {:else}
          <form class="flex gap-2" onsubmit={subscribe}>
            <Input type="email" bind:value={email} placeholder={t('tpl.blog.emailPlaceholder')} ariaLabel={t('tpl.blog.emailPlaceholder')} required />
            <Button variant="primary" type="submit">{t('tpl.blog.subscribe')}</Button>
          </form>
        {/if}
      </div>
    </Card>
  {/if}
</PageContainer>
