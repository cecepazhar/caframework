import {
  cmdIsVaultInitialized,
  cmdAutoUnlockVault,
  cmdEnsureSession,
  cmdValidateVaultPassword,
  cmdLockVault,
  cmdChangeMasterPassword,
  cmdResetVault,
  cmdSessionInfo
} from '$lib/generated/commands';

export const MIN_VAULT_PASSWORD_LEN = 8;

export async function isVaultUnlocked(): Promise<boolean> {
  try {
    const session = await cmdSessionInfo();
    return !!session;
  } catch {
    return false;
  }
}

export function validateVaultPassword(password: string): Promise<boolean> {
  return cmdValidateVaultPassword({ password });
}

export function isVaultInitialized(): Promise<boolean> {
  return cmdIsVaultInitialized();
}

/**
 * Opens the vault without a login screen when `[modules] lock_screen = false`.
 * Resolves `false` when the lock screen must be shown instead.
 */
export async function autoUnlockVault(): Promise<boolean> {
  try {
    return await cmdAutoUnlockVault();
  } catch {
    return false;
  }
}

/**
 * Starts the local profile session after the vault opens. Without a session every permission
 * check fails and the navigation is empty. Resolves `false` when no session could start
 * (the vault is locked, or every profile is PIN-protected).
 */
export async function ensureSession(): Promise<boolean> {
  try {
    return (await cmdEnsureSession()) !== null;
  } catch {
    return false;
  }
}

export function resetVault(): Promise<void> {
  return cmdResetVault();
}

/** Zeroizes the in-memory vault key and stops tunnels. The next unlock re-derives it. */
export function lockVault(): Promise<void> {
  return cmdLockVault();
}

/** Re-keys the encrypted database and canary to `newPassword`. Fails if `oldPassword` is wrong. */
export function changeMasterPassword(oldPassword: string, newPassword: string): Promise<void> {
  return cmdChangeMasterPassword({ oldPassword, newPassword });
}
