<script lang="ts">
  import { onMount } from 'svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import AiNavTabs from '$lib/components/AiNavTabs.svelte';
  import { showToast, confirmModal } from '$lib/stores/uiNotifications.svelte';
  import { errorText } from '$lib/errors';
  import {
    type SystemPersona,
    aiGetPersonas,
    aiSavePersona,
    aiDeletePersona
  } from '$lib/api/aiRouting';

  const CARD = 'bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-lg p-6 shadow-sm dark:shadow-none text-[var(--ca-text-primary)]';
  const SUBCARD = 'border border-[var(--ca-border)] rounded-lg p-5 bg-[var(--ca-surface-elevated)]';
  const MUTED = 'text-[var(--ca-text-muted)]';
  const INPUT = 'w-full px-3 py-2 text-sm rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface)] text-[var(--ca-text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--ca-brand)]';
  const TEXTAREA = 'w-full px-3 py-2 text-sm font-mono rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface)] text-[var(--ca-text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--ca-brand)]';
  const LABEL = 'block text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-secondary)] mb-1';

  let personas = $state<SystemPersona[]>([]);
  let loading = $state(true);

  // Modal / Form state
  let showModal = $state(false);
  let editingId = $state<string | null>(null);
  let formTitle = $state('');
  let formDesc = $state('');
  let formPrompt = $state('');
  let formRules = $state<string[]>([]);
  let newRuleInput = $state('');
  let formEnvConstraints = $state('');
  let formIsDefault = $state(false);
  let saving = $state(false);

  async function loadData() {
    loading = true;
    try {
      personas = await aiGetPersonas();
    } catch (err) {
      showToast('Failed to load personas: ' + errorText(err), 'error');
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    loadData();
  });

  function openAddPersona() {
    editingId = null;
    formTitle = '';
    formDesc = '';
    formPrompt = 'You are a helpful, precise assistant.';
    formRules = [
      'Be concise, direct, and terminal-first.',
      'Always provide copy-pasteable bash/zsh commands.',
      'Never output dangerous destructive commands (e.g. rm -rf /) without explicit warning.'
    ];
    newRuleInput = '';
    formEnvConstraints = 'Host: Linux x86_64\nShell: bash/zsh';
    formIsDefault = personas.length === 0;
    showModal = true;
  }

  function openEditPersona(p: SystemPersona) {
    editingId = p.id;
    formTitle = p.title;
    formDesc = p.description ?? '';
    formPrompt = p.system_prompt;
    formRules = [...p.custom_rules];
    newRuleInput = '';
    formEnvConstraints = p.environment_constraints ?? '';
    formIsDefault = p.is_global_default;
    showModal = true;
  }

  function addRule() {
    if (newRuleInput.trim()) {
      formRules = [...formRules, newRuleInput.trim()];
      newRuleInput = '';
    }
  }

  function removeRule(index: number) {
    formRules = formRules.filter((_, i) => i !== index);
  }

  async function handleSavePersona() {
    if (!formTitle.trim() || !formPrompt.trim()) {
      showToast('Title and System Prompt are required.', 'error');
      return;
    }
    saving = true;
    try {
      const persona: SystemPersona = {
        id: editingId ?? `persona-${Date.now()}`,
        title: formTitle.trim(),
        description: formDesc.trim() ? formDesc.trim() : null,
        system_prompt: formPrompt.trim(),
        custom_rules: formRules,
        environment_constraints: formEnvConstraints.trim() ? formEnvConstraints.trim() : null,
        is_global_default: formIsDefault
      };
      await aiSavePersona(persona);
      showToast('Persona saved successfully.', 'success');
      showModal = false;
      await loadData();
    } catch (err) {
      showToast('Failed to save persona: ' + errorText(err), 'error');
    } finally {
      saving = false;
    }
  }

  async function handleDeletePersona(p: SystemPersona) {
    if (p.is_global_default && personas.length > 1) {
      showToast('Cannot delete the global default persona. Set another as default first.', 'error');
      return;
    }
    const confirmed = await confirmModal(`Delete persona "${p.title}"?`);
    if (!confirmed) return;
    try {
      await aiDeletePersona(p.id);
      showToast(`Persona "${p.title}" deleted.`, 'success');
      await loadData();
    } catch (err) {
      showToast('Failed to delete persona: ' + errorText(err), 'error');
    }
  }

  async function handleSetDefault(p: SystemPersona) {
    try {
      const updated = { ...p, is_global_default: true };
      await aiSavePersona(updated);
      showToast(`"${p.title}" is now the global default persona.`, 'success');
      await loadData();
    } catch (err) {
      showToast('Failed to set default persona: ' + errorText(err), 'error');
    }
  }
