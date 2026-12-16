<script lang="ts">
  import {
    PageContainer,
    PageHeader,
    Card,
    Button,
    Input,
    Select,
    Textarea,
    Switch,
    RadioGroup,
    Slider,
    Stepper,
    Alert,
    Icon
  } from '@cecepazhar/caui';
  import { t } from '$lib/i18n/index.svelte';
  import { menuIcon, headerAccent } from '$lib/components/templates/page';

  type StepId = 'profile' | 'prefs' | 'review';
  const ORDER: StepId[] = ['profile', 'prefs', 'review'];

  let step = $state<StepId>('profile');
  let done = $state(false);
  let tried = $state<Record<StepId, boolean>>({ profile: false, prefs: false, review: false });

  const blank = () => ({
    name: '',
    email: '',
    company: '',
    role: '',
    teamSize: 5,
    plan: 'monthly',
    notifications: true,
    newsletter: false,
    notes: ''
  });
  let data = $state(blank());

  const errors = $derived({
    name: data.name.trim().length < 3 ? t('tpl.form.errName') : '',
    email: /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(data.email) ? '' : t('tpl.form.errEmail'),
    role: data.role ? '' : t('tpl.form.errRole')
  });
  const stepValid = $derived<Record<StepId, boolean>>({
    profile: !errors.name && !errors.email,
    prefs: !errors.role,
    review: true
  });

  const index = $derived(ORDER.indexOf(step));
  const steps = $derived(
    ORDER.map((id, i) => ({
      id,
      label: t(id === 'profile' ? 'tpl.form.stepProfile' : id === 'prefs' ? 'tpl.form.stepPrefs' : 'tpl.form.stepReview'),
      description: t(
        id === 'profile' ? 'tpl.form.stepProfileHint' : id === 'prefs' ? 'tpl.form.stepPrefsHint' : 'tpl.form.stepReviewHint'
      ),
      status: (i < index ? 'complete' : i === index ? 'current' : 'upcoming') as 'complete' | 'current' | 'upcoming'
    }))
  );

  const roleOptions = $derived([
    { value: 'owner', label: t('tpl.form.roleOwner') },
    { value: 'manager', label: t('tpl.form.roleManager') },
    { value: 'staff', label: t('tpl.form.roleStaff') }
  ]);
  const planOptions = $derived([
    { value: 'monthly', label: t('tpl.form.planMonthly') },
    { value: 'yearly', label: t('tpl.form.planYearly') }
  ]);

  function next() {
    tried[step] = true;
    if (!stepValid[step]) return;
    step = ORDER[index + 1];
  }

  function back() {
    step = ORDER[Math.max(0, index - 1)];
  }

  function goTo(id: string) {
    const target = ORDER.indexOf(id as StepId);
    // Only completed steps can be revisited; going forward must pass validation.
    if (target < index) step = id as StepId;
  }

  function submit() {
    done = true;
  }

  function reset() {
    data = blank();
    tried = { profile: false, prefs: false, review: false };
    step = 'profile';
    done = false;
  }

  const show = (id: StepId, msg: string) => (tried[id] ? msg : '');
  const roleLabel = $derived(roleOptions.find((o) => o.value === data.role)?.label ?? '—');
  const planLabel = $derived(planOptions.find((o) => o.value === data.plan)?.label ?? '—');
</script>

