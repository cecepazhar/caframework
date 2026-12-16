// Mengatur splash saat aplikasi dibuka. Batas waktunya dari `[splash]` di app.toml.
//
// - Desktop (mode "window"): kartu tampil di jendela splash terpisah (caf-app/src/splash.rs).
//   Langkah boot diteruskan ke sana lewat `splash_step`. Setelah siap, `splash_ready`
//   memberi tahu Rust, yang menampilkan jendela utama (maximized) begitu splash sudah
//   terlihat minimal `min_ms`. Paling lama `max_ms`.
// - Android / web (mode "overlay"): kartu yang sama tampil di atas halaman (app.html).
//   Minimal `min_ms`, paling lama `max_ms` (app.html juga punya batas keras).

import { t } from '$lib/i18n/index.svelte';
import { invoke_splashReady, invoke_splashStep } from '$lib/api/generated_bindings';
import { SPLASH_CONFIG } from '$lib/generated/splash';

// Identitas overlay: sama dengan kartu splash (query Rust dari package_info + app.toml).
const SPLASH_IDENTITY = {
  name: 'CAFramework',
  version: '0.1.1-dev',
  tagline: 'Base Core Template Engine',
  by: 'Cecep Azhar - Founder Fathforce Studio',
  website: 'www.fathforce.com'
} as const;

type SplashMode = 'window' | 'overlay';
type BootApi = {
  start: number;
  config?: { mode: SplashMode; minMs: number; maxMs: number; enabled: boolean };
  step: (text: string, pct?: number) => void;
  done: () => void;
};
const api = (): BootApi | undefined =>
  typeof window !== 'undefined'
    ? (window as unknown as { __caframeworkBoot?: BootApi }).__caframeworkBoot
    : undefined;

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
// rAF tidak berjalan selama jendela masih tersembunyi, jadi beri batas waktu.
const frame = () =>
  Promise.race([
    new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))),
    sleep(120),
  ]);

async function warmUp(step: (key: string, pct: number) => void) {
  step('boot.prefs', 25);
  await frame();

  // Tunggu font siap supaya tampilan pertama tidak berkedip (FOUT).
  step('boot.fonts', 75);
  if (document.fonts?.ready) await Promise.race([document.fonts.ready.then(() => undefined), sleep(300)]);

  step('boot.ready', 96);
  await frame(); // biarkan UI asli tergambar sebelum splash hilang
}

let finished = false;

export async function finishBoot(): Promise<void> {
  const boot = api();
  if (!boot || finished) return;
  finished = true;

  const cfg = boot.config ?? { mode: 'overlay' as SplashMode, ...SPLASH_CONFIG };
  const windowMode = cfg.mode === 'window';
  const bootSplash = typeof document !== 'undefined' ? document.getElementById('boot-splash') : null;
  if (bootSplash) {
    bootSplash.setAttribute(
      'aria-label',
      `Loading ${SPLASH_IDENTITY.name} v${SPLASH_IDENTITY.version} — ${SPLASH_IDENTITY.tagline} — ${SPLASH_IDENTITY.by} — ${SPLASH_IDENTITY.website}`
    );
  }
  // Panggilan ke jendela splash dirangkai berurutan supaya teks langkah tidak tertukar.
  let chain: Promise<unknown> = Promise.resolve();
  const step = (key: string, pct: number) => {
    const text = t(key);
    if (windowMode) chain = chain.then(() => invoke_splashStep(text, pct)).catch(() => {});
    else boot.step(text, pct);
  };

  await Promise.race([warmUp(step), sleep(cfg.maxMs)]);

  if (windowMode) {
    // Rust yang menahan splash sampai min_ms lalu menampilkan jendela ini.
    boot.done();
    await chain;
    await invoke_splashReady().catch(() => {});
    return;
  }
  if (cfg.enabled) {
    const elapsed = performance.now() - boot.start;
    if (elapsed < cfg.minMs) await sleep(cfg.minMs - elapsed);
  }
  boot.done();
}
