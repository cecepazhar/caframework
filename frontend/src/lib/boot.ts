// Drives the boot splash defined inline in app.html. The splash stays up while
// CAFramework warms up — at least MIN_MS so it never flickers, never more than
// MAX_MS (app.html also enforces a hard cap, so a stuck promise can't keep
// anyone waiting).

import { t } from '$lib/i18n/index.svelte';

const MIN_MS = 700;
const MAX_MS = 3000;

type BootApi = { start: number; step: (text: string, pct?: number) => void; done: () => void };
const api = (): BootApi | undefined =>
  typeof window !== 'undefined'
    ? (window as unknown as { __caframeworkBoot?: BootApi }).__caframeworkBoot
    : undefined;

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
// rAF never fires while the window is still hidden, so cap the wait.
const frame = () =>
  Promise.race([
    new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))),
    sleep(120),
  ]);

async function warmUp(step: BootApi['step']) {
  step('boot.prefs', 25);
  await frame();

  // Wait for fonts to be ready so the first paint has no FOUT.
  step('boot.fonts', 75);
  if (document.fonts?.ready) await Promise.race([document.fonts.ready.then(() => undefined), sleep(300)]);

  step('boot.ready', 96);
  await frame(); // let the real UI paint underneath before the splash fades
}

let finished = false;

export async function finishBoot(): Promise<void> {
  const boot = api();
  if (!boot || finished) return;
  finished = true;
  await Promise.race([warmUp(boot.step), sleep(MAX_MS)]);
  const elapsed = performance.now() - boot.start;
  if (elapsed < MIN_MS) await sleep(MIN_MS - elapsed);
  boot.done();
}
