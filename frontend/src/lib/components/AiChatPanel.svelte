<script lang="ts">
  import { t } from '$lib/i18n/index.svelte';
  import { aiChat, type AiChatMessage, type AiPlanStep } from '$lib/api/ai';
  import { getProfile, saveProfile } from '$lib/stores/profile.svelte';
  import { showToast } from '$lib/stores/uiNotifications.svelte';
  import { errorText } from '$lib/errors';
  import { goto } from '$app/navigation';

  let { onClose }: { onClose: () => void } = $props();

  interface StepRun {
    status: 'pending' | 'running' | 'ok' | 'failed';
    output: string;
  }

  let isMinimized = $state(false);
  let isFullHeight = $state(false);
  let showConfirmClear = $state(false);
  let aiDisabledWarning = $state(false);

  const initialGreeting = 'Halo! Saya asisten AI CAFramework. Ada yang bisa saya bantu dengan aplikasi, navigasi, atau konfigurasi data Anda?';

  let messages = $state<AiChatMessage[]>([
    {
      role: 'assistant',
      content: initialGreeting
    }
  ]);
  let draft = $state('');
  let isSending = $state(false);
  let errorMsg = $state('');

  let proposedSteps = $state<AiPlanStep[]>([]);
  let acceptedSteps = $state<boolean[]>([]);
  let runs = $state<StepRun[]>([]);
  let isExecuting = $state(false);

  let scroller: HTMLDivElement | undefined = $state();

  function scrollToBottom() {
    requestAnimationFrame(() => {
      if (scroller) scroller.scrollTop = scroller.scrollHeight;
    });
  }

  function cleanMessageContent(content: string): string {
    return content.replace(/\n?\[Active UI Context:[^\]]*\]/g, '').trim();
  }

  async function send() {
    const text = draft.trim();
    if (!text || isSending) return;

    errorMsg = '';
    aiDisabledWarning = false;
    draft = '';
    messages = [...messages, { role: 'user', content: text }];
    isSending = true;
    scrollToBottom();

    try {
      const reply = await aiChat(messages);
      messages = [...messages, { role: 'assistant', content: reply.reply }];

      if (reply.ready && reply.steps && reply.steps.length > 0) {
        proposedSteps = reply.steps;
        acceptedSteps = reply.steps.map(() => true);
        runs = reply.steps.map(() => ({ status: 'pending', output: '' }));
      } else {
        proposedSteps = [];
      }
    } catch (err) {
      const errStr = errorText(err);
      if (errStr.includes('disabled') || errStr.includes('AiMode::Off') || errStr.includes('AI module is disabled')) {
        aiDisabledWarning = true;
        messages = [
          ...messages,
          {
            role: 'assistant',
            content: '⚠️ Modul AI saat ini berstatus nonaktif. Silakan pilih penyedia AI (OpenAI / Ollama / Custom API) di menu Pengaturan.'
          }
        ];
      } else {
        errorMsg = errStr;
        messages = [
          ...messages,
          {
            role: 'assistant',
            content: `Maaf, terjadi kendala: ${errStr}`
          }
        ];
      }
    } finally {
      isSending = false;
      scrollToBottom();
    }
  }

  function confirmClearChat() {
    messages = [
      {
        role: 'assistant',
        content: initialGreeting
      }
    ];
    proposedSteps = [];
    acceptedSteps = [];
    runs = [];
    showConfirmClear = false;
    aiDisabledWarning = false;
    showToast('Riwayat percakapan berhasil dibersihkan', 'success');
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      if (showConfirmClear) {
        showConfirmClear = false;
      } else {
        onClose();
      }
    } else if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      void send();
    }
  }

  async function executeStepItem(step: AiPlanStep, i: number) {
    runs[i] = { status: 'running', output: '' };
    try {
      if (step.action_type === 'caf_action') {
        const action = (step.action_name || '').toLowerCase();
        const params = step.action_params || {};

        if (action === 'update_profile') {
          const profile = getProfile();
          saveProfile({
            name: params.name || profile.name,
            avatar: params.avatar || profile.avatar
          });
          runs[i] = { status: 'ok', output: `Profil berhasil diperbarui: ${params.name || profile.name}` };
          showToast('Profil diperbarui!', 'success');
          return true;
        }

        if (action === 'navigate' && params.route) {
          goto(params.route);
          runs[i] = { status: 'ok', output: `Navigasi ke ${params.route}` };
          return true;
        }
      }

      runs[i] = { status: 'ok', output: 'Tindakan selesai.' };
      return true;
    } catch (e: any) {
      runs[i] = { status: 'failed', output: String(e) };
      return false;
    }
  }

  async function executeAll() {
    if (isExecuting || proposedSteps.length === 0) return;
    isExecuting = true;

    for (let i = 0; i < proposedSteps.length; i++) {
      if (!acceptedSteps[i]) continue;
      const success = await executeStepItem(proposedSteps[i], i);
      if (!success) break;
    }

    isExecuting = false;
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isMinimized}
  <!-- Floating collapsed bubble pill -->
  <div class="fixed bottom-4 right-4 z-50 animate-in fade-in duration-150">
    <button
      onclick={() => (isMinimized = false)}
      class="flex items-center gap-2 px-3.5 py-2 rounded-full bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] shadow-xl shadow-[color:var(--ca-brand)]/30 font-medium text-xs border border-[var(--ca-brand)]/30 transition-transform hover:scale-105 cursor-pointer"
    >
      <span class="w-2 h-2 rounded-full bg-[var(--ca-success)] animate-pulse"></span>
      <span>Asisten AI Aktif</span>
      <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 15l7-7 7 7" />
      </svg>
    </button>
  </div>
{:else}
  <!-- Floating Smart Card Overlay in bottom right -->
  <aside
    class="fixed z-50 flex flex-col bg-black/95 backdrop-blur-xl border border-[var(--ca-border-strong)]/80 rounded-2xl shadow-2xl shadow-black/80 overflow-hidden transition-all duration-200 {isFullHeight
      ? 'top-[calc(3.5rem+env(safe-area-inset-top,0px))] bottom-3 right-3 w-[420px]'
      : 'bottom-4 right-4 w-[390px] h-[520px] max-h-[calc(100vh-4.5rem-env(safe-area-inset-top,0px))]'}"
    aria-label={"Asisten AI CAFramework"}
  >
    <!-- Header -->
    <header class="px-4 py-3 border-b border-[var(--ca-border-strong)]/80 bg-black/60 flex items-center justify-between select-none shrink-0">
      <div class="flex items-center gap-2 min-w-0">
        <div class="w-2.5 h-2.5 rounded-full bg-[var(--ca-brand)] shadow-sm shadow-[color:var(--ca-brand)]/50 shrink-0"></div>
        <div class="min-w-0">
          <h3 class="text-xs font-bold text-white tracking-wide truncate">Asisten AI Copilot</h3>
        </div>
      </div>

      <div class="flex items-center gap-1 shrink-0">
        <!-- Clear Chat button -->
        <button
          type="button"
          onclick={() => (showConfirmClear = true)}
          class="p-1 text-[var(--ca-text-muted)] hover:text-[var(--ca-warning)] rounded-lg hover:opacity-90 transition-colors"
          title={"Bersihkan riwayat percakapan"}
          aria-label={"Bersihkan Chat"}
        >
          <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
          </svg>
        </button>

        <!-- Minimize button -->
        <button
          type="button"
          onclick={() => (isMinimized = true)}
          class="p-1 text-[var(--ca-text-muted)] hover:text-white rounded-lg hover:opacity-90 transition-colors"
          title={"Kecilkan ke pojok"}
          aria-label={"Kecilkan"}
        >
          <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M19 9l-7 7-7-7" />
          </svg>
        </button>

        <!-- Expand / Restore button -->
        <button
          type="button"
          onclick={() => (isFullHeight = !isFullHeight)}
          class="p-1 text-[var(--ca-text-muted)] hover:text-white rounded-lg hover:opacity-90 transition-colors"
          title={isFullHeight ? "Mode Kartu Mengambang" : "Mode Layar Penuh"}
          aria-label={"Ubah Ukuran"}
        >
          <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            {#if isFullHeight}
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 8V4m0 0h4M4 4l5 5m11-1V4m0 0h-4m4 0l-5 5M4 16v4m0 0h4m-4 0l5-5m11 5l-5-5m5 5v-4m0 4h-4" />
            {:else}
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 3H5a2 2 0 00-2 2v3m18 0V5a2 2 0 00-2-2h-3m0 18h3a2 2 0 002-2v-3M3 16v3a2 2 0 002 2h3" />
            {/if}
          </svg>
        </button>

        <!-- Close button -->
        <button
          type="button"
          onclick={onClose}
          class="p-1 text-[var(--ca-text-muted)] hover:text-[var(--ca-danger)] rounded-lg hover:opacity-90 transition-colors"
          title={"Tutup Panel AI"}
          aria-label={"Tutup"}
        >
          <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>
    </header>

    <!-- Clear Chat Confirmation Overlay -->
    {#if showConfirmClear}
      <div class="p-4 bg-[var(--ca-warning)]/10 border-b border-[var(--ca-warning)]/20 text-xs animate-in fade-in duration-150">
        <p class="font-semibold text-[var(--ca-warning)] mb-1">Bersihkan riwayat percakapan?</p>
        <p class="text-[var(--ca-text-muted)] mb-3 text-[11px]">Tindakan ini akan mengosongkan seluruh pesan chat saat ini.</p>
        <div class="flex justify-end gap-2">
          <button
            type="button"
            onclick={() => (showConfirmClear = false)}
            class="px-2.5 py-1 rounded-lg bg-[var(--ca-text-primary)] hover:opacity-90 text-[var(--ca-text-muted)] text-xs transition-colors"
          >
            Batal
          </button>
          <button
            type="button"
            onclick={confirmClearChat}
            class="px-2.5 py-1 rounded-lg bg-[var(--ca-warning)] hover:bg-[var(--ca-warning)]/90 text-white text-xs font-semibold transition-colors"
          >
            Ya, Bersihkan
          </button>
        </div>
      </div>
    {/if}

    <!-- Messages Container -->
    <div bind:this={scroller} class="flex-1 overflow-y-auto p-4 space-y-3 text-xs leading-relaxed">
      {#each messages as msg}
        <div class="flex flex-col {msg.role === 'user' ? 'items-end' : 'items-start'}">
          <div
            class="max-w-[88%] rounded-2xl px-3.5 py-2.5 {msg.role === 'user'
              ? 'bg-[var(--ca-brand)] text-[var(--ca-brand-contrast)] rounded-br-none shadow-md shadow-[color:var(--ca-brand)]/20'
              : 'bg-black/90 text-white rounded-bl-none border border-[var(--ca-border-strong)]/60'}"
          >
            {cleanMessageContent(msg.content)}
          </div>
        </div>
      {/each}

      <!-- Proposed Steps Section -->
      {#if proposedSteps.length > 0}
        <div class="p-3 bg-black/80 border border-[var(--ca-border-strong)]/80 rounded-xl space-y-2 mt-2">
          <div class="flex items-center justify-between text-[11px] font-semibold text-[var(--ca-text-muted)]">
            <span>Rencana Tindakan ({proposedSteps.length} langkah)</span>
            <button
              onclick={executeAll}
              disabled={isExecuting}
              class="px-2.5 py-1 rounded-lg bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-50 text-[var(--ca-brand-contrast)] text-xs font-bold transition-all shadow-sm"
            >
              {isExecuting ? 'Menjalankan...' : 'Jalankan Semua'}
            </button>
          </div>

          <div class="space-y-1.5">
            {#each proposedSteps as step, i}
              <div class="flex items-start gap-2 p-2 rounded-lg bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] text-[11px]">
                <input
                  type="checkbox"
                  bind:checked={acceptedSteps[i]}
                  class="mt-0.5 rounded border-[var(--ca-border-strong)] text-[var(--ca-brand)] focus:ring-0"
                />
                <div class="flex-1 min-w-0">
                  <div class="font-medium text-[var(--ca-text-muted)]">{step.title}</div>
                  {#if step.description}
                    <div class="text-[var(--ca-text-muted)] text-[10px]">{step.description}</div>
                  {/if}
                  {#if runs[i]?.output}
                    <div class="mt-1 text-[10px] text-[var(--ca-success)] font-mono bg-[var(--ca-text-primary)] p-1 rounded">
                      {runs[i].output}
                    </div>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      <!-- AI Disabled Warning -->
      {#if aiDisabledWarning}
        <div class="p-3.5 rounded-xl bg-[var(--ca-brand)]/10 border border-[var(--ca-brand)]/30 flex flex-col gap-2">
          <div class="flex items-center gap-2 text-[var(--ca-brand)] font-semibold text-xs">
            <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
            </svg>
            <span>Konfigurasi AI Provider</span>
          </div>
          <p class="text-[11px] text-[var(--ca-text-muted)]">Pilih mode "BYO" dan masukkan API Key / URL endpoint AI Anda.</p>
          <button
            type="button"
            onclick={() => {
              onClose();
              goto('/settings?tab=ai');
            }}
            class="w-full py-2 rounded-lg bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] font-semibold text-xs shadow-md shadow-[color:var(--ca-brand)]/20 transition-all text-center"
          >
            Buka Pengaturan AI
          </button>
        </div>
      {/if}

      {#if isSending}
        <div class="flex items-center gap-2 text-[var(--ca-text-muted)] text-xs py-2">
          <svg class="w-3.5 h-3.5 animate-spin text-[var(--ca-brand)]" fill="none" viewBox="0 0 24 24">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
          </svg>
          <span>Sedang memproses...</span>
        </div>
      {/if}
    </div>

    <!-- Input Composer -->
    <div class="p-3 border-t border-[var(--ca-border-strong)]/80 bg-black/80 shrink-0">
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void send();
        }}
        class="flex gap-2"
      >
        <input
          type="text"
          bind:value={draft}
          placeholder={"Tanyakan sesuatu atau berikan perintah..."}
          class="flex-1 px-3.5 py-2 bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)]/70 rounded-xl text-xs text-[var(--ca-canvas)] placeholder-[var(--ca-text-muted)] focus:outline-none focus:border-[var(--ca-brand)] transition-colors"
        />
        <button
          type="submit"
          disabled={isSending || !draft.trim()}
          class="px-3.5 py-2 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-40 text-[var(--ca-brand-contrast)] text-xs font-semibold rounded-xl transition-all shadow-md shadow-[color:var(--ca-brand)]/20 shrink-0"
        >
          Kirim
        </button>
      </form>
    </div>
  </aside>
{/if}
