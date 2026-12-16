<script lang="ts">
  import { goto } from '$app/navigation';
  import { PageContainer, Button, Badge, Card, Accordion, Avatar, Icon, type IconName } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import { APP_NAME } from '$lib/appInfo';

  const features = $derived<{ icon: IconName; title: string; body: string }[]>([
    { icon: 'lock', title: t('tpl.landing.f1'), body: t('tpl.landing.f1Body') },
    { icon: 'users', title: t('tpl.landing.f2'), body: t('tpl.landing.f2Body') },
    { icon: 'grid', title: t('tpl.landing.f3'), body: t('tpl.landing.f3Body') },
    { icon: 'sparkles', title: t('tpl.landing.f4'), body: t('tpl.landing.f4Body') },
    { icon: 'database', title: t('tpl.landing.f5'), body: t('tpl.landing.f5Body') },
    { icon: 'globe', title: t('tpl.landing.f6'), body: t('tpl.landing.f6Body') }
  ]);

  const tiers = $derived([
    {
      name: t('tpl.landing.tierFree'),
      body: t('tpl.landing.tierFreeBody'),
      price: '$0',
      popular: false,
      items: [t('tpl.landing.tf1'), t('tpl.landing.tf2')]
    },
    {
      name: t('tpl.landing.tierPro'),
      body: t('tpl.landing.tierProBody'),
      price: '$9',
      popular: true,
      items: [t('tpl.landing.tf1'), t('tpl.landing.tf2'), t('tpl.landing.tf3'), t('tpl.landing.tf4')]
    },
    {
      name: t('tpl.landing.tierTeam'),
      body: t('tpl.landing.tierTeamBody'),
      price: '$29',
      popular: false,
      items: [t('tpl.landing.tf1'), t('tpl.landing.tf2'), t('tpl.landing.tf3'), t('tpl.landing.tf5'), t('tpl.landing.tf6')]
    }
  ]);

  // Sample quotes from fictional people: replace with real, consented testimonials.
  const quotes = $derived([
    { text: t('tpl.landing.q1'), name: 'Sari W.', role: 'Product Lead' },
    { text: t('tpl.landing.q2'), name: 'Budi S.', role: 'CTO' },
    { text: t('tpl.landing.q3'), name: 'Maya L.', role: 'Founder' }
  ]);

  const faqs = $derived([
    { id: 'faq1', title: t('tpl.landing.faq1'), content: t('tpl.landing.faq1a') },
    { id: 'faq2', title: t('tpl.landing.faq2'), content: t('tpl.landing.faq2a') },
    { id: 'faq3', title: t('tpl.landing.faq3'), content: t('tpl.landing.faq3a') },
    { id: 'faq4', title: t('tpl.landing.faq4'), content: t('tpl.landing.faq4a') }
  ]);

  const stack = ['Rust', 'Tauri', 'SQLCipher', 'Svelte', 'Tailwind CSS'];
</script>

