<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    Badge,
    Button,
    Avatar,
    AvatarGroup,
    SearchInput,
    Tabs,
    EmptyState,
    Icon,
    type IconName
  } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import StateSwitch from '$lib/components/templates/StateSwitch.svelte';
  import StateView from '$lib/components/templates/StateView.svelte';
  import type { ViewState } from '$lib/components/templates/states';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  type Team = 'design' | 'engineering' | 'sales';
  interface Member {
    name: string;
    title: string;
    team: Team;
    online: boolean;
    projects: number;
    skills: string[];
  }

  const members: Member[] = [
    { name: 'Sari Wulandari', title: 'Product Designer', team: 'design', online: true, projects: 12, skills: ['Figma', 'UX'] },
    { name: 'Budi Santoso', title: 'Backend Engineer', team: 'engineering', online: true, projects: 9, skills: ['Rust', 'SQL'] },
    { name: 'Maya Lestari', title: 'Account Executive', team: 'sales', online: false, projects: 21, skills: ['B2B', 'CRM'] },
    { name: 'Andi Pratama', title: 'Frontend Engineer', team: 'engineering', online: true, projects: 14, skills: ['Svelte', 'CSS'] },
    { name: 'Rina Kusuma', title: 'Brand Designer', team: 'design', online: false, projects: 7, skills: ['Brand', 'Motion'] },
    { name: 'Dimas Saputra', title: 'Mobile Engineer', team: 'engineering', online: false, projects: 6, skills: ['Android', 'Kotlin'] },
    { name: 'Lina Hidayat', title: 'Sales Manager', team: 'sales', online: true, projects: 18, skills: ['Pipeline', 'Coaching'] },
    { name: 'Agus Rahman', title: 'Platform Engineer', team: 'engineering', online: true, projects: 11, skills: ['Linux', 'CI'] }
  ];

  let viewState = $state<ViewState>('data');
  let query = $state('');
  let team = $state('all');

  const tabs = $derived([
    { id: 'all', label: t('tpl.cards.tabAll'), badge: members.length },
    { id: 'design', label: t('tpl.cards.tabDesign') },
    { id: 'engineering', label: t('tpl.cards.tabEngineering') },
    { id: 'sales', label: t('tpl.cards.tabSales') }
  ]);

  const visible = $derived(
    members.filter(
      (m) =>
        (team === 'all' || m.team === team) &&
        (!query.trim() || `${m.name} ${m.title}`.toLowerCase().includes(query.trim().toLowerCase()))
    )
  );

  const initials = (name: string) =>
    name
      .split(' ')
      .map((p) => p[0])
      .join('')
      .slice(0, 2);

  const features = $derived<{ icon: IconName; title: string; body: string }[]>([
    { icon: 'shield', title: t('tpl.cards.featSecure'), body: t('tpl.cards.featSecureBody') },
    { icon: 'zap', title: t('tpl.cards.featFast'), body: t('tpl.cards.featFastBody') },
    { icon: 'layers', title: t('tpl.cards.featExtend'), body: t('tpl.cards.featExtendBody') }
  ]);
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  <PageHeader
    title={t('tpl.cards.title')}
    subtitle={t('tpl.cards.subtitle')}
    icon={menuIcon('cards')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  >
    {#snippet actions()}
      <StateSwitch bind:value={viewState} />
    {/snippet}
  </PageHeader>

  <section class="grid grid-cols-1 gap-4 md:grid-cols-3" aria-label={t('tpl.cards.featuresTitle')}>
    {#each features as f (f.title)}
      <Card>
        <span class="inline-flex h-10 w-10 items-center justify-center rounded-[var(--ca-radius-md)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]">
          <Icon name={f.icon} size={20} />
        </span>
        <h3 class="mt-4 text-sm font-semibold text-[var(--ca-text-primary)]">{f.title}</h3>
        <p class="mt-1 text-sm text-[var(--ca-text-secondary)]">{f.body}</p>
      </Card>
    {/each}
  </section>

  <div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
    <Tabs items={tabs} bind:value={team} variant="pills" size="sm" />
    <SearchInput bind:value={query} placeholder={t('tpl.cards.searchPlaceholder')} class="md:w-72" />
  </div>

  <StateView
    state={viewState}
    rows={3}
    emptyTitle={t('tpl.cards.emptyTitle')}
    emptyBody={t('tpl.cards.emptyBody')}
    onretry={() => (viewState = 'data')}
  >
    {#if visible.length === 0}
      <EmptyState icon="search" title={t('tpl.cards.emptyTitle')} description={t('tpl.cards.emptyBody')} />
    {:else}
      <section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {#each visible as m (m.name)}
          <Card class="flex flex-col">
            <div class="flex items-start justify-between">
              <Avatar size="lg" fallback={initials(m.name)} />
              <Badge variant={m.online ? 'success' : 'neutral'} size="xs">
                {m.online ? t('tpl.cards.online') : t('tpl.cards.away')}
              </Badge>
            </div>
            <h3 class="mt-4 font-semibold text-[var(--ca-text-primary)]">{m.name}</h3>
            <p class="text-sm text-[var(--ca-text-secondary)]">{m.title}</p>
            <div class="mt-3 flex flex-wrap gap-1.5">
              {#each m.skills as skill (skill)}
                <Badge variant="outline" size="xs">{skill}</Badge>
              {/each}
            </div>
            <p class="mt-3 flex items-center gap-1.5 text-xs text-[var(--ca-text-muted)]">
              <Icon name="folder" size={13} />
              {t('tpl.cards.projects', { count: m.projects })}
            </p>
            <div class="mt-auto grid grid-cols-2 gap-2 pt-5">
              <Button variant="outline" size="sm"><Icon name="message" size={14} /> {t('tpl.cards.message')}</Button>
              <Button variant="secondary" size="sm">{t('tpl.cards.profile')}</Button>
            </div>
          </Card>
        {/each}
      </section>
      <div class="flex items-center gap-3 text-xs text-[var(--ca-text-muted)]">
        <AvatarGroup size="sm" count={visible.length} max={5}>
          {#each visible.slice(0, 5) as m (m.name)}
            <Avatar size="sm" fallback={initials(m.name)} alt={m.name} />
          {/each}
        </AvatarGroup>
        <span>{visible.length} / {members.length}</span>
      </div>
    {/if}
  </StateView>
</PageContainer>
