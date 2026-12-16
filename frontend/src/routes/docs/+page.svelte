<script lang="ts">
  import { PageContainer, PageHeader, Card, Button, SearchInput, Badge, Icon } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import { openExternalUrl } from '$lib/utils/url';
  import { REPO_URL } from '$lib/appInfo';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';
  import { GUIDE_SECTIONS, type Guide } from './guides';

  let query = $state('');

  const guideUrl = (g: Guide) => `${REPO_URL}/blob/main/docs/${g.file}`;

  const sections = $derived(
    GUIDE_SECTIONS.map((s) => ({
      ...s,
      guides: s.guides.filter((g) => {
        const q = query.trim().toLowerCase();
        return !q || `${t(`tpl.docs.${g.id}`)} ${t(`tpl.docs.${g.id}x`)} ${g.file}`.toLowerCase().includes(q);
      })
    })).filter((s) => s.guides.length > 0)
  );

  const steps = $derived([t('tpl.docs.step1'), t('tpl.docs.step2'), t('tpl.docs.step3')]);
  // Same commands as docs/05-creating-an-app.md.
  const commands = [
    '# 2',
    'cp docs/examples/app.example.toml ~/my-product.toml',
    '',
    '# 3',
    'cargo run -p caf-xtask -- new-app \\',
    '  --config ~/my-product.toml --out ~/my-product',
    'cd ~/my-product && cargo tauri dev'
  ].join('\n');

  const sectionId = (title: string) => title.replace(/\./g, '-');
</script>

<PageContainer surface="none" width="wide" class="space-y-6">
  <PageHeader
    title={t('tpl.docs.title')}
    subtitle={t('tpl.docs.subtitle')}
    icon={menuIcon('docs')}
    accent={headerAccent}
  >
    {#snippet actions()}
      <Button variant="outline" size="sm" onclick={() => openExternalUrl(`${REPO_URL}/tree/main/docs`)}>
        <Icon name="external-link" size={14} /> {t('tpl.docs.openOnGithub')}
      </Button>
    {/snippet}
  </PageHeader>

  <div class="grid grid-cols-1 gap-6 lg:grid-cols-[220px_1fr]">
    <nav aria-label={t('tpl.docs.onThisPage')} class="hidden lg:block">
      <div class="sticky top-0 space-y-1 text-sm">
        <p class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">{t('tpl.docs.onThisPage')}</p>
        <a href="#quickstart" class="block rounded-[var(--ca-radius-sm)] px-2 py-1.5 text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] hover:text-[var(--ca-text-primary)]">
          {t('tpl.docs.quickstart')}
        </a>
        {#each GUIDE_SECTIONS as s (s.title)}
          <a href="#{sectionId(s.title)}" class="block rounded-[var(--ca-radius-sm)] px-2 py-1.5 text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] hover:text-[var(--ca-text-primary)]">
            {t(s.title)}
          </a>
        {/each}
      </div>
    </nav>

    <div class="min-w-0 space-y-8">
      <Card title={t('tpl.docs.quickstart')} description={t('tpl.docs.quickstartBody')}>
        <div id="quickstart" class="grid gap-6 md:grid-cols-2">
          <ol class="space-y-3">
            {#each steps as s, i (i)}
              <li class="flex gap-3 text-sm">
                <span class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-[var(--ca-brand)] text-xs font-semibold text-[var(--ca-brand-contrast)]">{i + 1}</span>
                <span class="text-[var(--ca-text-primary)]">{s}</span>
              </li>
            {/each}
          </ol>
          <pre class="overflow-x-auto rounded-[var(--ca-radius-md)] border border-[var(--ca-border)] bg-[var(--ca-surface-elevated)] p-4 font-mono text-xs text-[var(--ca-text-primary)]"><code>{commands}</code></pre>
        </div>
      </Card>

      <div class="space-y-2">
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">{t('tpl.docs.allGuides')}</h2>
        <p class="text-sm text-[var(--ca-text-secondary)]">{t('tpl.docs.allGuidesBody')}</p>
        <SearchInput bind:value={query} placeholder={t('tpl.docs.searchPlaceholder')} class="max-w-md pt-2" />
      </div>

      {#if sections.length === 0}
        <p class="text-sm text-[var(--ca-text-muted)]" role="status">{t('tpl.docs.noResults', { q: query })}</p>
      {/if}

      {#each sections as s (s.title)}
        <section id={sectionId(s.title)} class="space-y-3 scroll-mt-4">
          <h3 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">{t(s.title)}</h3>
          <div class="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3">
            {#each s.guides as g (g.id)}
              <button
                type="button"
                class="group rounded-[var(--ca-radius-lg)] border border-[var(--ca-border)] bg-[var(--ca-surface)] p-4 text-left transition-colors hover:border-[var(--ca-border-hover)] focus-visible:outline-2 focus-visible:outline-[var(--ca-brand)]"
                onclick={() => openExternalUrl(guideUrl(g))}
              >
                <div class="flex items-start justify-between gap-2">
                  <span class="inline-flex h-8 w-8 items-center justify-center rounded-[var(--ca-radius-md)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]">
                    <Icon name="book" size={16} />
                  </span>
                  <Icon name="arrow-up-right" size={14} class="text-[var(--ca-text-muted)] group-hover:text-[var(--ca-text-primary)]" />
                </div>
                <p class="mt-3 font-medium text-[var(--ca-text-primary)]">{t(`tpl.docs.${g.id}`)}</p>
                <p class="mt-1 text-sm text-[var(--ca-text-secondary)]">{t(`tpl.docs.${g.id}x`)}</p>
                <Badge variant="outline" size="xs" class="mt-3 font-mono">docs/{g.file}</Badge>
              </button>
            {/each}
          </div>
        </section>
      {/each}

      <Card>
        <div class="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 class="font-semibold text-[var(--ca-text-primary)]">{t('tpl.docs.helpTitle')}</h2>
            <p class="text-sm text-[var(--ca-text-secondary)]">{t('tpl.docs.helpBody')}</p>
          </div>
          <Button variant="outline" onclick={() => openExternalUrl(`${REPO_URL}/issues/new`)}>
            <Icon name="message" size={14} /> {t('tpl.docs.openIssue')}
          </Button>
        </div>
      </Card>
    </div>
  </div>
</PageContainer>