<PageContainer surface="none" width="wide" class="space-y-20 pb-10">
  <!-- Hero -->
  <section class="mx-auto max-w-3xl pt-6 text-center">
    <Badge variant="brand">{t('tpl.landing.badge')}</Badge>
    <h1 class="mt-5 text-4xl font-bold tracking-tight text-[var(--ca-text-primary)] sm:text-5xl">
      {t('tpl.landing.heroTitle')}
    </h1>
    <p class="mx-auto mt-5 max-w-2xl text-lg text-[var(--ca-text-secondary)]">{t('tpl.landing.heroBody')}</p>
    <div class="mt-8 flex flex-wrap justify-center gap-3">
      <Button variant="primary" size="lg" onclick={() => goto('/form')}>
        {t('tpl.landing.ctaPrimary')} <Icon name="arrow-right" size={16} />
      </Button>
      <Button variant="outline" size="lg" onclick={() => goto('/docs')}>
        <Icon name="book" size={16} /> {t('tpl.landing.ctaSecondary')}
      </Button>
    </div>
    <p class="mt-10 text-xs uppercase tracking-wider text-[var(--ca-text-muted)]">{t('tpl.landing.trusted')}</p>
    <div class="mt-3 flex flex-wrap justify-center gap-x-6 gap-y-2 text-sm font-medium text-[var(--ca-text-secondary)]">
      {#each stack as s (s)}<span>{s}</span>{/each}
    </div>
  </section>

  <!-- Features -->
  <section>
    <div class="mx-auto max-w-2xl text-center">
      <h2 class="text-2xl font-bold text-[var(--ca-text-primary)]">{t('tpl.landing.featuresTitle')}</h2>
      <p class="mt-2 text-[var(--ca-text-secondary)]">{t('tpl.landing.featuresBody')}</p>
    </div>
    <div class="mt-10 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {#each features as f (f.title)}
        <Card>
          <span class="inline-flex h-10 w-10 items-center justify-center rounded-[var(--ca-radius-md)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]">
            <Icon name={f.icon} size={20} />
          </span>
          <h3 class="mt-4 font-semibold text-[var(--ca-text-primary)]">{f.title}</h3>
          <p class="mt-1 text-sm text-[var(--ca-text-secondary)]">{f.body}</p>
        </Card>
      {/each}
    </div>
  </section>

  <!-- Pricing -->
  <section>
    <div class="mx-auto max-w-2xl text-center">
      <h2 class="text-2xl font-bold text-[var(--ca-text-primary)]">{t('tpl.landing.pricingTitle')}</h2>
      <p class="mt-2 text-[var(--ca-text-secondary)]">{t('tpl.landing.pricingBody')}</p>
    </div>
    <div class="mt-10 grid grid-cols-1 gap-4 md:grid-cols-3">
      {#each tiers as tier (tier.name)}
        <Card class="relative flex flex-col {tier.popular ? 'border-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]' : ''}">
          {#if tier.popular}
            <Badge variant="brand" class="absolute -top-3 left-5">{t('tpl.landing.popular')}</Badge>
          {/if}
          <h3 class="font-semibold text-[var(--ca-text-primary)]">{tier.name}</h3>
          <p class="text-sm text-[var(--ca-text-muted)]">{tier.body}</p>
          <p class="mt-5">
            <span class="text-4xl font-bold text-[var(--ca-text-primary)]">{tier.price}</span>
            <span class="text-sm text-[var(--ca-text-muted)]">{t('tpl.landing.perMonth')}</span>
          </p>
          <ul class="mt-6 space-y-2.5 text-sm">
            {#each tier.items as item (item)}
              <li class="flex items-center gap-2 text-[var(--ca-text-secondary)]">
                <Icon name="check" size={15} class="text-[var(--ca-success)]" />{item}
              </li>
            {/each}
          </ul>
          <Button class="mt-8 w-full" variant={tier.popular ? 'primary' : 'outline'}>
            {t('tpl.landing.choose', { tier: tier.name })}
          </Button>
        </Card>
      {/each}
    </div>
  </section>

  <!-- Testimonials -->
  <section>
    <h2 class="text-center text-2xl font-bold text-[var(--ca-text-primary)]">{t('tpl.landing.testimonialsTitle')}</h2>
    <div class="mt-10 grid grid-cols-1 gap-4 md:grid-cols-3">
      {#each quotes as q (q.name)}
        <Card>
          <figure>
            <blockquote class="text-[var(--ca-text-primary)]">“{q.text}”</blockquote>
            <figcaption class="mt-5 flex items-center gap-3">
              <Avatar size="sm" fallback={q.name.slice(0, 1)} />
              <div class="text-sm">
                <p class="font-medium text-[var(--ca-text-primary)]">{q.name}</p>
                <p class="text-[var(--ca-text-muted)]">{q.role}</p>
              </div>
            </figcaption>
          </figure>
        </Card>
      {/each}
    </div>
  </section>

  <!-- FAQ -->
  <section class="mx-auto max-w-3xl">
    <h2 class="text-center text-2xl font-bold text-[var(--ca-text-primary)]">{t('tpl.landing.faqTitle')}</h2>
    <Accordion items={faqs} class="mt-8" />
  </section>

  <!-- CTA -->
  <section>
    <Card class="text-center">
      <div class="py-6">
        <h2 class="text-2xl font-bold text-[var(--ca-text-primary)]">{t('tpl.landing.ctaTitle')}</h2>
        <p class="mt-2 text-[var(--ca-text-secondary)]">{t('tpl.landing.ctaBody')}</p>
        <div class="mt-6 flex justify-center gap-3">
          <Button variant="primary" onclick={() => goto('/form')}>{t('tpl.landing.ctaPrimary')}</Button>
          <Button variant="ghost" onclick={() => goto('/docs')}>{t('tpl.landing.ctaSecondary')}</Button>
        </div>
        <p class="mt-6 text-xs text-[var(--ca-text-muted)]">© {new Date().getFullYear()} {APP_NAME}</p>
      </div>
    </Card>
  </section>
</PageContainer>
