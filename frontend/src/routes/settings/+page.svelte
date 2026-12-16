<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { changeMasterPassword, MIN_VAULT_PASSWORD_LEN } from "$lib/api/vault";
  import {
    exportEncryptedBackup,
    importEncryptedBackup,
  } from "$lib/api/backup";
  import {
    listJobs,
    setJobEnabled,
    updateSchedule,
    runJobNow,
    getHistory,
    getDesktopSettings,
    setDesktopSettings,
    type JobStatusDto,
    type JobRunRecord,
    type SchedulerDesktopSettings,
  } from "$lib/api/scheduler";
  import {
    listIntegrations,
    setIntegrationSecret,
    deleteIntegrationSecret,
    testIntegrationConnection,
    getIntegrationLogs,
    getOutboxItems,
    flushOutboxNow,
    type IntegrationStatusDto,
    type TestConnectionResult,
    type IntegrationRequestLogRecord,
    type OutboxItem,
  } from "$lib/api/integrations";
  import {
    listFeatureFlags,
    setFeatureFlag,
    type FeatureToggleItem,
  } from "$lib/api/features";
  import AiSettingsForm from "$lib/components/AiSettingsForm.svelte";
  import ProfileAvatar from "$lib/components/ProfileAvatar.svelte";
  import AvatarPicker from "$lib/components/AvatarPicker.svelte";
  import { showToast, confirmModal } from "$lib/stores/uiNotifications.svelte";
  import { relaunch } from "@tauri-apps/plugin-process";
  import { getProfile, saveProfile } from "$lib/stores/profile.svelte";
  import {
    getAppearance,
    setReduceMotion,
  } from "$lib/stores/appearance.svelte";
  import {
    getUpdater,
    checkForUpdates,
    installUpdate,
  } from "$lib/stores/updater.svelte";
  import {
    APP_VERSION,
    releaseNotesUrl,
    pricingUrl,
    KOFI_URL,
  } from "$lib/appInfo";
  import { APP_CONFIG } from "$lib/generated/app";
  import {
    PRO_PRICING,
    formatUsd,
    type BillingInterval,
  } from "$lib/pro/pricing";
  import { openExternalUrl } from "$lib/utils/url";
  import { errorText } from "$lib/errors";
  import {
    getPerformancePrefs,
    setPerformancePrefs,
    type PerformancePrefs,
  } from "$lib/api/performance";
  import { t, intlLocale } from "$lib/i18n/index.svelte";
  import ProLoginForm from "$lib/components/ProLoginForm.svelte";
  import {
    getPro,
    refreshProStatus,
    checkProServer,
    syncPro,
    setProStatus,
  } from "$lib/stores/pro.svelte";
  import {
    proStartTrial,
    proAccount,
    proRevokeDevice,
    proLogout,
    type ProDevice,
    type DeviceLimit,
    type SyncOutcome,
  } from "$lib/api/pro";
  import { proErrorMessage } from "$lib/pro/errors";
  import { SHORTCUT_GROUPS } from "$lib/shortcuts";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import AmbientSettingsCard from "$lib/components/AmbientSettingsCard.svelte";
  import {
    getRegisteredSettingsSections,
    type SettingsSection,
  } from "$lib/settingsRegistry";
  import AboutBrandSection from "$lib/components/AboutBrandSection.svelte";

  // Shared surface classes so every tab reads the same in light and dark mode.
  const CARD =
    "bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-lg p-6 shadow-sm dark:shadow-none text-[var(--ca-text-primary)]";
  const SUBCARD =
    "border border-[var(--ca-border)] rounded-lg p-5 bg-[var(--ca-surface-elevated)]";
  const MUTED = "text-[var(--ca-text-muted)]";

  // ---- Pro account (Subscription tab) ----------------------------------------------
  const pro = getPro();
  let showProLogin = $state(false);
  let proDevices = $state<ProDevice[] | null>(null);
  let proDeviceLimit = $state<number | null>(null);
  let deviceLimit = $state<DeviceLimit | null>(null);
  let proBusy = $state(false);

  $effect(() => {
    if (activeTab === "subscription") {
      void refreshProStatus();
      void checkProServer();
    }
  });

  // Literal class strings per tone so Tailwind's scanner sees them.
  const TONE: Record<string, string> = {
    sky: "bg-[var(--ca-brand)]/10 text-[var(--ca-brand)] border-[var(--ca-brand)]/30",
    emerald:
      "bg-[var(--ca-success)]/10 text-[var(--ca-success)] border-[var(--ca-success)]/30",
    amber:
      "bg-[var(--ca-warning)]/10 text-[var(--ca-warning)] border-[var(--ca-warning)]/30",
    rose: "bg-[var(--ca-danger)]/10 text-[var(--ca-danger)] border-[var(--ca-danger)]/30",
    neutral:
      "bg-[var(--ca-surface-elevated)] text-[var(--ca-text-secondary)] border-[var(--ca-border)]",
  };
  const SMALL_BUTTON =
    "px-3 py-1.5 text-xs font-medium rounded-md border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] disabled:opacity-50 transition-colors";

  function formatProDate(ts: number | null | undefined): string {
    return ts
      ? new Date(ts * 1000).toLocaleDateString(intlLocale(), {
          day: "numeric",
          month: "long",
          year: "numeric",
        })
      : "";
  }

  function formatProTime(ts: number | null | undefined): string {
    return ts
      ? new Date(ts * 1000).toLocaleString(intlLocale(), {
          dateStyle: "medium",
          timeStyle: "short",
        })
      : "";
  }

  const proState = $derived.by(() => {
    const status = pro.status;
    if (!status?.signedIn) return null;
    const ent = status.entitlement;
    const lic = status.license;
    if (!status.keyConfigured)
      return { tone: "amber", text: t("pro.account.stateKeyMissing") };
    if (ent.state === "valid") {
      if (ent.tier === "team")
        return { tone: "sky", text: t("pro.account.stateTeamMember") };
      if (lic?.status === "trialing") {
        const end = lic.trialEndsAt ?? ent.expiresAt;
        const count = Math.max(0, Math.ceil((end - Date.now() / 1000) / 86400));
        return { tone: "sky", text: t("pro.account.stateTrial", { count }) };
      }
      if (lic?.status === "cancelled")
        return {
          tone: "amber",
          text: t("pro.account.stateCancelled", {
            date: formatProDate(lic.currentPeriodEnd),
          }),
        };
      if (lic?.status === "past_due")
        return { tone: "amber", text: t("pro.account.statePastDue") };
      return lic?.currentPeriodEnd
        ? {
            tone: "emerald",
            text: t("pro.account.stateActive", {
              date: formatProDate(lic.currentPeriodEnd),
            }),
          }
        : { tone: "emerald", text: t("pro.account.stateActiveNoDate") };
    }
    if (ent.state === "expired" || (lic && !lic.entitled))
      return { tone: "rose", text: t("pro.account.stateExpired") };
    if (ent.state === "revalidationRequired" || ent.state === "invalid" || lic)
      return { tone: "amber", text: t("pro.account.stateNeedsSync") };
    return { tone: "neutral", text: t("pro.account.stateNoPlan") };
  });

  function handleOutcome(outcome: SyncOutcome | null, successText: string) {
    if (!outcome) return;
    if (outcome.deviceLimit) deviceLimit = outcome.deviceLimit;
    else showToast(successText, "success");
  }

  async function runProSync() {
    proBusy = true;
    try {
      handleOutcome(await syncPro(), t("pro.account.synced"));
    } catch (err) {
      showToast(proErrorMessage(err), "error");
    } finally {
      proBusy = false;
    }
  }

  async function handleProSignedIn() {
    showProLogin = false;
    await refreshProStatus();
    await runProSync();
  }

  async function startProTrial() {
    if (!pro.status?.signedIn) {
      showProLogin = true;
      return;
    }
    proBusy = true;
    try {
      const outcome = await proStartTrial();
      setProStatus(outcome.status);
      handleOutcome(
        outcome,
        t("pro.account.trialStarted", { days: PRO_PRICING.trialDays }),
      );
    } catch (err) {
      showToast(proErrorMessage(err), "error");
    } finally {
      proBusy = false;
    }
  }

  async function loadProDevices() {
    try {
      const details = await proAccount();
      proDevices = details.devices;
      proDeviceLimit = details.access?.deviceLimit ?? null;
    } catch (err) {
      showToast(proErrorMessage(err), "error");
    }
  }

  async function removeProDevice(id: string) {
    try {
      await proRevokeDevice(id);
      proDevices = proDevices?.filter((d) => d.id !== id) ?? null;
      if (deviceLimit) {
        deviceLimit = null;
        await runProSync(); // a slot is free now: activate this device
      }
    } catch (err) {
      showToast(proErrorMessage(err), "error");
    }
  }

  async function signOutPro() {
    const ok = await confirmModal(
      t("pro.account.signOutConfirm"),
      t("pro.account.signOutTitle"),
      true,
      t("pro.account.signOut"),
      t("common.cancel"),
    );
    if (!ok) return;
    try {
      await proLogout();
      proDevices = null;
      await refreshProStatus();
      showToast(t("pro.account.signedOut"), "info");
    } catch (err) {
      showToast(proErrorMessage(err), "error");
    }
  }
  const LABEL_BASE =
    "block text-xs font-medium text-[var(--ca-text-secondary)] uppercase";
  const LABEL = `${LABEL_BASE} mb-1`;
  const INPUT =
    "w-full px-3 py-2 bg-[var(--ca-surface-elevated)] border border-[var(--ca-border)] rounded text-sm text-[var(--ca-text-primary)] focus:outline-none focus:border-[var(--ca-brand)]";
  const EYE_BUTTON =
    "absolute right-2.5 top-1/2 -translate-y-1/2 text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)] transition-colors p-1";

  // Subscription tab
  let billing = $state<BillingInterval>("monthly");
  const proFeatures = $derived([
    t("settings.subscription.featureSync", {
      devices: PRO_PRICING.syncDevices,
    }),
    t("settings.subscription.featureAi", {
      requests: PRO_PRICING.aiRequestsPerMonth,
    }),
    t("settings.subscription.featureTeam", {
      extra: PRO_PRICING.maxMembers - 1,
      members: PRO_PRICING.maxMembers,
    }),
    t("settings.subscription.featureLogs"),
    t("settings.subscription.featureCommunity"),
  ]);

  const registeredSections = $derived(getRegisteredSettingsSections());
  // `?tab=` lets the profile menu deep-link straight to a tab.
  const requestedTab = page.url.searchParams.get("tab") ?? "";
  let activeTab = $state<string>(requestedTab || "profile");
  const visibleTabs = $derived(
    registeredSections.filter(
      (sec) => sec.id !== "subscription" || pro.status?.signedIn,
    ),
  );
  const activeCustomSection = $derived(
    registeredSections.find((s) => s.id === activeTab && s.component),
  );

  // Features runtime toggles (A-03 / P14)
  let featureFlags = $state<FeatureToggleItem[]>([]);
  let featuresLoading = $state(false);
  let togglingFeature = $state<string | null>(null);

  async function loadFeatures() {
    featuresLoading = true;
    try {
      featureFlags = await listFeatureFlags();
    } catch (err) {
      showToast(errorText(err), "error");
    } finally {
      featuresLoading = false;
    }
  }

  async function handleToggleFeature(item: FeatureToggleItem) {
    if (item.locked) return;
    togglingFeature = item.key;
    const targetState = !item.enabled;
    try {
      const updated = await setFeatureFlag(item.key, targetState);
      featureFlags = featureFlags.map((f) =>
        f.key === updated.key ? updated : f,
      );
      showToast(
        targetState
          ? t("settings.features.toastEnabled", { key: item.key })
          : t("settings.features.toastDisabled", { key: item.key }),
        "success",
      );
    } catch (err) {
      showToast(errorText(err), "error");
    } finally {
      togglingFeature = null;
    }
  }

  $effect(() => {
    if (activeTab === "features") {
      void loadFeatures();
    }
  });

  // Subscription only makes sense once the user has a product account (Cloud): a purely local
  // vault has nothing to subscribe to. Hidden until sign-in, shown for both free-cloud and Pro.
  $effect(() => {
    if (activeTab === "subscription" && pro.status && !pro.status.signedIn)
      activeTab = "profile";
  });

  const updater = getUpdater();
  const downloadPercent = $derived(
    updater.progress.total
      ? Math.round((updater.progress.downloaded / updater.progress.total) * 100)
      : null,
  );

  // Profile (Free plan: display name + preset avatar)
  const profile = getProfile();
  const appearance = getAppearance();
  let profileName = $state(profile.name);
  let profileAvatar = $state(profile.avatar);
  const profileDirty = $derived(
    profileName.trim() !== profile.name || profileAvatar !== profile.avatar,
  );

  function handleSaveProfile(e: Event) {
    e.preventDefault();
    saveProfile({ name: profileName, avatar: profileAvatar });
    profileName = profile.name;
    showToast(t("settings.profile.saved"), "success");
  }

  // Master password change (re-keys the encrypted database)
  let currentPassword = $state("");
  let newPassword = $state("");
  let confirmPassword = $state("");
  let showPasswords = $state(false);
  let isChangingPassword = $state(false);

  // Audit Logs Setting
  let maxAuditRecords = $state(1000);

  onMount(() => {
    try {
      const stored = localStorage.getItem("caf_max_audit_records");
      if (stored) maxAuditRecords = parseInt(stored, 10) || 1000;
    } catch {}
    getPerformancePrefs()
      .then((prefs) => {
        gpuAcceleration = prefs.gpuAcceleration ?? false;
        backgroundMemorySaving = prefs.backgroundMemorySaving ?? true;
        scrollbackLines = prefs.scrollbackLines ?? 5000;
        inactiveSessionSleep = prefs.inactiveSessionSleep ?? true;
        lowPowerMode = prefs.lowPowerMode ?? false;
      })
      .catch(() => {}); // browser preview: no backend, keep default
    loadScheduler();
  });

  // Performance preferences state
  let gpuAcceleration = $state(false);
  let backgroundMemorySaving = $state(true);
  let scrollbackLines = $state(5000);
  let inactiveSessionSleep = $state(true);
  let lowPowerMode = $state(false);
  let isSavingPerformance = $state(false);

  async function saveAllPerformancePrefs(
    partial: Partial<PerformancePrefs>,
    isGpuChange = false,
  ) {
    isSavingPerformance = true;
    const updated: PerformancePrefs = {
      gpuAcceleration: partial.gpuAcceleration ?? gpuAcceleration,
      backgroundMemorySaving:
        partial.backgroundMemorySaving ?? backgroundMemorySaving,
      scrollbackLines: partial.scrollbackLines ?? scrollbackLines,
      inactiveSessionSleep:
        partial.inactiveSessionSleep ?? inactiveSessionSleep,
      lowPowerMode: partial.lowPowerMode ?? lowPowerMode,
    };
    try {
      await setPerformancePrefs(updated);
      gpuAcceleration = updated.gpuAcceleration;
      backgroundMemorySaving = updated.backgroundMemorySaving;
      scrollbackLines = updated.scrollbackLines;
      inactiveSessionSleep = updated.inactiveSessionSleep;
      lowPowerMode = updated.lowPowerMode;
      if (!isGpuChange) {
        showToast(t("settings.performance.saved"), "success");
      }
    } catch (err) {
      showToast(
        t("settings.performance.saveFailed", { error: errorText(err) }),
        "error",
      );
      return;
    } finally {
      isSavingPerformance = false;
    }

    if (isGpuChange) {
      const restart = await confirmModal(
        t("settings.performance.restartBody"),
        t("settings.performance.restartTitle"),
        false,
        t("settings.performance.restartNow"),
        t("settings.performance.later"),
      );
      if (restart) await relaunch();
    }
  }

  function handleSaveAuditSettings(e: Event) {
    e.preventDefault();
    try {
      localStorage.setItem(
        "caf_max_audit_records",
        maxAuditRecords.toString(),
      );
      showToast(
        t("settings.audit.saved", { count: maxAuditRecords }),
        "success",
      );
    } catch {
      showToast(t("settings.audit.saveFailed"), "error");
    }
  }

  let backupPassphrase = $state("");
  let showBackupPassphrase = $state(false);
  let backupMsg = $state("");
  let backupMsgKind = $state<"success" | "error">("success");
  let restorePassphrase = $state("");
  let showRestorePassphrase = $state(false);
  let restoreMsg = $state("");
  let restoreMsgKind = $state<"success" | "error">("success");
  let lastSuccessfulBackupTime = $state<string | null>(null);
  let backupFolder = $state("");
  let backupRetention = $state(5);

  async function handleExport(e: Event) {
    e.preventDefault();
    if (backupPassphrase.length < 8) {
      showToast(t("settings.backup.errPassphrase"), "error");
      return;
    }

    try {
      showToast(t("settings.backup.creating"), "info");
      const data = await exportEncryptedBackup(backupPassphrase);

      const blob = new Blob([new Uint8Array(data)], {
        type: "application/octet-stream",
      });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${APP_CONFIG.slug}-backup-${new Date().toISOString().split("T")[0]}.catb`;
      a.click();
      URL.revokeObjectURL(url);

      lastSuccessfulBackupTime = new Date().toLocaleTimeString();
      showToast(t("settings.backup.savedToast"), "success");
      backupPassphrase = "";
    } catch (err: any) {
      showToast(err?.message || t("settings.backup.exportFailed"), "error");
    }
  }

  async function handleImport(e: Event) {
    e.preventDefault();
    if (restorePassphrase.length < 8) {
      showToast(t("settings.backup.errPassphrase"), "error");
      return;
    }

    try {
      const input = document.createElement("input");
      input.type = "file";
      input.accept = ".catb,.enc,.txt,.bin";
      input.onchange = async () => {
        const file = input.files?.[0];
        if (!file) return;

        showToast(t("settings.backup.importing"), "info");

        const reader = new FileReader();
        reader.onload = async (event) => {
          try {
            const buffer = event.target?.result as ArrayBuffer;
            const bytes = Array.from(new Uint8Array(buffer));
            await importEncryptedBackup(bytes, restorePassphrase);
            showToast(t("settings.backup.restored"), "success");
            restorePassphrase = "";
          } catch (err: any) {
            showToast(
              err?.message || t("settings.backup.restoreFailed"),
              "error",
            );
          }
        };
        reader.readAsArrayBuffer(file);
      };
      input.click();
    } catch (err: any) {
      showToast(err?.message || t("settings.backup.restoreFailed"), "error");
    }
  }

  let schedulerJobs = $state<JobStatusDto[]>([]);
  let schedulerHistory = $state<JobRunRecord[]>([]);
  let desktopSettings = $state<SchedulerDesktopSettings>({
    close_to_tray: false,
    start_at_login: false,
  });
  let editingJobKey = $state<string | null>(null);
  let editScheduleVal = $state("");
  let isRunningJob = $state<string | null>(null);

  async function loadScheduler() {
    try {
      schedulerJobs = await listJobs();
      schedulerHistory = await getHistory(null, 50);
      desktopSettings = await getDesktopSettings();
    } catch {}
  }

  async function handleToggleJob(job: JobStatusDto) {
    try {
      await setJobEnabled(job.key, !job.enabled);
      await loadScheduler();
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  async function handleSaveSchedule(key: string) {
    try {
      await updateSchedule(key, editScheduleVal);
      editingJobKey = null;
      showToast(t("settings.schedules.scheduleUpdated"), "success");
      await loadScheduler();
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  async function handleRunNow(key: string) {
    isRunningJob = key;
    try {
      await runJobNow(key);
      showToast(t("settings.schedules.jobTriggered"), "success");
      await loadScheduler();
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      isRunningJob = null;
    }
  }

  async function handleDesktopChange(
    closeToTray: boolean,
    startAtLogin: boolean,
  ) {
    desktopSettings = {
      close_to_tray: closeToTray,
      start_at_login: startAtLogin,
    };
    try {
      await setDesktopSettings(desktopSettings);
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  // Integrations state & handlers (P09)
  let integrationsList = $state<IntegrationStatusDto[]>([]);
  let outboxItems = $state<OutboxItem[]>([]);
  let requestLogs = $state<IntegrationRequestLogRecord[]>([]);
  let editingSecretKey = $state<string | null>(null);
  let secretInputVal = $state("");
  let testingKey = $state<string | null>(null);
  let isFlushingOutbox = $state(false);

  async function loadIntegrations() {
    try {
      integrationsList = await listIntegrations();
      outboxItems = await getOutboxItems(null, 50);
      requestLogs = await getIntegrationLogs(null, 50);
    } catch {
      // silent catch if not permitted or locked
    }
  }

  $effect(() => {
    if (activeTab === "integrations") {
      void loadIntegrations();
    }
  });

  async function handleSaveSecret(key: string) {
    try {
      await setIntegrationSecret(key, secretInputVal);
      secretInputVal = "";
      editingSecretKey = null;
      showToast(t("settings.integrations.secretSaved"), "success");
      await loadIntegrations();
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  async function handleDeleteSecret(key: string) {
    try {
      await deleteIntegrationSecret(key);
      showToast(t("settings.integrations.secretDeleted"), "success");
      await loadIntegrations();
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  async function handleTestConnection(key: string) {
    testingKey = key;
    try {
      const res = await testIntegrationConnection(key);
      if (res.success) {
        showToast(
          t("settings.integrations.testSuccess", {
            ms: res.duration_ms,
            msg: res.message,
          }),
          "success",
        );
      } else {
        showToast(
          t("settings.integrations.testFailed", { msg: res.message }),
          "error",
        );
      }
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      testingKey = null;
    }
  }

  async function handleFlushOutbox() {
    isFlushingOutbox = true;
    try {
      const res = await flushOutboxNow();
      showToast(
        t("settings.integrations.flushed", {
          succeeded: res.succeeded,
          failed: res.failed,
          expired: res.expired,
          dead_lettered: res.dead_lettered,
        }),
        "success",
      );
      await loadIntegrations();
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      isFlushingOutbox = false;
    }
  }

  async function handleChangeMasterPassword(e: Event) {
    e.preventDefault();
    if (newPassword.length < MIN_VAULT_PASSWORD_LEN) {
      showToast(
        t("settings.security.errMin", { min: MIN_VAULT_PASSWORD_LEN }),
        "error",
      );
      return;
    }
    if (newPassword !== confirmPassword) {
      showToast(t("settings.security.errMismatch"), "error");
      return;
    }
    isChangingPassword = true;
    try {
      await changeMasterPassword(currentPassword, newPassword);
      currentPassword = "";
      newPassword = "";
      confirmPassword = "";
      const restartNow = await confirmModal(
        t("settings.security.changedConfirm"),
        t("settings.security.changedTitle"),
        false,
        t("settings.security.restartNow"),
        t("settings.security.later"),
      );
      if (restartNow) {
        await relaunch();
        return;
      }
      showToast(t("settings.security.changedToast"), "success");
    } catch (err) {
      showToast(errorText(err), "error");
    } finally {
      isChangingPassword = false;
    }
  }

  // ---- Data Import / Export (P10) -------------------------------------------
  import {
    listEntities,
    getEntityTemplate,
    exportEntityData,
    parseImportFile,
    previewImportData,
    executeImport,
    type EntityDefinition,
    type ExportResult,
    type ImportFileInfo,
    type ImportPreview,
    type ImportExecutionReport,
    type ImportMode,
    type ImportStrategy,
  } from "$lib/api/dataIo";

  let entitiesList = $state<EntityDefinition[]>([]);
  let selectedEntityKey = $state("notes");
  let exportFormat = $state("csv");
  let exportingEntity = $state(false);
  let lastExportResult = $state<ExportResult | null>(null);

  let importFormat = $state("csv");
  let importMode = $state<ImportMode>("insert_only");
  let importStrategy = $state<ImportStrategy>("skip_invalid");
  let importDataBytes = $state<Uint8Array | null>(null);
  let importFileInfo = $state<ImportFileInfo | null>(null);
  let importMapping = $state<Record<string, string>>({});
  let importPreview = $state<ImportPreview | null>(null);
  let importExecutionReport = $state<ImportExecutionReport | null>(null);
  let parsingFile = $state(false);
  let previewingImport = $state(false);
  let executingImport = $state(false);

  async function loadDataIo() {
    try {
      entitiesList = await listEntities();
      if (
        entitiesList.length > 0 &&
        !entitiesList.some((e) => e.key === selectedEntityKey)
      ) {
        selectedEntityKey = entitiesList[0].key;
      }
    } catch {
      // silent
    }
  }

  $effect(() => {
    if (activeTab === "dataIo") {
      void loadDataIo();
    }
  });

  async function handleExportEntityData() {
    exportingEntity = true;
    try {
      lastExportResult = await exportEntityData(
        selectedEntityKey,
        exportFormat,
      );
      showToast(
        t("settings.dataIo.exportSuccess", {
          count: lastExportResult.row_count,
          path: lastExportResult.file_path,
        }),
        "success",
      );
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      exportingEntity = false;
    }
  }

  async function handleDownloadTemplate(format: string) {
    try {
      const bytes = await getEntityTemplate(selectedEntityKey, format);
      const mime =
        format === "json"
          ? "application/json"
          : format === "csv"
            ? "text/csv"
            : "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
      const blob = new Blob([new Uint8Array(bytes)], { type: mime });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${selectedEntityKey}_template.${format}`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err: any) {
      showToast(errorText(err), "error");
    }
  }

  async function handleFileSelect(e: Event) {
    const target = e.target as HTMLInputElement;
    if (!target.files || target.files.length === 0) return;
    const file = target.files[0];
    const ext = file.name.split(".").pop()?.toLowerCase() ?? "csv";
    importFormat = ext === "xlsx" ? "xlsx" : ext === "json" ? "json" : "csv";

    parsingFile = true;
    try {
      const buffer = await file.arrayBuffer();
      importDataBytes = new Uint8Array(buffer);
      importFileInfo = await parseImportFile(
        selectedEntityKey,
        importFormat,
        importDataBytes,
      );
      importMapping = { ...importFileInfo.suggested_mapping };
      importPreview = null;
      importExecutionReport = null;
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      parsingFile = false;
    }
  }

  async function handleDryRun() {
    if (!importDataBytes) return;
    previewingImport = true;
    try {
      importPreview = await previewImportData(
        selectedEntityKey,
        importFormat,
        importDataBytes,
        importMapping,
        importMode,
      );
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      previewingImport = false;
    }
  }

  async function handleExecuteImport() {
    if (!importDataBytes) return;
    executingImport = true;
    try {
      importExecutionReport = await executeImport(
        selectedEntityKey,
        importFormat,
        importDataBytes,
        importMapping,
        importMode,
        importStrategy,
      );
      showToast(
        t("settings.dataIo.importResultSuccess", {
          inserted: importExecutionReport.inserted,
          updated: importExecutionReport.updated,
          skipped: importExecutionReport.skipped,
        }),
        "success",
      );
    } catch (err: any) {
      showToast(errorText(err), "error");
    } finally {
      executingImport = false;
    }
  }

  function handleDownloadFailedCsv() {
    if (!importExecutionReport?.failed_rows_csv) return;
    const blob = new Blob([importExecutionReport.failed_rows_csv], {
      type: "text/csv",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${selectedEntityKey}_failed_rows.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }
</script>

<div class="max-w-5xl mx-auto space-y-6">
  <PageHeader
    icon={[
      "M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z",
      "M15 12a3 3 0 11-6 0 3 3 0 016 0z",
    ]}
    accent="cyan"
    title={t("settings.title")}
    subtitle={t("settings.subtitle")}
  />

  <!-- Settings Tabs -->
  <div
    class="border-b border-[var(--ca-border)] flex gap-4 overflow-x-auto"
    role="tablist"
  >
    {#each visibleTabs as sec (sec.id)}
      <button
        role="tab"
        aria-selected={activeTab === sec.id}
        onclick={() => (activeTab = sec.id)}
        class="pb-3 whitespace-nowrap text-sm font-medium transition-colors border-b-2 {activeTab ===
        sec.id
          ? 'border-[var(--ca-brand)] text-[var(--ca-text-primary)] font-semibold'
          : 'border-transparent text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)]'}"
      >
        {t(`settings.tabs.${sec.id}`) || sec.labelId}
      </button>
    {/each}
  </div>

  {#if activeTab === "profile"}
    <div class="{CARD} space-y-6">
      <div class="flex items-center gap-4">
        <ProfileAvatar
          avatar={profileAvatar}
          name={profileName}
          size={56}
          pro={profile.plan === "pro"}
        />
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <h2
              class="text-lg font-semibold text-[var(--ca-text-primary)] truncate"
            >
              {profileName.trim() || profile.name}
            </h2>
            <span
              class="text-[10px] font-semibold tracking-wider px-1.5 py-0.5 rounded border border-[var(--ca-border)] text-[var(--ca-text-secondary)] uppercase"
              >{profile.plan === "pro"
                ? t("profileMenu.planPro")
                : t("profileMenu.planFree")}</span
            >
          </div>
          <p class="{MUTED} text-sm">{t("settings.profile.localNote")}</p>
        </div>
      </div>

      <form onsubmit={handleSaveProfile} class="space-y-5 max-w-md">
        <div>
          <label for="profile-name" class={LABEL}
            >{t("settings.profile.displayName")}</label
          >
          <input
            id="profile-name"
            type="text"
            maxlength="48"
            bind:value={profileName}
            placeholder={"User"}
            class={INPUT}
          />
        </div>
        <div>
          <span class="{LABEL_BASE} mb-2">{t("settings.profile.picture")}</span>
          <AvatarPicker bind:value={profileAvatar} size={40} />
        </div>
        <button
          type="submit"
          disabled={!profileDirty}
          class="px-4 py-2 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-40 disabled:hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] text-sm font-medium rounded-md transition-colors shadow-sm"
        >
          {t("settings.profile.save")}
        </button>
      </form>

      <div
        class="pt-5 border-t border-[var(--ca-border)] flex items-center justify-between gap-4"
      >
        <div>
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.profile.masterPassword")}
          </p>
          <p class="text-xs {MUTED}">
            {t("settings.profile.masterPasswordBody")}
          </p>
        </div>
        <button
          onclick={() => (activeTab = "security")}
          class="px-3 py-1.5 text-xs font-medium rounded-md border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
        >
          {t("settings.profile.changeMasterPassword")}
        </button>
      </div>
    </div>

    <!-- PRO Ambient Underglow Lighting Card -->
    <AmbientSettingsCard defaultAccent="#64748b" appName="CAFramework" />
  {:else if activeTab === "updates"}
    <div class="{CARD} space-y-4">
      <div class="flex flex-wrap justify-between items-center gap-4">
        <div>
          <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
            {t("settings.updates.title")}
          </h2>
          <p class="{MUTED} text-sm">
            {t("settings.updates.current")}
            <span class="font-mono text-[var(--ca-brand)]"
              >v{APP_VERSION}</span
            >
          </p>
        </div>
        {#if updater.status === "available"}
          <button
            onclick={installUpdate}
            class="px-4 py-2 bg-[var(--ca-success)] hover:bg-[var(--ca-success)]/90 text-white text-sm font-medium rounded-md transition-colors shadow-sm"
          >
            {t("settings.updates.install")}
          </button>
        {:else}
          <button
            onclick={() => checkForUpdates()}
            disabled={updater.status === "checking" ||
              updater.status === "downloading"}
            class="px-4 py-2 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-60 text-[var(--ca-brand-contrast)] text-sm font-medium rounded-md transition-colors flex items-center gap-2 shadow-sm"
          >
            {#if updater.status === "checking"}
              <svg class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24"
                ><circle
                  class="opacity-25"
                  cx="12"
                  cy="12"
                  r="10"
                  stroke="currentColor"
                  stroke-width="4"
                ></circle><path
                  class="opacity-75"
                  fill="currentColor"
                  d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"
                ></path></svg
              >
              {t("settings.updates.checking")}
            {:else}
              {t("settings.updates.check")}
            {/if}
          </button>
        {/if}
      </div>

      {#if updater.status === "up-to-date"}
        <div
          class="flex items-center gap-2 p-3 rounded-md bg-[var(--ca-success)]/10 border border-[var(--ca-success)]/30 text-[var(--ca-success)] text-sm"
        >
          <svg
            class="w-4 h-4 shrink-0"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
            ><path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M5 13l4 4L19 7"
            /></svg
          >
          {t("settings.updates.latest", { version: APP_VERSION })}
        </div>
      {:else if updater.status === "available"}
        <div
          class="p-3 rounded-md bg-[var(--ca-brand)]/10 border border-[var(--ca-brand)]/30 text-[var(--ca-brand)] text-sm"
        >
          {t("settings.updates.available", { version: updater.version })}
          <a
            href={releaseNotesUrl(updater.version)}
            class="underline underline-offset-2 hover:text-[var(--ca-brand)]"
            >{t("settings.updates.readChangelog")}</a
          >
        </div>
      {:else if updater.status === "downloading"}
        <div
          class="p-3 rounded-md bg-[var(--ca-brand)]/10 border border-[var(--ca-brand)]/30 text-[var(--ca-brand)] text-sm"
        >
          {t("settings.updates.downloading", {
            version: updater.version,
            progress:
              downloadPercent === null ? "..." : ` (${downloadPercent}%)`,
          })}
        </div>
      {:else if updater.status === "error"}
        <div
          class="p-3 rounded-md bg-[var(--ca-danger)]/10 border border-[var(--ca-danger)]/30 text-[var(--ca-danger)] text-sm"
        >
          {updater.error}
        </div>
      {/if}
    </div>
  {:else if activeTab === "features"}
    <div class="{CARD} space-y-6">
      <div class="flex items-start justify-between gap-4">
        <div>
          <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
            {t("settings.features.title")}
          </h2>
          <p class="{MUTED} text-sm mt-1">{t("settings.features.subtitle")}</p>
        </div>
        <button
          type="button"
          onclick={() => void loadFeatures()}
          disabled={featuresLoading}
          class="px-3 py-1.5 text-xs font-medium rounded-lg border border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)] transition-colors text-[var(--ca-text-secondary)] cursor-pointer"
        >
          {t("common.refresh")}
        </button>
      </div>

      {#if featuresLoading && featureFlags.length === 0}
        <div class="py-12 text-center {MUTED} text-sm">
          {t("common.loading")}
        </div>
      {:else if featureFlags.length === 0}
        <div class="py-12 text-center {MUTED} text-sm">
          {t("settings.features.empty")}
        </div>
      {:else}
        <div class="space-y-3">
          {#each featureFlags as item (item.key)}
            <div
              class="{SUBCARD} flex items-start justify-between gap-4 transition-colors"
            >
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2 flex-wrap">
                  <p
                    class="text-sm font-semibold text-[var(--ca-text-primary)]"
                  >
                    {intlLocale() === "id" ? item.labelId : item.labelEn}
                  </p>
                  <code
                    class="text-xs px-1.5 py-0.5 rounded bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)] font-mono"
                  >
                    {item.key}
                  </code>
                  {#if item.locked}
                    <span
                      class="text-[10px] font-semibold tracking-wider px-2 py-0.5 rounded bg-[var(--ca-warning)]/10 text-[var(--ca-warning)] border border-[var(--ca-warning)]/30 uppercase"
                    >
                      {t("settings.features.lockedBadge")}
                    </span>
                  {/if}
                  {#if !item.isCompiled}
                    <span
                      class="text-[10px] font-semibold tracking-wider px-2 py-0.5 rounded bg-[var(--ca-border-strong)]/10 text-[var(--ca-text-muted)] border border-[var(--ca-border-strong)]/30 uppercase"
                    >
                      {t("settings.features.uncompiledBadge")}
                    </span>
                  {/if}
                </div>
                <p class="{MUTED} text-xs mt-1.5 leading-relaxed">
                  {intlLocale() === "id"
                    ? item.descriptionId
                    : item.descriptionEn}
                </p>
                {#if item.locked_reason}
                  <p
                    class="text-xs text-[var(--ca-warning)] mt-1 flex items-center gap-1"
                  >
                    <span class="font-medium"
                      >{t("settings.features.lockedReasonLabel")}:</span
                    >
                    {item.locked_reason}
                  </p>
                {/if}
              </div>

              <div class="flex items-center gap-3 shrink-0 pt-0.5">
                <button
                  type="button"
                  role="switch"
                  aria-checked={item.enabled}
                  aria-label={intlLocale() === "id"
                    ? item.labelId
                    : item.labelEn}
                  disabled={item.locked ||
                    !item.isCompiled ||
                    togglingFeature === item.key}
                  onclick={() => void handleToggleFeature(item)}
                  class="relative shrink-0 w-11 h-6 rounded-full transition-colors {item.enabled &&
                  item.isCompiled
                    ? 'bg-[var(--ca-brand)]'
                    : 'bg-[var(--ca-surface-subtle)]'} {item.locked ||
                  !item.isCompiled
                    ? 'opacity-50 cursor-not-allowed'
                    : 'cursor-pointer'}"
                >
                  <span
                    class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {item.enabled &&
                    item.isCompiled
                      ? 'translate-x-5'
                      : ''}"
                  ></span>
                </button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {:else if activeTab === "ai"}
    <div class="{CARD} space-y-4">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.ai.title")}
        </h2>
        <p class="{MUTED} text-sm">{t("settings.ai.subtitle")}</p>
      </div>
      <AiSettingsForm />
    </div>
  {:else if activeTab === "subscription"}
    <div class="{CARD} space-y-6">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.subscription.title")}
        </h2>
        <p class="{MUTED} text-sm mt-1">
          {t("settings.subscription.subtitle")}
        </p>
      </div>

      <!-- Pro account on this device -->
      <div class="{SUBCARD} space-y-3">
        {#if !pro.status?.signedIn}
          <div
            class="flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          >
            <div>
              <p class="text-sm font-semibold text-[var(--ca-text-primary)]">
                {t("pro.account.title")}
              </p>
              <p class="text-xs {MUTED} mt-0.5">
                {t("pro.account.signedOutBody")}
              </p>
            </div>
            <button
              type="button"
              onclick={() => (showProLogin = true)}
              class="px-4 py-2 rounded-md text-sm font-semibold bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] shadow-sm transition-colors shrink-0"
            >
              {t("pro.account.signInOrRegister")}
            </button>
          </div>
        {:else}
          <div
            class="flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          >
            <div class="min-w-0">
              <p
                class="text-sm font-semibold text-[var(--ca-text-primary)] truncate"
              >
                {pro.status.account?.name || pro.status.account?.email}
              </p>
              <p class="text-xs {MUTED} truncate">
                {pro.status.account?.email}
              </p>
              {#if proState}
                <span
                  class="inline-block mt-1.5 text-[11px] font-semibold px-2 py-0.5 rounded-full border {TONE[
                    proState.tone
                  ]}">{proState.text}</span
                >
              {/if}
            </div>
            <div class="flex flex-wrap gap-2 shrink-0">
              <button
                type="button"
                onclick={runProSync}
                disabled={proBusy || pro.syncing}
                class={SMALL_BUTTON}
              >
                {pro.syncing ? t("pro.account.syncing") : t("pro.account.sync")}
              </button>
              <button
                type="button"
                onclick={loadProDevices}
                class={SMALL_BUTTON}>{t("pro.account.devices")}</button
              >
              <button
                type="button"
                onclick={signOutPro}
                class="px-3 py-1.5 text-xs font-medium rounded-md border border-[var(--ca-danger)] text-[var(--ca-danger)] hover:bg-[var(--ca-danger)]/90 transition-colors"
              >
                {t("pro.account.signOut")}
              </button>
            </div>
          </div>
          {#if pro.status.lastSyncAt}
            <p class="text-[11px] text-[var(--ca-text-muted)]">
              {t("pro.account.lastSync", {
                time: formatProTime(pro.status.lastSyncAt),
              })}
            </p>
          {/if}
          {#if proDevices}
            {#if proDeviceLimit}
              <p class="text-xs {MUTED}">
                {t("pro.account.deviceUsage", {
                  used: proDevices.length,
                  limit: proDeviceLimit,
                })}
              </p>
            {/if}
            {#if proDevices.length === 0}
              <p class="text-xs {MUTED}">{t("pro.devices.empty")}</p>
            {:else}
              <ul
                class="divide-y divide-[var(--ca-border)] border border-[var(--ca-border)] rounded-md bg-[var(--ca-surface)]"
              >
                {#each proDevices as device (device.id)}
                  <li
                    class="flex items-center justify-between gap-3 px-3 py-2 text-xs"
                  >
                    <div class="min-w-0">
                      <p
                        class="font-medium text-[var(--ca-text-primary)] truncate"
                      >
                        {device.name}
                        {#if device.current}<span
                            class="ml-1.5 text-[10px] px-1.5 py-px rounded-full {TONE.sky} border"
                            >{t("pro.devices.thisDevice")}</span
                          >{/if}
                      </p>
                      <p class="text-[var(--ca-text-muted)] truncate">
                        {device.os} · v{device.clientVersion} · {t(
                          "pro.devices.lastSeen",
                          { time: formatProTime(device.lastSeenAt) },
                        )}
                      </p>
                    </div>
                    {#if !device.current}
                      <button
                        type="button"
                        onclick={() => removeProDevice(device.id)}
                        class="text-[var(--ca-danger)] hover:underline shrink-0"
                        >{t("pro.devices.remove")}</button
                      >
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}
          {/if}
        {/if}
      </div>

      {#if pro.isPro}
        <!-- Active Pro / Lifetime Billing Overview (No need to show upgrade pricing cards) -->
        <div
          class="rounded-xl border border-[var(--ca-brand)]/40 bg-linear-to-br from-[var(--ca-brand)]/10 via-[var(--ca-surface-elevated)] to-transparent p-6 space-y-5"
        >
          <div
            class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-[var(--ca-border)]"
          >
            <div>
              <div class="flex items-center gap-2">
                <span
                  class="text-xs font-bold uppercase tracking-wider text-[var(--ca-brand)]"
                  >Current Plan</span
                >
                <span
                  class="px-2 py-0.5 rounded-full text-[10px] font-bold bg-[var(--ca-success)]/20 text-[var(--ca-success)] border border-[var(--ca-success)]/30"
                >
                  ACTIVE
                </span>
              </div>
              <h3
                class="text-xl font-bold text-[var(--ca-text-primary)] mt-1"
              >
                {APP_CONFIG.name} Pro
              </h3>
              <p class="text-xs text-[var(--ca-text-muted)] mt-0.5">
                Zero-knowledge encrypted cloud synchronization & AI Copilot
                active.
              </p>
            </div>
            <div class="text-right sm:text-right shrink-0">
              <span
                class="text-2xl font-black text-[var(--ca-text-primary)]"
              >
                {pro.status?.license?.currentPeriodEnd
                  ? formatProDate(pro.status.license.currentPeriodEnd)
                  : "—"}
              </span>
              <p
                class="text-[11px] text-[var(--ca-success)] font-medium"
              >
                {pro.status?.license?.tier ?? "pro"}
              </p>
            </div>
          </div>

          <!-- Billing Info Grid -->
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 text-xs">
            <div
              class="bg-white/60 rounded-lg p-3 border border-[var(--ca-border)]"
            >
              <span
                class="text-[var(--ca-text-muted)] block text-[11px]"
                >Customer Account</span
              >
              <span
                class="font-semibold text-[var(--ca-text-primary)] block mt-0.5 truncate"
                >{pro.status?.account?.email || "Registered User"}</span
              >
            </div>
            <div
              class="bg-white/60 rounded-lg p-3 border border-[var(--ca-border)]"
            >
              <span
                class="text-[var(--ca-text-muted)] block text-[11px]"
                >Device Seats</span
              >
              <span
                class="font-semibold text-[var(--ca-text-primary)] block mt-0.5"
              >
                {proDevices ? proDevices.length : 1} / {proDeviceLimit || 5} Devices
                Used
              </span>
            </div>
            <div
              class="bg-white/60 rounded-lg p-3 border border-[var(--ca-border)]"
            >
              <span
                class="text-[var(--ca-text-muted)] block text-[11px]"
                >License Signature</span
              >
              <span
                class="font-mono text-[var(--ca-text-primary)] block mt-0.5 truncate"
              >
                Ed25519 v1 (Verified Offline)
              </span>
            </div>
          </div>

          <!-- Active Features Checklist -->
          <div class="pt-2">
            <p
              class="text-xs font-semibold text-[var(--ca-text-primary)] mb-2"
            >
              Entitlements & Included Features:
            </p>
            <div
              class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs text-[var(--ca-text-secondary)]"
            >
              <div class="flex items-center gap-2">
                <svg
                  class="w-4 h-4 text-[var(--ca-success)] shrink-0"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                  ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M5 13l4 4L19 7"
                  /></svg
                >
                <span>End-to-end encrypted cloud sync</span>
              </div>
              <div class="flex items-center gap-2">
                <svg
                  class="w-4 h-4 text-[var(--ca-success)] shrink-0"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                  ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M5 13l4 4L19 7"
                  /></svg
                >
                <span>AI Ops Copilot & Prompt Studio</span>
              </div>
              <div class="flex items-center gap-2">
                <svg
                  class="w-4 h-4 text-[var(--ca-success)] shrink-0"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                  ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M5 13l4 4L19 7"
                  /></svg
                >
                <span>Team Session & Tag Sharing</span>
              </div>
              <div class="flex items-center gap-2">
                <svg
                  class="w-4 h-4 text-[var(--ca-success)] shrink-0"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                  ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M5 13l4 4L19 7"
                  /></svg
                >
                <span>Multi-Platform License (Desktop & Android)</span>
              </div>
            </div>
          </div>
        </div>
      {:else}
        <!-- Free / Community Tier: Offer Pro Upgrade options -->
        <div class="grid grid-cols-1 lg:grid-cols-2 gap-4 items-start">
          <!-- Community: what everyone has today -->
          <div class="{SUBCARD} space-y-2">
            <div class="flex items-center gap-2">
              <span class="font-semibold text-[var(--ca-text-primary)]"
                >{t("settings.subscription.freePlan")}</span
              >
              <span
                class="text-xs bg-[var(--ca-surface)] text-[var(--ca-text-secondary)] border border-[var(--ca-border)] px-2 py-0.5 rounded"
                >{t("settings.subscription.current")}</span
              >
            </div>
            <div class="text-2xl font-bold text-[var(--ca-text-primary)]">
              $0
            </div>
            <p class="{MUTED} text-xs leading-relaxed">
              {t("settings.subscription.freeBody")}
            </p>
          </div>

          <!-- Pro Upgrade -->
          <div
            class="rounded-lg border-2 border-[var(--ca-brand)]/50 bg-[var(--ca-brand)]/60 p-5 space-y-4"
          >
            <div class="flex items-center justify-between gap-2 flex-wrap">
              <span class="font-semibold text-[var(--ca-text-primary)]"
                >{t("settings.subscription.proPlan")}</span
              >
              <span
                class="text-[11px] font-bold px-2 py-0.5 rounded-full bg-[var(--ca-danger)] text-white"
              >
                {t("settings.subscription.introBadge", {
                  percent: PRO_PRICING.introDiscountPercent,
                  months: PRO_PRICING.introMonths,
                })}
              </span>
            </div>

            <div
              class="inline-flex p-0.5 rounded-lg border border-[var(--ca-border)] bg-[var(--ca-surface)] text-xs"
              role="group"
            >
              {#each ["monthly", "yearly"] as const as interval (interval)}
                <button
                  type="button"
                  aria-pressed={billing === interval}
                  onclick={() => (billing = interval)}
                  class="px-3 py-1 rounded-md font-medium transition-colors {billing ===
                  interval
                    ? 'bg-[var(--ca-brand)] text-[var(--ca-brand-contrast)]'
                    : 'text-[var(--ca-text-secondary)] hover:text-[var(--ca-text-primary)]'}"
                >
                  {t(`settings.subscription.${interval}`)}
                  {#if interval === "yearly"}
                    <span
                      class="ml-1 text-[10px] font-semibold {billing ===
                      'yearly'
                        ? 'text-[var(--ca-brand)]'
                        : 'text-[var(--ca-success)]'}"
                      >{t("settings.subscription.saveYearly", {
                        percent: PRO_PRICING.yearlyDiscountPercent,
                      })}</span
                    >
                  {/if}
                </button>
              {/each}
            </div>

            <div>
              <div class="flex items-baseline gap-2">
                <span class="text-sm text-[var(--ca-text-muted)] line-through"
                  >{formatUsd(PRO_PRICING[billing].list)}</span
                >
                <span
                  class="text-3xl font-bold text-[var(--ca-text-primary)]"
                  >{formatUsd(PRO_PRICING[billing].intro)}</span
                >
                <span class="text-sm text-[var(--ca-text-muted)]"
                  >{billing === "monthly"
                    ? t("settings.subscription.perMonth")
                    : t("settings.subscription.perYear")}</span
                >
              </div>
              <p class="text-xs {MUTED} mt-1">
                {#if billing === "monthly"}
                  {t("settings.subscription.monthlyThen", {
                    months: PRO_PRICING.introMonths,
                    price: formatUsd(PRO_PRICING.monthly.list),
                  })}
                {:else}
                  {t("settings.subscription.yearlyThen", {
                    perMonth: formatUsd(PRO_PRICING.yearly.intro / 12),
                    price: formatUsd(PRO_PRICING.yearly.list),
                  })}
                {/if}
              </p>
            </div>

            <ul
              class="space-y-1.5 text-xs text-[var(--ca-text-secondary)]"
            >
              {#each proFeatures as feature (feature)}
                <li class="flex items-start gap-2">
                  <svg
                    class="w-4 h-4 text-[var(--ca-success)] shrink-0"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                    ><path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M5 13l4 4L19 7"
                    /></svg
                  >
                  <span>{feature}</span>
                </li>
              {/each}
            </ul>

            <div class="flex flex-col sm:flex-row gap-2">
              {#if pro.serverAvailable === false}
                <button
                  disabled
                  class="flex-1 px-4 py-2 rounded-md text-sm font-semibold border border-[var(--ca-brand)]/40 text-[var(--ca-brand)]/70 cursor-not-allowed"
                  title={t("settings.subscription.comingSoon")}
                >
                  {t("settings.subscription.startTrial", {
                    days: PRO_PRICING.trialDays,
                  })}
                  <span class="block text-[10px] font-normal"
                    >{t("settings.subscription.comingSoon")}</span
                  >
                </button>
              {:else if !pro.status?.license}
                <!-- Signed out: opens Pro Login first. A license (trial or paid) hides the trial. -->
                <button
                  type="button"
                  onclick={startProTrial}
                  disabled={proBusy}
                  class="flex-1 px-4 py-2 rounded-md text-sm font-semibold border border-[var(--ca-brand)]/60 text-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/10 disabled:opacity-50 transition-colors"
                >
                  {t("settings.subscription.startTrial", {
                    days: PRO_PRICING.trialDays,
                  })}
                </button>
              {/if}
              <button
                type="button"
                onclick={() =>
                  openExternalUrl(pricingUrl(pro.status?.account?.id))}
                class="flex-1 inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-md text-sm font-semibold bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] shadow-sm transition-colors"
              >
                {t("settings.subscription.subscribe")}
                <svg
                  class="w-3.5 h-3.5"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                  aria-hidden="true"
                  ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"
                  /></svg
                >
              </button>
            </div>
            <p class="text-[11px] text-[var(--ca-text-muted)]">
              {t("settings.subscription.trialNote")}
            </p>
            {#if pro.status?.signedIn}
              <p class="text-[11px] text-[var(--ca-text-muted)]">
                {t("pro.account.checkoutHint")}
              </p>
            {/if}
          </div>
        </div>
      {/if}

      <div
        class="pt-4 border-t border-[var(--ca-border)] flex items-center justify-between gap-4"
      >
        <div>
          <p class="text-xs text-[var(--ca-text-primary)] font-medium">
            {t("settings.subscription.supportTitle")}
          </p>
          <p class="text-[11px] text-[var(--ca-text-muted)]">
            {t("settings.subscription.supportBody")}
          </p>
        </div>
        <a
          href={KOFI_URL}
          target="_blank"
          rel="noopener"
          class="inline-flex items-center gap-2 px-4 py-2 bg-[var(--ca-canvas)] hover:bg-[var(--ca-canvas)] text-white text-xs font-semibold rounded-lg transition-colors shrink-0"
        >
          <span>{t("contribution.donateVia")}</span>
        </a>
      </div>
    </div>
  {:else if activeTab === "security"}
    <div class="{CARD} space-y-4">
      <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
        {t("settings.security.title")}
      </h2>
      <p class="{MUTED} text-sm">{t("settings.security.subtitle")}</p>

      <form
        onsubmit={handleChangeMasterPassword}
        class="max-w-md space-y-4 pt-2"
      >
        <p class="text-xs {MUTED}">{t("settings.security.rekeyNote")}</p>
        <div>
          <label for="current-pass" class={LABEL}
            >{t("settings.security.current")}</label
          >
          <input
            id="current-pass"
            type={showPasswords ? "text" : "password"}
            required
            autocomplete="current-password"
            bind:value={currentPassword}
            class={INPUT}
          />
        </div>
        <div>
          <label for="new-pass" class={LABEL}
            >{t("settings.security.new", {
              min: MIN_VAULT_PASSWORD_LEN,
            })}</label
          >
          <input
            id="new-pass"
            type={showPasswords ? "text" : "password"}
            required
            minlength={MIN_VAULT_PASSWORD_LEN}
            autocomplete="new-password"
            bind:value={newPassword}
            class={INPUT}
          />
        </div>
        <div>
          <label for="confirm-pass" class={LABEL}
            >{t("settings.security.confirm")}</label
          >
          <input
            id="confirm-pass"
            type={showPasswords ? "text" : "password"}
            required
            minlength={MIN_VAULT_PASSWORD_LEN}
            autocomplete="new-password"
            bind:value={confirmPassword}
            class={INPUT}
          />
        </div>
        <label class="flex items-center gap-2 text-xs {MUTED}">
          <input type="checkbox" bind:checked={showPasswords} class="rounded" />
          {t("settings.security.showPasswords")}
        </label>
        <button
          type="submit"
          disabled={isChangingPassword}
          class="px-4 py-2 bg-[var(--ca-success)] hover:bg-[var(--ca-success)]/90 disabled:opacity-60 text-white text-sm font-medium rounded-md transition-colors"
        >
          {isChangingPassword
            ? t("settings.security.reencrypting")
            : t("settings.security.change")}
        </button>
      </form>

      <!-- Audit Trail Settings -->
      <div
        class="border-t border-[var(--ca-border)] pt-6 space-y-3"
      >
        <div>
          <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
            {t("settings.audit.title")}
          </h3>
          <p class="{MUTED} text-xs mt-1">{t("settings.audit.body")}</p>
        </div>
        <form
          onsubmit={handleSaveAuditSettings}
          class="flex items-end gap-4 max-w-sm"
        >
          <div class="flex-1">
            <label for="max-audit" class={LABEL}
              >{t("settings.audit.maxRecords")}</label
            >
            <input
              id="max-audit"
              type="number"
              min="100"
              max="50000"
              step="100"
              bind:value={maxAuditRecords}
              class={INPUT}
            />
          </div>
          <button
            type="submit"
            class="px-4 py-2 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] text-sm font-medium rounded-md transition-colors whitespace-nowrap"
          >
            {t("common.save")}
          </button>
        </form>
      </div>
    </div>
  {:else if activeTab === "backup"}
    <div class="{CARD} space-y-8">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.backup.title")}
        </h2>
        <p class="{MUTED} text-sm mt-1">{t("settings.backup.subtitle")}</p>
      </div>

      {#if lastSuccessfulBackupTime}
        <div
          class="p-3 bg-[var(--ca-brand)] border border-[var(--ca-brand)] rounded-md"
        >
          <p class="text-xs text-[var(--ca-brand)] font-medium">
            Last successful backup: {lastSuccessfulBackupTime}
          </p>
        </div>
      {/if}

      <div class="space-y-4">
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          Scheduled Backup & Retention
        </h3>
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 max-w-lg">
          <div>
            <label for="backup-folder" class={LABEL}
              >Backup Destination Folder</label
            >
            <input
              id="backup-folder"
              type="text"
              bind:value={backupFolder}
              class={INPUT}
            />
          </div>
          <div>
            <label for="backup-retention" class={LABEL}
              >Retention (Copies kept)</label
            >
            <input
              id="backup-retention"
              type="number"
              min="1"
              max="50"
              bind:value={backupRetention}
              class={INPUT}
            />
          </div>
        </div>
      </div>

      <hr class="border-[var(--ca-border)]" />

      <div class="space-y-4">
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.backup.exportTitle")}
        </h3>
        <p class="text-xs {MUTED}">{t("settings.backup.exportBody")}</p>
        <form onsubmit={handleExport} class="max-w-md space-y-4 pt-2">
          <div>
            <label for="backup-pass" class={LABEL}
              >{t("settings.backup.exportPassphrase")}</label
            >
            <div class="relative">
              <input
                id="backup-pass"
                type={showBackupPassphrase ? "text" : "password"}
                minlength="8"
                required
                bind:value={backupPassphrase}
                class="{INPUT} pr-10"
              />
              <button
                type="button"
                onclick={() => (showBackupPassphrase = !showBackupPassphrase)}
                class={EYE_BUTTON}
                aria-label={showBackupPassphrase
                  ? t("settings.backup.hidePassphrase")
                  : t("settings.backup.showPassphrase")}
                title={showBackupPassphrase
                  ? t("settings.backup.hidePassphrase")
                  : t("settings.backup.showPassphrase")}
              >
                {#if showBackupPassphrase}
                  <svg
                    class="w-4 h-4"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l3.59 3.59m0 0A9.953 9.953 0 0112 5c4.478 0 8.268 2.943 9.543 7a10.025 10.025 0 01-4.132 5.411m0 0L21 21"
                    />
                  </svg>
                {:else}
                  <svg
                    class="w-4 h-4"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                    />
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                    />
                  </svg>
                {/if}
              </button>
            </div>
          </div>
          {#if backupMsg}
            <p
              class="text-xs {backupMsgKind === 'success'
                ? 'text-[var(--ca-success)]'
                : 'text-[var(--ca-danger)]'}"
            >
              {backupMsg}
            </p>
          {/if}
          <button
            type="submit"
            class="px-4 py-2 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] text-sm font-medium rounded-md transition-colors"
          >
            {t("settings.backup.exportButton")}
          </button>
        </form>
      </div>

      <hr class="border-[var(--ca-border)]" />

      <div class="space-y-4">
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.backup.restoreTitle")}
        </h3>
        <p class="text-xs {MUTED}">{t("settings.backup.restoreBody")}</p>
        <form onsubmit={handleImport} class="max-w-md space-y-4 pt-2">
          <div>
            <label for="restore-pass" class={LABEL}
              >{t("settings.backup.restorePassphrase")}</label
            >
            <div class="relative">
              <input
                id="restore-pass"
                type={showRestorePassphrase ? "text" : "password"}
                required
                bind:value={restorePassphrase}
                class="{INPUT} pr-10"
              />
              <button
                type="button"
                onclick={() => (showRestorePassphrase = !showRestorePassphrase)}
                class={EYE_BUTTON}
                aria-label={showRestorePassphrase
                  ? t("settings.backup.hidePassphrase")
                  : t("settings.backup.showPassphrase")}
                title={showRestorePassphrase
                  ? t("settings.backup.hidePassphrase")
                  : t("settings.backup.showPassphrase")}
              >
                {#if showRestorePassphrase}
                  <svg
                    class="w-4 h-4"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l3.59 3.59m0 0A9.953 9.953 0 0112 5c4.478 0 8.268 2.943 9.543 7a10.025 10.025 0 01-4.132 5.411m0 0L21 21"
                    />
                  </svg>
                {:else}
                  <svg
                    class="w-4 h-4"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                    />
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                    />
                  </svg>
                {/if}
              </button>
            </div>
          </div>
          {#if restoreMsg}
            <p
              class="text-xs {restoreMsgKind === 'success'
                ? 'text-[var(--ca-success)]'
                : 'text-[var(--ca-danger)]'}"
            >
              {restoreMsg}
            </p>
          {/if}
          <button
            type="submit"
            class="px-4 py-2 bg-[var(--ca-warning)] hover:bg-[var(--ca-warning)]/90 text-white text-sm font-medium rounded-md transition-colors"
          >
            {t("settings.backup.restoreButton")}
          </button>
        </form>
      </div>
    </div>
  {:else if activeTab === "schedules"}
    <div class="{CARD} space-y-8">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.schedules.title")}
        </h2>
        <p class="text-xs {MUTED}">{t("settings.schedules.subtitle")}</p>
      </div>

      <!-- Desktop Tray & Start at Login -->
      <div class="{SUBCARD} space-y-4">
        <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">
          {t("settings.schedules.trayTitle")}
        </h3>
        <div class="flex flex-col sm:flex-row gap-4">
          <label class="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={desktopSettings.close_to_tray}
              onchange={(e) =>
                handleDesktopChange(
                  e.currentTarget.checked,
                  desktopSettings.start_at_login,
                )}
              class="rounded border-[var(--ca-border)] text-[var(--ca-brand)] focus:ring-[var(--ca-brand)]"
            />
            <span class="text-xs text-[var(--ca-text-primary)]"
              >{t("settings.schedules.closeToTray")}</span
            >
          </label>
          <label class="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={desktopSettings.start_at_login}
              onchange={(e) =>
                handleDesktopChange(
                  desktopSettings.close_to_tray,
                  e.currentTarget.checked,
                )}
              class="rounded border-[var(--ca-border)] text-[var(--ca-brand)] focus:ring-[var(--ca-brand)]"
            />
            <span class="text-xs text-[var(--ca-text-primary)]"
              >{t("settings.schedules.startAtLogin")}</span
            >
          </label>
        </div>
      </div>

      <!-- Registered Jobs -->
      <div class="space-y-4">
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.schedules.jobsTitle")}
        </h3>
        {#if schedulerJobs.length === 0}
          <p class="text-xs {MUTED}">{t("settings.schedules.noJobs")}</p>
        {:else}
          <div class="space-y-3">
            {#each schedulerJobs as job}
              <div
                class="{SUBCARD} flex flex-col md:flex-row md:items-center justify-between gap-4"
              >
                <div class="space-y-1 min-w-0">
                  <div class="flex items-center gap-2">
                    <span
                      class="font-medium text-sm text-[var(--ca-text-primary)]"
                    >
                      {intlLocale() === "id" ? job.title_id : job.title_en}
                    </span>
                    <span
                      class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[var(--ca-surface-elevated)] text-[var(--ca-text-secondary)]"
                    >
                      {job.key}
                    </span>
                    {#if job.enabled}
                      <span
                        class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--ca-success)] text-[var(--ca-success)] font-medium"
                      >
                        {t("settings.schedules.enabled")}
                      </span>
                    {:else}
                      <span
                        class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--ca-surface-subtle)] text-[var(--ca-text-muted)] font-medium"
                      >
                        {t("settings.schedules.disabled")}
                      </span>
                    {/if}
                  </div>
                  <p class="text-xs text-[var(--ca-text-secondary)]">
                    <span class="font-mono text-[var(--ca-brand)]"
                      >{job.schedule}</span
                    >
                    — {intlLocale() === "id"
                      ? job.description_id
                      : job.description_en}
                  </p>
                  <div class="flex items-center gap-4 text-[11px] {MUTED} pt-1">
                    <span>
                      {t("settings.schedules.lastRun")}: {job.last_run_at
                        ? new Date(job.last_run_at * 1000).toLocaleString()
                        : t("settings.schedules.never")}
                      {#if job.last_status}
                        <span
                          class="ml-1 font-mono text-[10px] font-medium {job.last_status ===
                          'success'
                            ? 'text-[var(--ca-success)]'
                            : 'text-[var(--ca-danger)]'}">({job.last_status})</span
                        >
                      {/if}
                    </span>
                    <span>
                      {t("settings.schedules.nextRun")}: {job.next_run_at
                        ? new Date(job.next_run_at * 1000).toLocaleString()
                        : t("settings.schedules.never")}
                    </span>
                  </div>

                  {#if editingJobKey === job.key}
                    <div class="flex items-center gap-2 pt-2">
                      <input
                        type="text"
                        bind:value={editScheduleVal}
                        placeholder={t("settings.schedules.editPlaceholder")}
                        class="{INPUT} text-xs py-1 max-w-xs"
                      />
                      <button
                        type="button"
                        onclick={() => handleSaveSchedule(job.key)}
                        class="px-2.5 py-1 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] text-xs font-medium rounded transition-colors"
                      >
                        {t("settings.schedules.save")}
                      </button>
                      <button
                        type="button"
                        onclick={() => (editingJobKey = null)}
                        class="px-2.5 py-1 bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)] text-xs font-medium rounded transition-colors"
                      >
                        {t("settings.schedules.cancel")}
                      </button>
                    </div>
                  {/if}
                </div>

                <div class="flex items-center gap-2 shrink-0">
                  <button
                    type="button"
                    onclick={() => handleToggleJob(job)}
                    class="px-2.5 py-1 text-xs font-medium rounded border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
                  >
                    {job.enabled
                      ? t("settings.schedules.disabled")
                      : t("settings.schedules.enabled")}
                  </button>
                  <button
                    type="button"
                    onclick={() => {
                      editingJobKey = job.key;
                      editScheduleVal = job.schedule;
                    }}
                    class="px-2.5 py-1 text-xs font-medium rounded border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
                  >
                    {t("settings.schedules.editSchedule")}
                  </button>
                  <button
                    type="button"
                    disabled={isRunningJob === job.key}
                    onclick={() => handleRunNow(job.key)}
                    class="px-3 py-1 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-50 text-[var(--ca-brand-contrast)] text-xs font-medium rounded transition-colors"
                  >
                    {isRunningJob === job.key
                      ? t("settings.schedules.running")
                      : t("settings.schedules.runNow")}
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <!-- Run History -->
      <div
        class="space-y-4 pt-4 border-t border-[var(--ca-border)]"
      >
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.schedules.historyTitle")}
        </h3>
        {#if schedulerHistory.length === 0}
          <p class="text-xs {MUTED}">{t("settings.schedules.noHistory")}</p>
        {:else}
          <div class="overflow-x-auto">
            <table class="min-w-full text-xs text-left">
              <thead>
                <tr
                  class="border-b border-[var(--ca-border)] text-[var(--ca-text-muted)]"
                >
                  <th class="py-2 pr-4 font-medium">Job</th>
                  <th class="py-2 pr-4 font-medium">Status</th>
                  <th class="py-2 pr-4 font-medium">Time</th>
                  <th class="py-2 font-medium">Message</th>
                </tr>
              </thead>
              <tbody
                class="divide-y divide-[var(--ca-border)]"
              >
                {#each schedulerHistory.slice(0, 20) as rec}
                  <tr>
                    <td
                      class="py-2 pr-4 font-mono text-[var(--ca-text-secondary)]"
                      >{rec.job_key}</td
                    >
                    <td class="py-2 pr-4">
                      <span
                        class="px-1.5 py-0.5 rounded text-[10px] font-mono font-medium {rec.status ===
                        'success'
                          ? 'bg-[var(--ca-success)] text-[var(--ca-success)]'
                          : 'bg-[var(--ca-danger)] text-[var(--ca-danger)]'}"
                      >
                        {rec.status}
                      </span>
                    </td>
                    <td class="py-2 pr-4 {MUTED} whitespace-nowrap">
                      {new Date(rec.started_at * 1000).toLocaleTimeString()}
                    </td>
                    <td
                      class="py-2 text-[var(--ca-text-primary)] break-words"
                      >{rec.message}</td
                    >
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    </div>
  {:else if activeTab === "integrations"}
    <div class="{CARD} space-y-8">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.integrations.title")}
        </h2>
        <p class="text-xs {MUTED}">{t("settings.integrations.subtitle")}</p>
      </div>

      <!-- Registered Connectors -->
      <div class="space-y-4">
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.integrations.connectorsTitle")}
        </h3>
        {#if integrationsList.length === 0}
          <p class="text-xs {MUTED}">
            {t("settings.integrations.noConnectors")}
          </p>
        {:else}
          <div class="space-y-3">
            {#each integrationsList as intg}
              <div
                class="{SUBCARD} flex flex-col md:flex-row md:items-center justify-between gap-4"
              >
                <div class="space-y-1 min-w-0">
                  <div class="flex items-center gap-2 flex-wrap">
                    <span
                      class="text-sm font-semibold text-[var(--ca-text-primary)]"
                      >{intg.key}</span
                    >
                    <span
                      class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[var(--ca-surface-elevated)] text-[var(--ca-text-secondary)]"
                    >
                      {intg.kind}
                    </span>
                    <span
                      class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[var(--ca-brand)] text-[var(--ca-brand)]"
                    >
                      auth: {intg.auth_kind}
                    </span>
                    {#if intg.has_secret}
                      <span
                        class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--ca-success)] text-[var(--ca-success)] font-medium"
                      >
                        {t("settings.integrations.secretConfigured")}
                      </span>
                    {:else}
                      <span
                        class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--ca-surface-subtle)] text-[var(--ca-text-muted)] font-medium"
                      >
                        {t("settings.integrations.noSecret")}
                      </span>
                    {/if}
                  </div>
                  <p
                    class="text-xs font-mono text-[var(--ca-text-muted)] truncate"
                  >
                    {intg.base_url}
                  </p>

                  {#if editingSecretKey === intg.key}
                    <div class="flex items-center gap-2 pt-2">
                      <input
                        type="password"
                        bind:value={secretInputVal}
                        placeholder={t(
                          "settings.integrations.secretPlaceholder",
                        )}
                        class="{INPUT} text-xs py-1 max-w-xs"
                      />
                      <button
                        type="button"
                        onclick={() => handleSaveSecret(intg.key)}
                        class="px-2.5 py-1 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] text-xs font-medium rounded transition-colors"
                      >
                        {t("settings.integrations.saveSecret")}
                      </button>
                      <button
                        type="button"
                        onclick={() => (editingSecretKey = null)}
                        class="px-2.5 py-1 bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)] text-xs font-medium rounded transition-colors"
                      >
                        {t("settings.schedules.cancel")}
                      </button>
                    </div>
                  {/if}
                </div>

                <div
                  class="flex items-center gap-2 self-end md:self-auto shrink-0"
                >
                  <button
                    type="button"
                    onclick={() => {
                      editingSecretKey = intg.key;
                      secretInputVal = "";
                    }}
                    class="px-2.5 py-1 text-xs font-medium rounded border border-[var(--ca-border)] text-[var(--ca-text-secondary)] hover:bg-[var(--ca-surface-elevated)] transition-colors"
                  >
                    {t("settings.integrations.setSecret")}
                  </button>
                  {#if intg.has_secret}
                    <button
                      type="button"
                      onclick={() => handleDeleteSecret(intg.key)}
                      class="px-2.5 py-1 text-xs font-medium rounded border border-[var(--ca-danger)] text-[var(--ca-danger)] hover:bg-[var(--ca-danger)]/90 transition-colors"
                    >
                      {t("settings.integrations.deleteSecret")}
                    </button>
                  {/if}
                  <button
                    type="button"
                    disabled={testingKey === intg.key}
                    onclick={() => handleTestConnection(intg.key)}
                    class="px-3 py-1 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-50 text-[var(--ca-brand-contrast)] text-xs font-medium rounded transition-colors"
                  >
                    {testingKey === intg.key
                      ? t("settings.integrations.testing")
                      : t("settings.integrations.testConnection")}
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <!-- Offline Outbox Queue -->
      <div
        class="space-y-4 pt-4 border-t border-[var(--ca-border)]"
      >
        <div class="flex items-center justify-between">
          <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
            {t("settings.integrations.outboxTitle")}
          </h3>
          <button
            type="button"
            disabled={isFlushingOutbox || outboxItems.length === 0}
            onclick={handleFlushOutbox}
            class="px-3 py-1 bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 disabled:opacity-50 text-[var(--ca-brand-contrast)] text-xs font-medium rounded transition-colors"
          >
            {isFlushingOutbox
              ? t("settings.integrations.flushing")
              : t("settings.integrations.flushNow")}
          </button>
        </div>

        {#if outboxItems.length === 0}
          <p class="text-xs {MUTED}">{t("settings.integrations.noOutbox")}</p>
        {:else}
          <div class="overflow-x-auto">
            <table class="min-w-full text-xs text-left">
              <thead>
                <tr
                  class="border-b border-[var(--ca-border)] text-[var(--ca-text-muted)]"
                >
                  <th class="py-2 pr-4">{t("settings.integrations.method")}</th>
                  <th class="py-2 pr-4">Endpoint</th>
                  <th class="py-2 pr-4">{t("settings.integrations.status")}</th>
                  <th class="py-2 pr-4"
                    >{t("settings.integrations.attempts")}</th
                  >
                  <th class="py-2">{t("settings.integrations.time")}</th>
                </tr>
              </thead>
              <tbody
                class="divide-y divide-[var(--ca-border)]"
              >
                {#each outboxItems as item}
                  <tr>
                    <td class="py-2 pr-4 font-mono font-medium"
                      >{item.method}</td
                    >
                    <td
                      class="py-2 pr-4 font-mono text-[var(--ca-text-secondary)]"
                      >{item.endpoint}</td
                    >
                    <td class="py-2 pr-4">
                      <span
                        class="px-1.5 py-0.5 rounded font-mono text-[10px] font-medium {item.status ===
                        'flushed'
                          ? 'bg-[var(--ca-success)] text-[var(--ca-success)]'
                          : item.status === 'dead_letter'
                            ? 'bg-[var(--ca-danger)] text-[var(--ca-danger)]'
                            : 'bg-[var(--ca-surface-elevated)] text-[var(--ca-text-secondary)]'}"
                      >
                        {item.status}
                      </span>
                    </td>
                    <td class="py-2 pr-4 font-mono"
                      >{item.attempts}/{item.max_attempts}</td
                    >
                    <td class="py-2 text-[var(--ca-text-muted)]"
                      >{new Date(
                        item.created_at * 1000,
                      ).toLocaleTimeString()}</td
                    >
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>

      <!-- Request Logs (Sanitized) -->
      <div
        class="space-y-4 pt-4 border-t border-[var(--ca-border)]"
      >
        <h3 class="text-base font-semibold text-[var(--ca-text-primary)]">
          {t("settings.integrations.logsTitle")}
        </h3>
        {#if requestLogs.length === 0}
          <p class="text-xs {MUTED}">{t("settings.integrations.noLogs")}</p>
        {:else}
          <div class="overflow-x-auto">
            <table class="min-w-full text-xs text-left">
              <thead>
                <tr
                  class="border-b border-[var(--ca-border)] text-[var(--ca-text-muted)]"
                >
                  <th class="py-2 pr-4">{t("settings.integrations.method")}</th>
                  <th class="py-2 pr-4">{t("settings.integrations.host")}</th>
                  <th class="py-2 pr-4">{t("settings.integrations.path")}</th>
                  <th class="py-2 pr-4">{t("settings.integrations.status")}</th>
                  <th class="py-2 pr-4"
                    >{t("settings.integrations.duration")}</th
                  >
                  <th class="py-2">{t("settings.integrations.time")}</th>
                </tr>
              </thead>
              <tbody
                class="divide-y divide-[var(--ca-border)]"
              >
                {#each requestLogs as log}
                  <tr>
                    <td class="py-2 pr-4 font-mono font-medium">{log.method}</td
                    >
                    <td class="py-2 pr-4 font-mono text-[var(--ca-text-muted)]"
                      >{log.host}</td
                    >
                    <td
                      class="py-2 pr-4 font-mono text-[var(--ca-text-secondary)] max-w-xs truncate"
                      >{log.path}</td
                    >
                    <td class="py-2 pr-4">
                      <span
                        class="font-mono text-[11px] {log.status >= 200 &&
                        log.status < 300
                          ? 'text-[var(--ca-success)] font-semibold'
                          : 'text-[var(--ca-danger)] font-semibold'}"
                      >
                        {log.status}
                      </span>
                    </td>
                    <td class="py-2 pr-4 font-mono text-[var(--ca-text-muted)]"
                      >{log.duration_ms}ms</td
                    >
                    <td class="py-2 text-[var(--ca-text-muted)]"
                      >{new Date(log.timestamp * 1000).toLocaleTimeString()}</td
                    >
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    </div>
  {:else if activeTab === "dataIo"}
    <div class="{CARD} space-y-8">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.dataIo.title")}
        </h2>
        <p class="text-xs {MUTED}">{t("settings.dataIo.subtitle")}</p>
      </div>

      <!-- Entity Selection -->
      <div
        class="{SUBCARD} flex flex-col sm:flex-row sm:items-center justify-between gap-4"
      >
        <div>
          <label
            for="entity-select"
            class="block text-xs font-semibold text-[var(--ca-text-secondary)] mb-1"
          >
            {t("settings.dataIo.selectEntity")}
          </label>
          <select
            id="entity-select"
            bind:value={selectedEntityKey}
            class="text-xs rounded border border-[var(--ca-border)] bg-[var(--ca-surface)] px-3 py-1.5 text-[var(--ca-text-primary)] focus:outline-none focus:ring-1 focus:ring-[var(--ca-brand)]"
          >
            {#each entitiesList as ent}
              <option value={ent.key}>{ent.label_en} ({ent.key})</option>
            {/each}
          </select>
        </div>
        <!-- Download Templates -->
        <div class="flex items-center gap-2 flex-wrap">
          <span class="text-xs {MUTED}"
            >{t("settings.dataIo.templateSection")}:</span
          >
          <button
            type="button"
            onclick={() => handleDownloadTemplate("csv")}
            class="text-xs px-2.5 py-1 rounded border border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)] transition"
          >
            CSV
          </button>
          <button
            type="button"
            onclick={() => handleDownloadTemplate("xlsx")}
            class="text-xs px-2.5 py-1 rounded border border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)] transition"
          >
            XLSX
          </button>
          <button
            type="button"
            onclick={() => handleDownloadTemplate("json")}
            class="text-xs px-2.5 py-1 rounded border border-[var(--ca-border)] hover:bg-[var(--ca-surface-elevated)] transition"
          >
            JSON
          </button>
        </div>
      </div>

      <!-- Export Section -->
      <div class="{SUBCARD} space-y-4">
        <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">
          {t("settings.dataIo.exportSection")}
        </h3>
        <div class="flex items-center gap-4 flex-wrap">
          <label
            class="text-xs font-medium text-[var(--ca-text-secondary)]"
          >
            {t("settings.dataIo.exportFormat")}:
            <select
              bind:value={exportFormat}
              class="ml-2 text-xs rounded border border-[var(--ca-border)] bg-[var(--ca-surface)] px-2 py-1 text-[var(--ca-text-primary)]"
            >
              <option value="csv">CSV</option>
              <option value="xlsx">XLSX</option>
              <option value="json">JSON</option>
            </select>
          </label>
          <button
            type="button"
            disabled={exportingEntity}
            onclick={handleExportEntityData}
            class="text-xs px-4 py-1.5 rounded bg-[var(--ca-brand)] hover:bg-[var(--ca-brand)]/90 text-[var(--ca-brand-contrast)] font-medium transition disabled:opacity-50"
          >
            {exportingEntity
              ? "Exporting..."
              : t("settings.dataIo.exportButton")}
          </button>
        </div>
        {#if lastExportResult}
          <div
            class="p-3 rounded bg-[var(--ca-success)] border border-[var(--ca-success)] text-xs text-[var(--ca-success)] font-mono"
          >
            {t("settings.dataIo.exportSuccess", {
              count: lastExportResult.row_count,
              path: lastExportResult.file_path,
            })}
          </div>
        {/if}
      </div>

      <!-- Import Section -->
      <div class="{SUBCARD} space-y-5">
        <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">
          {t("settings.dataIo.importSection")}
        </h3>

        <div>
          <label
            for="import-file"
            class="block text-xs font-medium text-[var(--ca-text-secondary)] mb-1"
          >
            {t("settings.dataIo.chooseFile")}
          </label>
          <input
            id="import-file"
            type="file"
            accept=".csv,.xlsx,.json"
            onchange={handleFileSelect}
            class="text-xs text-[var(--ca-text-secondary)] file:mr-3 file:py-1.5 file:px-3 file:rounded file:border-0 file:text-xs file:font-medium file:bg-[var(--ca-surface-subtle)] file:text-[var(--ca-text-primary)] hover:file:cursor-pointer"
          />
        </div>

        {#if importFileInfo}
          <!-- Column Mapping -->
          <div class="space-y-2">
            <h4 class="text-xs font-semibold text-[var(--ca-text-primary)]">
              {t("settings.dataIo.autoMappingTitle")}
            </h4>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              {#each importFileInfo.columns as col}
                <div
                  class="flex items-center justify-between gap-2 p-2 rounded bg-[var(--ca-surface-elevated)] border border-[var(--ca-border)]"
                >
                  <span
                    class="text-xs font-mono text-[var(--ca-text-secondary)] truncate"
                    >{col}</span
                  >
                  <span class="text-xs text-[var(--ca-text-muted)]">→</span>
                  <select
                    bind:value={importMapping[col]}
                    class="text-xs rounded border border-[var(--ca-border)] bg-[var(--ca-surface)] px-2 py-1 text-[var(--ca-text-primary)]"
                  >
                    <option value="">(ignore)</option>
                    {#each entitiesList.find((e) => e.key === selectedEntityKey)?.fields ?? [] as f}
                      <option value={f.name}>{f.name} ({f.field_type})</option>
                    {/each}
                  </select>
                </div>
              {/each}
            </div>
          </div>

          <!-- Options: Mode & Strategy -->
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2">
            <div>
              <span
                class="block text-xs font-semibold text-[var(--ca-text-primary)] mb-1.5"
              >
                {t("settings.dataIo.importMode")}
              </span>
              <div class="space-y-1 text-xs">
                <label class="flex items-center gap-2">
                  <input
                    type="radio"
                    bind:group={importMode}
                    value="insert_only"
                  />
                  <span>{t("settings.dataIo.modeInsertOnly")}</span>
                </label>
                <label class="flex items-center gap-2">
                  <input
                    type="radio"
                    bind:group={importMode}
                    value="upsert_by_id"
                  />
                  <span>{t("settings.dataIo.modeUpsertById")}</span>
                </label>
                <label class="flex items-center gap-2">
                  <input
                    type="radio"
                    bind:group={importMode}
                    value="upsert_by_natural_key"
                  />
                  <span>{t("settings.dataIo.modeUpsertByNaturalKey")}</span>
                </label>
              </div>
            </div>

            <div>
              <span
                class="block text-xs font-semibold text-[var(--ca-text-primary)] mb-1.5"
              >
                {t("settings.dataIo.importStrategy")}
              </span>
              <div class="space-y-1 text-xs">
                <label class="flex items-center gap-2">
                  <input
                    type="radio"
                    bind:group={importStrategy}
                    value="skip_invalid"
                  />
                  <span>{t("settings.dataIo.strategySkipInvalid")}</span>
                </label>
                <label class="flex items-center gap-2">
                  <input
                    type="radio"
                    bind:group={importStrategy}
                    value="all_or_nothing"
                  />
                  <span>{t("settings.dataIo.strategyAllOrNothing")}</span>
                </label>
              </div>
            </div>
          </div>

          <!-- Actions -->
          <div class="flex items-center gap-3 pt-2">
            <button
              type="button"
              disabled={previewingImport}
              onclick={handleDryRun}
              class="text-xs px-3.5 py-1.5 rounded border border-[var(--ca-border)] bg-[var(--ca-surface)] hover:bg-[var(--ca-surface-elevated)] text-[var(--ca-text-primary)] font-medium transition disabled:opacity-50"
            >
              {previewingImport
                ? "Previewing..."
                : t("settings.dataIo.dryRunButton")}
            </button>
            <button
              type="button"
              disabled={executingImport}
              onclick={handleExecuteImport}
              class="text-xs px-4 py-1.5 rounded bg-[var(--ca-success)] hover:bg-[var(--ca-success)]/90 text-white font-medium transition disabled:opacity-50"
            >
              {executingImport
                ? "Executing..."
                : t("settings.dataIo.executeButton")}
            </button>
          </div>
        {/if}

        <!-- Dry Run Preview -->
        {#if importPreview}
          <div
            class="space-y-3 pt-3 border-t border-[var(--ca-border)]"
          >
            <div class="flex items-center justify-between">
              <h4
                class="text-xs font-semibold text-[var(--ca-text-primary)]"
              >
                {t("settings.dataIo.previewTitle")}
              </h4>
              <div class="flex items-center gap-3 text-xs">
                <span class="text-[var(--ca-success)] font-medium"
                  >{t("settings.dataIo.validInsert")}: {importPreview.to_insert}</span
                >
                <span class="text-[var(--ca-brand)] font-medium"
                  >{t("settings.dataIo.validUpdate")}: {importPreview.to_update}</span
                >
                <span class="text-[var(--ca-danger)] font-medium"
                  >{t("settings.dataIo.invalidCount")}: {importPreview.invalid_count}</span
                >
              </div>
            </div>

            <div class="overflow-x-auto">
              <table
                class="w-full text-left text-xs border border-[var(--ca-border)] rounded"
              >
                <thead
                  class="bg-[var(--ca-surface-elevated)] text-[var(--ca-text-secondary)]"
                >
                  <tr>
                    <th class="p-2">#</th>
                    <th class="p-2">Action</th>
                    <th class="p-2">Details</th>
                  </tr>
                </thead>
                <tbody
                  class="divide-y divide-[var(--ca-border)]"
                >
                  {#each importPreview.preview_rows as row}
                    <tr class="hover:bg-[var(--ca-surface-elevated)]">
                      <td class="p-2 font-mono">{row.row_number}</td>
                      <td class="p-2">
                        {#if row.action === "insert"}
                          <span
                            class="px-1.5 py-0.5 rounded text-[10px] bg-[var(--ca-success)] text-[var(--ca-success)]"
                            >insert</span
                          >
                        {:else if row.action === "update"}
                          <span
                            class="px-1.5 py-0.5 rounded text-[10px] bg-[var(--ca-brand)] text-[var(--ca-brand)]"
                            >update</span
                          >
                        {:else}
                          <span
                            class="px-1.5 py-0.5 rounded text-[10px] bg-[var(--ca-danger)] text-[var(--ca-danger)]"
                            >invalid</span
                          >
                        {/if}
                      </td>
                      <td
                        class="p-2 font-mono text-[11px] {row.error
                          ? 'text-[var(--ca-danger)]'
                          : 'text-[var(--ca-text-secondary)]'}"
                      >
                        {row.error ?? JSON.stringify(row.values)}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </div>
        {/if}

        <!-- Execution Report -->
        {#if importExecutionReport}
          <div
            class="space-y-3 pt-3 border-t border-[var(--ca-border)]"
          >
            <div
              class="p-3 rounded bg-[var(--ca-surface-elevated)] border border-[var(--ca-border)] flex items-center justify-between flex-wrap gap-2"
            >
              <span
                class="text-xs font-medium text-[var(--ca-text-primary)]"
              >
                {t("settings.dataIo.importResultSuccess", {
                  inserted: importExecutionReport.inserted,
                  updated: importExecutionReport.updated,
                  skipped: importExecutionReport.skipped,
                })}
              </span>
              {#if importExecutionReport.failed_rows_csv}
                <button
                  type="button"
                  onclick={handleDownloadFailedCsv}
                  class="text-xs px-2.5 py-1 rounded bg-[var(--ca-danger)] text-[var(--ca-danger)] font-medium hover:bg-[var(--ca-danger)]/90 transition"
                >
                  {t("settings.dataIo.downloadFailedCsv")} ({importExecutionReport
                    .failed.length})
                </button>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    </div>
  {:else if activeTab === "performance"}
    <div class="{CARD} space-y-6">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.performance.title")}
        </h2>
        <p class="{MUTED} text-sm mt-1">{t("settings.performance.subtitle")}</p>
      </div>

      <!-- 1. Background Memory Saving (Toggleable, On by default) -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.backgroundTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.backgroundBody")}
          </p>
          <p class="text-[11px] text-[var(--ca-text-muted)] mt-2">
            {t("settings.performance.recommended")}
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={backgroundMemorySaving}
          aria-label={t("settings.performance.backgroundTitle")}
          disabled={isSavingPerformance}
          onclick={() =>
            saveAllPerformancePrefs({
              backgroundMemorySaving: !backgroundMemorySaving,
            })}
          class="relative shrink-0 w-11 h-6 rounded-full transition-colors disabled:opacity-50 {backgroundMemorySaving
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-surface-subtle)]'} cursor-pointer"
        >
          <span
            class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {backgroundMemorySaving
              ? 'translate-x-5'
              : ''}"
          ></span>
        </button>
      </div>

      <!-- 2. GPU Acceleration (Off by default) -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.gpuTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.gpuBody")}
          </p>
          <p class="text-[11px] text-[var(--ca-text-muted)] mt-2">
            {t("settings.performance.recommendedGpuOff")} · {t(
              "settings.performance.restartNote",
            )}
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={gpuAcceleration}
          aria-label={t("settings.performance.gpuTitle")}
          disabled={isSavingPerformance}
          onclick={() =>
            saveAllPerformancePrefs(
              { gpuAcceleration: !gpuAcceleration },
              true,
            )}
          class="relative shrink-0 w-11 h-6 rounded-full transition-colors disabled:opacity-50 {gpuAcceleration
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-surface-subtle)]'} cursor-pointer"
        >
          <span
            class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {gpuAcceleration
              ? 'translate-x-5'
              : ''}"
          ></span>
        </button>
      </div>

      <!-- 3. Terminal Scrollback Buffer Limit -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.scrollbackTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.scrollbackBody")}
          </p>
        </div>
        <select
          value={scrollbackLines}
          disabled={isSavingPerformance}
          onchange={(e) =>
            saveAllPerformancePrefs({
              scrollbackLines: parseInt(e.currentTarget.value, 10),
            })}
          class="bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-lg px-3 py-1.5 text-xs text-[var(--ca-text-primary)] focus:outline-none focus:border-[var(--ca-brand)] shrink-0 cursor-pointer"
        >
          <option value={1000}>{t("settings.performance.scrollback1k")}</option>
          <option value={5000}>{t("settings.performance.scrollback5k")}</option>
          <option value={10000}
            >{t("settings.performance.scrollback10k")}</option
          >
          <option value={50000}
            >{t("settings.performance.scrollback50k")}</option
          >
        </select>
      </div>

      <!-- 4. Inactive Tab Sleep / Power Saver -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.sleepTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.sleepBody")}
          </p>
          <p class="text-[11px] text-[var(--ca-text-muted)] mt-2">
            {t("settings.performance.recommended")}
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={inactiveSessionSleep}
          aria-label={t("settings.performance.sleepTitle")}
          disabled={isSavingPerformance}
          onclick={() =>
            saveAllPerformancePrefs({
              inactiveSessionSleep: !inactiveSessionSleep,
            })}
          class="relative shrink-0 w-11 h-6 rounded-full transition-colors disabled:opacity-50 {inactiveSessionSleep
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-surface-subtle)]'} cursor-pointer"
        >
          <span
            class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {inactiveSessionSleep
              ? 'translate-x-5'
              : ''}"
          ></span>
        </button>
      </div>

      <!-- 5. Low-Power Mode (30 FPS Limiter) -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.lowPowerTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.lowPowerBody")}
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={lowPowerMode}
          aria-label={t("settings.performance.lowPowerTitle")}
          disabled={isSavingPerformance}
          onclick={() =>
            saveAllPerformancePrefs({ lowPowerMode: !lowPowerMode })}
          class="relative shrink-0 w-11 h-6 rounded-full transition-colors disabled:opacity-50 {lowPowerMode
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-surface-subtle)]'} cursor-pointer"
        >
          <span
            class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {lowPowerMode
              ? 'translate-x-5'
              : ''}"
          ></span>
        </button>
      </div>

      <!-- 6. Lock Screen Animation (On by default) -->
      <div class="{SUBCARD} flex items-start justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm font-medium text-[var(--ca-text-primary)]">
            {t("settings.performance.lockAnimationTitle")}
          </p>
          <p class="text-xs {MUTED} mt-1 leading-relaxed">
            {t("settings.performance.lockAnimationBody")}
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={!appearance.reduceMotion}
          aria-label={t("settings.performance.lockAnimationTitle")}
          onclick={() => setReduceMotion(!appearance.reduceMotion)}
          class="relative shrink-0 w-11 h-6 rounded-full transition-colors {!appearance.reduceMotion
            ? 'bg-[var(--ca-brand)]'
            : 'bg-[var(--ca-surface-subtle)]'} cursor-pointer"
        >
          <span
            class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {!appearance.reduceMotion
              ? 'translate-x-5'
              : ''}"
          ></span>
        </button>
      </div>
    </div>
  {:else if activeTab === "shortcuts"}
    <div class="{CARD} space-y-6">
      <div>
        <h2 class="text-lg font-semibold text-[var(--ca-text-primary)]">
          {t("settings.shortcuts.title")}
        </h2>
        <p class="{MUTED} text-sm mt-1">{t("settings.shortcuts.subtitle")}</p>
      </div>

      <div class="space-y-4">
        {#each SHORTCUT_GROUPS as group, gi (group.title)}
          <h3
            class="text-sm font-semibold text-[var(--ca-text-secondary)] uppercase tracking-wider {gi >
            0
              ? 'pt-2'
              : ''}"
          >
            {t(`settings.shortcuts.${group.title}`)}
          </h3>
          <div class="space-y-2">
            {#each group.items as item (item.label)}
              <div
                class="flex justify-between items-center gap-3 p-3 bg-[var(--ca-surface-elevated)] border border-[var(--ca-border)] rounded-md"
              >
                <span class="text-sm text-[var(--ca-text-primary)]"
                  >{t(`settings.shortcuts.${item.label}`, item.vars)}</span
                >
                <span
                  class="flex flex-wrap justify-end items-center gap-1.5 text-xs text-[var(--ca-text-muted)]"
                >
                  {#each item.keys as combo, ci (ci)}
                    {#if ci > 0}<span>{t("settings.shortcuts.or")}</span>{/if}
                    <kbd
                      class="px-2 py-1 bg-[var(--ca-surface)] border border-[var(--ca-border)] text-[var(--ca-text-secondary)] text-xs rounded font-mono whitespace-nowrap"
                      >{combo.join(" + ")}</kbd
                    >
                  {/each}
                </span>
              </div>
            {/each}
          </div>
        {/each}
      </div>
    </div>
  {:else if activeTab === "about"}
    <AboutBrandSection />
  {:else if activeCustomSection?.component}
    <div class={CARD}>
      <svelte:component this={activeCustomSection.component} />
    </div>
  {/if}
  {#if showProLogin}
    <div
      class="fixed inset-0 z-[100] bg-black/40 dark:bg-black/70 backdrop-blur-sm flex items-center justify-center p-4"
    >
      <div
        class="relative bg-[var(--ca-surface-elevated)] border border-[var(--ca-border)] rounded-2xl p-6 max-w-sm w-full shadow-2xl"
      >
        <button
          type="button"
          onclick={() => (showProLogin = false)}
          class="absolute top-3 right-3 p-1.5 rounded-lg text-[var(--ca-text-muted)] hover:text-[var(--ca-text-primary)] hover:bg-[var(--ca-surface-subtle)] transition-colors"
          aria-label={t("common.close")}
        >
          <svg
            class="w-4 h-4"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
            ><path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M6 18L18 6M6 6l12 12"
            /></svg
          >
        </button>
        <ProLoginForm onSignedIn={handleProSignedIn} />
      </div>
    </div>
  {/if}

  {#if deviceLimit}
    <div
      class="fixed inset-0 z-[100] bg-black/40 dark:bg-black/70 backdrop-blur-sm flex items-center justify-center p-4"
    >
      <div
        class="bg-[var(--ca-surface)] border border-[var(--ca-border)] rounded-2xl p-6 max-w-md w-full shadow-2xl space-y-4"
      >
        <div>
          <h3 class="text-base font-bold text-[var(--ca-text-primary)]">
            {t("pro.devices.limitTitle")}
          </h3>
          <p class="text-xs {MUTED} mt-1">
            {t("pro.devices.limitBody", { count: deviceLimit.limit })}
          </p>
          {#if deviceLimit.limit < PRO_PRICING.syncDevices}
            <p class="text-xs text-[var(--ca-brand)] mt-2">
              {t("pro.devices.limitUpsell", { count: PRO_PRICING.syncDevices })}
              <button
                type="button"
                onclick={() =>
                  openExternalUrl(pricingUrl(pro.status?.account?.id))}
                class="font-semibold underline"
                >{t("pro.devices.seePlans")}</button
              >
            </p>
          {/if}
        </div>
        <ul
          class="divide-y divide-[var(--ca-border)] border border-[var(--ca-border)] rounded-md"
        >
          {#each deviceLimit.devices as device (device.id)}
            <li
              class="flex items-center justify-between gap-3 px-3 py-2 text-xs"
            >
              <div class="min-w-0">
                <p
                  class="font-medium text-[var(--ca-text-primary)] truncate"
                >
                  {device.name}
                </p>
                <p class="text-[var(--ca-text-muted)] truncate">
                  {device.os} · {t("pro.devices.lastSeen", {
                    time: formatProTime(device.lastSeenAt),
                  })}
                </p>
              </div>
              <button
                type="button"
                onclick={() => removeProDevice(device.id)}
                class="text-[var(--ca-danger)] hover:underline shrink-0"
                >{t("pro.devices.remove")}</button
              >
            </li>
          {/each}
        </ul>
        <div class="flex justify-end">
          <button
            type="button"
            onclick={() => (deviceLimit = null)}
            class={SMALL_BUTTON}>{t("common.close")}</button
          >
        </div>
      </div>
    </div>
  {/if}
</div>