<PageContainer surface="none" width="normal" class="space-y-6">
  <PageHeader
    title={t('tpl.form.title')}
    subtitle={t('tpl.form.subtitle')}
    icon={menuIcon('form')}
    accent={headerAccent}
    badge={t('tpl.common.demoData')}
  />

  {#if done}
    <Card>
      <div class="flex flex-col items-center gap-3 py-8 text-center">
        <span class="inline-flex h-12 w-12 items-center justify-center rounded-full bg-[var(--ca-success)]/10 text-[var(--ca-success)]">
          <Icon name="check-circle" size={24} />
        </span>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">{t('tpl.form.successTitle')}</h2>
        <p class="max-w-md text-sm text-[var(--ca-text-secondary)]">{t('tpl.form.successBody')}</p>
        <Button variant="outline" onclick={reset}>{t('tpl.form.startOver')}</Button>
      </div>
    </Card>
  {:else}
    <Card>
      <Stepper {steps} current={step} onstepclick={goTo} class="mb-8" />

      <form
        class="space-y-5"
        novalidate
        onsubmit={(e) => {
          e.preventDefault();
          if (step === 'review') submit();
          else next();
        }}
      >
        {#if step === 'profile'}
          <div class="grid grid-cols-1 gap-5 md:grid-cols-2">
            <Input
              id="f-name"
              label={t('tpl.form.name')}
              placeholder={t('tpl.form.namePlaceholder')}
              bind:value={data.name}
              error={show('profile', errors.name)}
              required
            />
            <Input
              id="f-email"
              type="email"
              label={t('tpl.form.email')}
              placeholder={t('tpl.form.emailPlaceholder')}
              bind:value={data.email}
              error={show('profile', errors.email)}
              required
            />
          </div>
          <Input id="f-company" label={t('tpl.form.company')} placeholder={t('tpl.form.companyPlaceholder')} bind:value={data.company} />
        {:else if step === 'prefs'}
          <div class="grid grid-cols-1 gap-5 md:grid-cols-2">
            <Select
              id="f-role"
              label={t('tpl.form.role')}
              options={roleOptions}
              placeholder={t('tpl.form.rolePlaceholder')}
              bind:value={data.role}
              error={show('prefs', errors.role)}
            />
            <div>
              <p class="mb-2 text-sm font-medium text-[var(--ca-text-primary)]">
                {t('tpl.form.teamSize')}: <span class="tabular-nums">{data.teamSize}</span>
              </p>
              <Slider min={1} max={50} bind:value={data.teamSize} ariaLabel={t('tpl.form.teamSize')} />
            </div>
          </div>
          <RadioGroup label={t('tpl.form.plan')} options={planOptions} bind:value={data.plan} name="plan" orientation="horizontal" />
          <div class="space-y-4 rounded-[var(--ca-radius-lg)] border border-[var(--ca-border)] p-4">
            <Switch bind:checked={data.notifications} label={t('tpl.form.notifications')} description={t('tpl.form.notificationsHint')} />
            <Switch bind:checked={data.newsletter} label={t('tpl.form.newsletter')} description={t('tpl.form.newsletterHint')} />
          </div>
          <Textarea id="f-notes" label={t('tpl.form.notes')} placeholder={t('tpl.form.notesPlaceholder')} rows={3} bind:value={data.notes} />
        {:else}
          <Alert variant="info" title={t('tpl.form.reviewTitle')} />
          <dl class="divide-y divide-[var(--ca-border)] rounded-[var(--ca-radius-lg)] border border-[var(--ca-border)]">
            {#each [
              [t('tpl.form.name'), data.name, 'profile'],
              [t('tpl.form.email'), data.email, 'profile'],
              [t('tpl.form.company'), data.company || '—', 'profile'],
              [t('tpl.form.role'), roleLabel, 'prefs'],
              [t('tpl.form.teamSize'), String(data.teamSize), 'prefs'],
              [t('tpl.form.plan'), planLabel, 'prefs'],
              [t('tpl.form.notifications'), data.notifications ? t('tpl.form.yes') : t('tpl.form.no'), 'prefs'],
              [t('tpl.form.newsletter'), data.newsletter ? t('tpl.form.yes') : t('tpl.form.no'), 'prefs']
            ] as [label, value, owner] (label)}
              <div class="flex items-center justify-between gap-4 px-4 py-3 text-sm">
                <dt class="text-[var(--ca-text-muted)]">{label}</dt>
                <dd class="flex items-center gap-3 text-right text-[var(--ca-text-primary)]">
                  {value}
                  <Button variant="ghost" size="sm" type="button" onclick={() => (step = owner as StepId)}>
                    {t('tpl.form.edit')}
                  </Button>
                </dd>
              </div>
            {/each}
          </dl>
        {/if}

        <div class="flex items-center justify-between border-t border-[var(--ca-border)] pt-5">
          <Button variant="ghost" type="button" onclick={back} disabled={index === 0}>
            <Icon name="chevron-left" size={14} /> {t('tpl.form.back')}
          </Button>
          <Button variant="primary" type="submit">
            {step === 'review' ? t('tpl.form.submit') : t('tpl.form.next')}
            {#if step !== 'review'}<Icon name="chevron-right" size={14} />{/if}
          </Button>
        </div>
      </form>
    </Card>
  {/if}
</PageContainer>