</script>

<div class="max-w-6xl mx-auto space-y-6">
  <PageHeader
    icon="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"
    accent="indigo"
    title="System Personas & Prompt Engineering"
    badge="Custom Context Engine"
    subtitle="Configure role definitions, safety constraints, and automated environment rule injection."
  />

  <AiNavTabs active="personas" />

  {#if loading}
    <div class="{CARD} flex items-center justify-center py-12 text-sm {MUTED}">
      <svg class="w-5 h-5 animate-spin mr-3 text-[var(--ca-brand)]" fill="none" viewBox="0 0 24 24">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
      </svg>
      Loading Personas...
    </div>
  {:else}
    <div class="{CARD} space-y-4">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h2 class="text-base font-semibold text-[var(--ca-text-primary)]">Active System Personas</h2>
          <p class="{MUTED} text-xs mt-0.5">
            Stage 1 of Prompt Assembly. Personas define LLM tone, safety guardrails, and role expectations.
          </p>
        </div>
        <button
          onclick={openAddPersona}
          class="px-3.5 py-1.5 text-xs font-semibold rounded-md bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] shadow-sm transition-colors flex items-center gap-1.5 self-start sm:self-auto"
        >
          <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
          </svg>
          New Persona
        </button>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        {#each personas as p (p.id)}
          <div class="{SUBCARD} flex flex-col justify-between space-y-4">
            <div class="space-y-3">
              <div class="flex items-start justify-between gap-2">
                <div>
                  <h3 class="text-sm font-semibold text-[var(--ca-text-primary)] flex items-center gap-2">
                    {p.title}
                    {#if p.is_global_default}
                      <span class="px-2 py-0.5 text-[10px] font-bold rounded bg-[var(--ca-success)]/10 text-[var(--ca-success)] border border-[var(--ca-success)]/20">
                        GLOBAL DEFAULT
                      </span>
                    {/if}
                  </h3>
                  {#if p.description}
                    <p class="{MUTED} text-xs mt-0.5">{p.description}</p>
                  {/if}
                </div>
              </div>

              <!-- System prompt preview -->
              <div class="space-y-1">
                <span class="text-[10px] font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
                  Base System Prompt
                </span>
                <p class="text-xs font-mono bg-[var(--ca-surface)] p-2.5 rounded border border-[var(--ca-border)] line-clamp-3 text-[var(--ca-text-primary)]">
                  {p.system_prompt}
                </p>
              </div>

              <!-- Rules preview -->
              {#if p.custom_rules && p.custom_rules.length > 0}
                <div class="space-y-1">
                  <span class="text-[10px] font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
                    Rules ({p.custom_rules.length})
                  </span>
                  <ul class="text-xs space-y-1">
                    {#each p.custom_rules as rule}
                      <li class="flex items-start gap-1.5 text-[var(--ca-text-secondary)]">
                        <span class="text-[var(--ca-brand)] font-bold">•</span>
                        <span>{rule}</span>
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            </div>

            <div class="flex items-center justify-between pt-3 border-t border-[var(--ca-border)] text-xs">
              <div class="flex gap-2">
                <button
                  onclick={() => openEditPersona(p)}
                  class="text-[var(--ca-brand)] hover:underline font-medium"
                >
                  Edit
                </button>
                {#if !p.is_global_default}
                  <button
                    onclick={() => handleSetDefault(p)}
                    class="text-[var(--ca-success)] hover:underline font-medium"
                  >
                    Set as Default
                  </button>
                {/if}
              </div>
              {#if !p.is_global_default}
                <button
                  onclick={() => handleDeletePersona(p)}
                  class="text-[var(--ca-danger)] hover:underline font-medium"
                >
                  Delete
                </button>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<!-- Modal: Add / Edit Persona -->
{#if showModal}
  <div class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-xs">
    <div class="bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-lg p-6 max-w-xl w-full max-h-[90vh] overflow-y-auto shadow-xl space-y-4 text-[var(--ca-text-primary)]">
      <div class="flex items-center justify-between">
        <h3 class="text-base font-semibold">
          {editingId ? 'Edit Persona' : 'Create New System Persona'}
        </h3>
        <button
          onclick={() => (showModal = false)}
          class="text-[var(--ca-text-muted)] hover:text-[var(--ca-text-secondary)] text-lg font-bold"
        >
          &times;
        </button>
      </div>

      <div class="space-y-4 text-xs">
        <div>
          <label class={LABEL}>Persona Title</label>
          <input type="text" bind:value={formTitle} placeholder="e.g. SRE Incident Commander" class={INPUT} />
        </div>

        <div>
          <label class={LABEL}>Description (Optional)</label>
          <input type="text" bind:value={formDesc} placeholder="Short summary of this persona" class={INPUT} />
        </div>

        <div>
          <label class={LABEL}>System Instruction Prompt</label>
          <textarea rows="4" bind:value={formPrompt} class={TEXTAREA} placeholder="Instruction given to the model..."></textarea>
        </div>

        <div>
          <label class={LABEL}>Custom Guardrail Rules</label>
          <div class="space-y-2 mb-2">
            {#each formRules as rule, i}
              <div class="flex items-center gap-2 bg-[var(--ca-surface-elevated)] px-2 py-1.5 rounded">
                <span class="flex-1 text-[var(--ca-text-primary)]">{rule}</span>
                <button
                  type="button"
                  onclick={() => removeRule(i)}
                  class="text-[var(--ca-danger)] hover:text-[var(--ca-danger)] font-bold"
                >
                  &times;
                </button>
              </div>
            {/each}
          </div>
          <div class="flex gap-2">
            <input
              type="text"
              bind:value={newRuleInput}
              placeholder="e.g. Always include curl verbose flag (-v)"
              class={INPUT}
              onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addRule(); } }}
            />
            <button
              type="button"
              onclick={addRule}
              class="px-3 py-1 bg-[var(--ca-surface-subtle)] hover:bg-[var(--ca-surface-subtle)] font-semibold rounded"
            >
              Add
            </button>
          </div>
        </div>

        <div>
          <label class={LABEL}>Default Environment Constraints</label>
          <textarea rows="2" bind:value={formEnvConstraints} class={TEXTAREA} placeholder="Host OS, Shell syntax constraints..."></textarea>
        </div>

        <div class="flex items-center gap-2 pt-1">
          <input
            type="checkbox"
            id="persona-default"
            bind:checked={formIsDefault}
            class="rounded border-[var(--ca-border)] text-[var(--ca-brand)] focus:ring-[var(--ca-brand)]"
          />
          <label for="persona-default" class="text-xs text-[var(--ca-text-secondary)] font-medium">
            Make this persona the Global Default
          </label>
        </div>
      </div>

      <div class="flex justify-end gap-3 pt-3 border-t border-[var(--ca-border)]">
        <button
          onclick={() => (showModal = false)}
          class="px-4 py-2 text-xs font-medium rounded-md border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
        >
          Cancel
        </button>
        <button
          onclick={handleSavePersona}
          disabled={saving}
          class="px-4 py-2 text-xs font-semibold rounded-md bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-50 text-[var(--ca-brand-contrast)] transition-colors"
        >
          {saving ? 'Saving...' : 'Save Persona'}
        </button>
      </div>
    </div>
  </div>
{/if}
