<script lang="ts">
  import { getAmbientStore, type AmbientMode, type AmbientEffect } from '$lib/stores/ambient.svelte';
  import { getPro } from '$lib/stores/pro.svelte';

  let { defaultAccent = '#64748b', appName = 'CAFramework' }: { defaultAccent?: string; appName?: string } = $props();

  const ambient = getAmbientStore();
  const pro = getPro();

  const PRESET_COLORS = [
    { name: 'Crimson Red', hex: '#ef4444' },
    { name: 'Cyan Blue', hex: '#06b6d4' },
    { name: 'Emerald Green', hex: '#10b981' },
    { name: 'Royal Indigo', hex: '#6366f1' },
    { name: 'Amber Gold', hex: '#f59e0b' },
    { name: 'Neon Purple', hex: '#a855f7' },
    { name: 'Rose Pink', hex: '#f43f5e' },
    { name: 'Slate Silver', hex: '#64748b' }
  ];
</script>

<div class="bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-xl p-6 shadow-sm text-[var(--ca-text-primary)] space-y-6">
  <!-- Header -->
  <div class="flex items-start justify-between gap-4">
    <div class="space-y-1">
      <div class="flex items-center gap-2">
        <h3 class="text-base font-semibold tracking-tight">Ambient Underglow & RGB Lighting</h3>
        {#if pro.isPro}
          <span class="text-[10px] font-bold px-2 py-0.5 rounded-full bg-[var(--ca-warning)]/20 text-[var(--ca-warning)] border border-[var(--ca-warning)]/30 uppercase tracking-wide">
            PRO Founder
          </span>
        {:else}
          <span class="text-[10px] font-bold px-2 py-0.5 rounded-full bg-[var(--ca-surface-subtle)] text-[var(--ca-text-muted)] uppercase tracking-wide">
            PRO Feature
          </span>
        {/if}
      </div>
      <p class="text-xs text-[var(--ca-text-muted)] max-w-xl">
        Pencahayaan halo luar di sekeliling area kerja dengan akselerasi GPU. Mendukung mode warna solid, aksen brand, dan spektrum RGB dinamis ala keyboard mekanik.
      </p>
    </div>

    <!-- Master Toggle -->
    <div class="flex items-center gap-3">
      <span class="text-xs font-medium text-[var(--ca-text-muted)]">
        {ambient.config.enabled && pro.isPro ? 'Aktif' : 'Nonaktif'}
      </span>
      <button
        type="button"
        role="switch"
        aria-checked={ambient.config.enabled}
        disabled={!pro.isPro}
        onclick={() => ambient.setEnabled(!ambient.config.enabled)}
        class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none disabled:opacity-40 disabled:cursor-not-allowed {ambient.config.enabled && pro.isPro ? 'bg-[var(--ca-brand)]' : 'bg-[var(--ca-surface-subtle)]'}"
      >
        <span
          class="pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow ring-0 transition duration-200 ease-in-out {ambient.config.enabled && pro.isPro ? 'translate-x-5' : 'translate-x-0'}"
        ></span>
      </button>
    </div>
  </div>

  {#if !pro.isPro}
    <div class="p-4 rounded-xl border border-[var(--ca-warning)]/30 bg-[var(--ca-warning)]/10 text-[var(--ca-warning)] text-xs flex items-center gap-3">
      <svg class="w-5 h-5 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
      </svg>
      <span>Fitur kustomisasi Ambient Lighting eksklusif untuk lisensi <strong>PRO Founder Edition</strong>. Masuk dengan akun Pro untuk mengaktifkannya.</span>
    </div>
  {/if}

  {#if ambient.config.enabled && pro.isPro}
    <div class="space-y-6 pt-2 border-t border-[var(--ca-border)]">
      
      <!-- 1. Color Mode Selection -->
      <div class="space-y-2.5">
        <label class="block text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
          Mode Warna (Color Mode)
        </label>
        <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
          <button
            type="button"
            onclick={() => ambient.setMode('app-accent')}
            class="p-3 rounded-xl border text-left transition-all {ambient.config.mode === 'app-accent' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="flex items-center gap-2 mb-1">
              <span class="w-3 h-3 rounded-full border border-black/20" style:background-color={defaultAccent}></span>
              <span class="text-xs font-semibold">Tema {appName}</span>
            </div>
            <p class="text-[10px] text-[var(--ca-text-muted)]">Bawaan warna aplikasi</p>
          </button>

          <button
            type="button"
            onclick={() => ambient.setMode('solid')}
            class="p-3 rounded-xl border text-left transition-all {ambient.config.mode === 'solid' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="flex items-center gap-2 mb-1">
              <span class="w-3 h-3 rounded-full border border-black/20" style:background-color={ambient.config.customColor}></span>
              <span class="text-xs font-semibold">Warna Solid</span>
            </div>
            <p class="text-[10px] text-[var(--ca-text-muted)]">Pilih warna bebas</p>
          </button>

          <button
            type="button"
            onclick={() => ambient.setMode('rgb-cycle')}
            class="p-3 rounded-xl border text-left transition-all {ambient.config.mode === 'rgb-cycle' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="flex items-center gap-2 mb-1">
              <span class="w-3 h-3 rounded-full bg-[linear-gradient(135deg,#ff0055,#33cc33,#0099ff)]"></span>
              <span class="text-xs font-semibold">RGB Chroma</span>
            </div>
            <p class="text-[10px] text-[var(--ca-text-muted)]">Keyboard mechanical cycle</p>
          </button>

          <button
            type="button"
            onclick={() => ambient.setMode('aurora')}
            class="p-3 rounded-xl border text-left transition-all {ambient.config.mode === 'aurora' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)]' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="flex items-center gap-2 mb-1">
              <span class="w-3 h-3 rounded-full bg-[radial-gradient(circle,#06b6d4,#8b5cf6)]"></span>
              <span class="text-xs font-semibold">Aurora Drift</span>
            </div>
            <p class="text-[10px] text-[var(--ca-text-muted)]">Gelombang cahaya halus</p>
          </button>
        </div>
      </div>

      <!-- Solid Color Picker & Presets (Shown when mode == 'solid') -->
      {#if ambient.config.mode === 'solid'}
        <div class="p-4 rounded-xl border border-[var(--ca-border)] bg-[var(--ca-surface-elevated)] space-y-3">
          <label class="block text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
            Palet Warna Kustom
          </label>
          <div class="flex flex-wrap items-center gap-2">
            {#each PRESET_COLORS as preset}
              <button
                type="button"
                title={preset.name}
                onclick={() => ambient.setCustomColor(preset.hex)}
                class="w-7 h-7 rounded-full border-2 transition-transform hover:scale-110 flex items-center justify-center {ambient.config.customColor === preset.hex ? 'border-white ring-2 ring-[var(--ca-brand)] scale-110' : 'border-black/20'}"
                style:background-color={preset.hex}
              >
                {#if ambient.config.customColor === preset.hex}
                  <svg class="w-3.5 h-3.5 text-white drop-shadow" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
                  </svg>
                {/if}
              </button>
            {/each}

            <div class="flex items-center gap-2 ml-auto">
              <span class="text-xs text-[var(--ca-text-muted)] font-mono">Hex:</span>
              <input
                type="color"
                value={ambient.config.customColor}
                oninput={(e) => ambient.setCustomColor((e.target as HTMLInputElement).value)}
                class="w-8 h-8 rounded-lg border border-[var(--ca-border)] cursor-pointer bg-transparent"
              />
              <span class="text-xs font-mono px-2 py-1 rounded bg-[var(--ca-surface-subtle)]">
                {ambient.config.customColor}
              </span>
            </div>
          </div>
        </div>
      {/if}

      <!-- 2. Animation Effect Selection -->
      <div class="space-y-2.5">
        <label class="block text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
          Efek Animasi (Animation Effect)
        </label>
        <div class="grid grid-cols-3 gap-2.5">
          <button
            type="button"
            onclick={() => ambient.setEffect('static')}
            class="p-3 rounded-xl border text-center transition-all {ambient.config.effect === 'static' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] font-semibold' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="text-xs">Statis (Steady)</div>
            <div class="text-[10px] text-[var(--ca-text-muted)] mt-0.5">Cahaya konstan</div>
          </button>

          <button
            type="button"
            onclick={() => ambient.setEffect('breathing')}
            class="p-3 rounded-xl border text-center transition-all {ambient.config.effect === 'breathing' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] font-semibold' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="text-xs">Bernafas (Pulse)</div>
            <div class="text-[10px] text-[var(--ca-text-muted)] mt-0.5">Siklus redup & terang</div>
          </button>

          <button
            type="button"
            onclick={() => ambient.setEffect('wave')}
            class="p-3 rounded-xl border text-center transition-all {ambient.config.effect === 'wave' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] font-semibold' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
          >
            <div class="text-xs">Gelombang (Wave)</div>
            <div class="text-[10px] text-[var(--ca-text-muted)] mt-0.5">Aliran dinamis</div>
          </button>
        </div>
      </div>

      <!-- 3. Sliders (Intensity, Spread/Blur, Speed) -->
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 pt-2">
        
        <!-- Brightness / Intensity -->
        <div class="space-y-1.5">
          <div class="flex justify-between text-xs">
            <span class="text-[var(--ca-text-muted)]">Kecerahan</span>
            <span class="font-mono font-semibold">{Math.round(ambient.config.intensity * 100)}%</span>
          </div>
          <input
            type="range"
            min="0.1"
            max="1.0"
            step="0.05"
            value={ambient.config.intensity}
            oninput={(e) => ambient.setIntensity(parseFloat((e.target as HTMLInputElement).value))}
            class="w-full h-1.5 bg-[var(--ca-surface-subtle)] rounded-lg appearance-none cursor-pointer accent-[var(--ca-brand)]"
          />
        </div>

        <!-- Spread / Blur Radius -->
        <div class="space-y-1.5">
          <div class="flex justify-between text-xs">
            <span class="text-[var(--ca-text-muted)]">Jangkauan Pendar</span>
            <span class="font-mono font-semibold">{ambient.config.blurRadius}px</span>
          </div>
          <input
            type="range"
            min="8"
            max="45"
            step="1"
            value={ambient.config.blurRadius}
            oninput={(e) => ambient.setBlurRadius(parseInt((e.target as HTMLInputElement).value))}
            class="w-full h-1.5 bg-[var(--ca-surface-subtle)] rounded-lg appearance-none cursor-pointer accent-[var(--ca-brand)]"
          />
        </div>

        <!-- Speed -->
        <div class="space-y-1.5">
          <div class="flex justify-between text-xs">
            <span class="text-[var(--ca-text-muted)]">Kecepatan Animasi</span>
            <span class="font-mono font-semibold">{ambient.config.speedSec}s</span>
          </div>
          <input
            type="range"
            min="1"
            max="15"
            step="0.5"
            value={ambient.config.speedSec}
            oninput={(e) => ambient.setSpeedSec(parseFloat((e.target as HTMLInputElement).value))}
            class="w-full h-1.5 bg-[var(--ca-surface-subtle)] rounded-lg appearance-none cursor-pointer accent-[var(--ca-brand)]"
          />
        </div>
      </div>

      <!-- 4. Avatar Profile Halo Effect (PRO) -->
      <div class="space-y-3 pt-4 border-t border-[var(--ca-border)]">
        <div class="flex items-center justify-between">
          <div class="space-y-0.5">
            <div class="flex items-center gap-2">
              <span class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
                Avatar Profile Halo Effect (PRO)
              </span>
              <span class="text-[9px] font-bold px-1.5 py-0.2 rounded bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] border border-[var(--ca-brand)]/20 uppercase">
                Aura GPU
              </span>
            </div>
            <p class="text-[11px] text-[var(--ca-text-muted)]">
              Pancaran halo mikro reaktif pada avatar profil di LockScreen, Menu, dan Pengaturan.
            </p>
          </div>

          <div class="flex items-center gap-2">
            <span class="text-xs text-[var(--ca-text-muted)]">
              {ambient.config.avatarGlowEnabled ? 'Aktif' : 'Nonaktif'}
            </span>
            <button
              type="button"
              role="switch"
              aria-label="Toggle Avatar Glow Effect"
              aria-checked={ambient.config.avatarGlowEnabled}
              onclick={() => ambient.setAvatarGlowEnabled(!ambient.config.avatarGlowEnabled)}
              class="relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none {ambient.config.avatarGlowEnabled ? 'bg-[var(--ca-brand)]' : 'bg-[var(--ca-surface-subtle)]'}"
            >
              <span
                class="pointer-events-none inline-block h-4 w-4 transform rounded-full bg-white shadow ring-0 transition duration-200 ease-in-out {ambient.config.avatarGlowEnabled ? 'translate-x-4' : 'translate-x-0'}"
              ></span>
            </button>
          </div>
        </div>

        {#if ambient.config.avatarGlowEnabled}
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-1">
            <!-- 1. Comet Beam -->
            <button
              type="button"
              onclick={() => ambient.setAvatarGlowEffect('comet-beam')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.avatarGlowEffect === 'comet-beam' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Conic Comet Beam</span>
                <!-- Mini Preview -->
                <div class="relative w-8 h-8 rounded-full bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] flex items-center justify-center shrink-0 overflow-visible">
                  <div class="absolute -inset-1 rounded-full animate-spin [animation-duration:3s] [background:conic-gradient(from_0deg,transparent_0deg,transparent_240deg,#38bdf8_360deg)] [mask:radial-gradient(closest-side,transparent_65%,black_70%)] [-webkit-mask:radial-gradient(closest-side,transparent_65%,black_70%)]"></div>
                  <div class="w-4 h-4 rounded-full bg-[var(--ca-brand)]/20 text-[var(--ca-brand)] flex items-center justify-center text-[8px] font-bold">1</div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                Default: Berkas laser komet berputar 120° mengelilingi cincin avatar.
              </p>
            </button>

            <!-- 2. Dual Photons -->
            <button
              type="button"
              onclick={() => ambient.setAvatarGlowEffect('dual-photons')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.avatarGlowEffect === 'dual-photons' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Dual Photons</span>
                <!-- Mini Preview -->
                <div class="relative w-8 h-8 rounded-full bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] flex items-center justify-center shrink-0 overflow-visible">
                  <div class="absolute -inset-1 rounded-full animate-spin [animation-duration:2.5s] [background:conic-gradient(from_0deg,transparent_0deg,transparent_140deg,#38bdf8_180deg,transparent_180deg,transparent_320deg,#c084fc_360deg)] [mask:radial-gradient(closest-side,transparent_65%,black_70%)] [-webkit-mask:radial-gradient(closest-side,transparent_65%,black_70%)]"></div>
                  <div class="w-4 h-4 rounded-full bg-[var(--ca-brand)]/20 text-[var(--ca-brand)] flex items-center justify-center text-[8px] font-bold">2</div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                2 partikel foton satelit berkejaran 180° dengan pendar ganda.
              </p>
            </button>

            <!-- 3. Reactive Chroma Ring -->
            <button
              type="button"
              onclick={() => ambient.setAvatarGlowEffect('chroma-ring')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.avatarGlowEffect === 'chroma-ring' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Reactive Chroma</span>
                <!-- Mini Preview -->
                <div class="relative w-8 h-8 rounded-full bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] flex items-center justify-center shrink-0 overflow-visible">
                  <div class="absolute -inset-1 rounded-full animate-spin [animation-duration:4s] [background:conic-gradient(from_0deg,#ff0055,#33cc33,#0099ff,#ff0055)] blur-[1px]"></div>
                  <div class="w-4 h-4 rounded-full bg-[var(--ca-text-primary)] z-10 flex items-center justify-center text-[8px] font-bold text-[var(--ca-text-muted)]">3</div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                Aura reaktif mengikuti spektrum warna & kecepatan ambient terpilih.
              </p>
            </button>
          </div>
        {/if}
      </div>

      <!-- 5. Work Area Card Outer Glow (PRO) -->
      <div class="space-y-3 pt-4 border-t border-[var(--ca-border)]">
        <div class="flex items-center justify-between">
          <div class="space-y-0.5">
            <div class="flex items-center gap-2">
              <span class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
                Work Area Card Outer Glow (PRO)
              </span>
              <span class="text-[9px] font-bold px-1.5 py-0.2 rounded bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] border border-[var(--ca-brand)]/20 uppercase">
                Card Aura
              </span>
            </div>
            <p class="text-[11px] text-[var(--ca-text-muted)]">
              Pendaran cahaya luar pada kartu area kerja (&lt;main&gt;) menyusuri sudut siku rounded-tl-xl ke kanvas luar.
            </p>
          </div>

          <div class="flex items-center gap-2">
            <span class="text-xs text-[var(--ca-text-muted)]">
              {ambient.config.cardGlowEnabled ? 'Aktif' : 'Nonaktif'}
            </span>
            <button
              type="button"
              role="switch"
              aria-label="Toggle Card Glow Effect"
              aria-checked={ambient.config.cardGlowEnabled}
              onclick={() => ambient.setCardGlowEnabled(!ambient.config.cardGlowEnabled)}
              class="relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none {ambient.config.cardGlowEnabled ? 'bg-[var(--ca-brand)]' : 'bg-[var(--ca-surface-subtle)]'}"
            >
              <span
                class="pointer-events-none inline-block h-4 w-4 transform rounded-full bg-white shadow ring-0 transition duration-200 ease-in-out {ambient.config.cardGlowEnabled ? 'translate-x-4' : 'translate-x-0'}"
              ></span>
            </button>
          </div>
        </div>

        {#if ambient.config.cardGlowEnabled}
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-1">
            <!-- 1. Diffused Halo -->
            <button
              type="button"
              onclick={() => ambient.setCardGlowStyle('diffused-halo')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.cardGlowStyle === 'diffused-halo' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Diffused Halo</span>
                <!-- Mini Preview -->
                <div class="relative w-10 h-7 bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] rounded-br-sm overflow-visible flex items-end justify-end p-1">
                  <div class="absolute -top-1.5 -left-1.5 w-6 h-6 rounded-tl-lg bg-[var(--ca-brand)]/40 blur-[4px]"></div>
                  <div class="w-full h-full rounded-tl-md border-t border-l border-[var(--ca-brand)]/60 bg-black/80"></div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                Pendaran cahaya ambient lembut memancar keluar ke kanvas dan sekeliling sudut siku.
              </p>
            </button>

            <!-- 2. Neon Hairline -->
            <button
              type="button"
              onclick={() => ambient.setCardGlowStyle('neon-border')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.cardGlowStyle === 'neon-border' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Neon Hairline</span>
                <!-- Mini Preview -->
                <div class="relative w-10 h-7 bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] rounded-br-sm overflow-visible flex items-end justify-end p-1">
                  <div class="w-full h-full rounded-tl-md border-t-2 border-l-2 border-[var(--ca-brand)] shadow-[0_0_8px_#38bdf8] bg-black/80"></div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                Garis tepi siku atas & kiri menyala tegas dengan pendaran neon berpresisi tinggi.
              </p>
            </button>

            <!-- 3. Chroma Border Beam -->
            <button
              type="button"
              onclick={() => ambient.setCardGlowStyle('chroma-beam')}
              class="p-3.5 rounded-xl border text-left transition-all relative flex flex-col justify-between gap-3 {ambient.config.cardGlowStyle === 'chroma-beam' ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] ring-1 ring-[var(--ca-brand)]/50' : 'border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)]'}"
            >
              <div class="flex items-center justify-between">
                <span class="text-xs font-semibold">Chroma Border Beam</span>
                <!-- Mini Preview -->
                <div class="relative w-10 h-7 bg-[var(--ca-text-primary)] border border-[var(--ca-border-strong)] rounded-br-sm overflow-hidden flex items-end justify-end p-1">
                  <div class="absolute -inset-2 bg-[conic-gradient(from_0deg,transparent_0deg,transparent_220deg,#38bdf8_360deg)] animate-spin [animation-duration:3s]"></div>
                  <div class="relative w-full h-full rounded-tl-md bg-[var(--ca-text-primary)] border-t border-l border-[var(--ca-brand)]/40"></div>
                </div>
              </div>
              <p class="text-[10px] text-[var(--ca-text-muted)] leading-relaxed">
                Sinar berkas laser mengalir dinamis mengitari lengkungan siku rounded.
              </p>
            </button>
          </div>
        {/if}
      </div>

    </div>
  {/if}
</div>
