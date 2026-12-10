<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    Activity,
    BatteryCharging,
    Calendar,
    Check,
    ChevronDown,
    ChevronRight,
    Code2,
    Copy,
    Cpu,
    FolderArchive,
    Globe,
    HardDrive,
    HelpCircle,
    Info,
    Laptop,
    MessageSquare,
    Network,
    Power,
    RefreshCw,
    ShieldCheck,
    Sparkles,
    Trash2,
    Wrench,
    X,
  } from "lucide-svelte";
  import {
    formatBytes,
    formatDateShort,
    formatDateTime,
    formatDuration,
    formatRelativeAge,
    formatUptime,
  } from "./lib/format";
  import { detectInitialLang, translations } from "./lib/i18n";
  import type {
    ActiveTab,
    ActivitySnapshot,
    CleanResult,
    Lang,
    PcPassport,
    ScanResult,
    StartupEntry,
  } from "./lib/types";

  let lang = $state<Lang>(detectInitialLang());
  let activeTab = $state<ActiveTab>("cleaner");

  // Cleaner state
  let includeDevtools = $state(false);
  let isScanning = $state(false);
  let isCleaning = $state(false);
  let scanResult = $state<ScanResult | null>(null);
  let cleanResult = $state<CleanResult | null>(null);
  let selectedIds = $state<Set<string>>(new Set());
  let expandedCategories = $state<Set<string>>(new Set());
  let copied = $state(false);

  // Activity state
  let isLoadingActivity = $state(false);
  let activity = $state<ActivitySnapshot | null>(null);

  // Startup state
  let isLoadingStartup = $state(false);
  let startupEntries = $state<StartupEntry[] | null>(null);

  // Passport state
  let isLoadingPassport = $state(false);
  let passport = $state<PcPassport | null>(null);

  // Shared UI state
  let errorMessage = $state<string | null>(null);
  let isDemoMode = $state(false);
  let showAboutModal = $state(false);
  let showConfirmModal = $state(false);

  const t = $derived(translations[lang]);

  const isTauriRuntime = () =>
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  const selectedBytes = $derived.by(() => {
    if (!scanResult) return 0;
    let sum = 0;
    for (const cat of scanResult.categories) {
      for (const item of cat.items) {
        if (selectedIds.has(item.id)) {
          sum += item.sizeBytes;
        }
      }
    }
    return sum;
  });

  const selectedPaths = $derived.by(() => {
    if (!scanResult) return [];
    const paths: string[] = [];
    for (const cat of scanResult.categories) {
      for (const item of cat.items) {
        if (selectedIds.has(item.id)) {
          paths.push(item.path);
        }
      }
    }
    return paths;
  });

  const selectedCategorySummary = $derived.by(() => {
    if (!scanResult) return [];
    return scanResult.categories
      .map((cat) => {
        const items = cat.items.filter((i) => selectedIds.has(i.id));
        const bytes = items.reduce((acc, i) => acc + i.sizeBytes, 0);
        return {
          id: cat.id,
          count: items.length,
          bytes,
        };
      })
      .filter((c) => c.count > 0);
  });

  function switchTab(tab: ActiveTab) {
    activeTab = tab;
    errorMessage = null;
    if (tab === "activity" && !activity && !isLoadingActivity) {
      loadActivity();
    } else if (tab === "startup" && !startupEntries && !isLoadingStartup) {
      loadStartup();
    } else if (tab === "passport" && !passport && !isLoadingPassport) {
      loadPassport();
    }
  }

  function buildDemoScan(withDevtools: boolean): ScanResult {
    const now = Date.now();
    const day = 86_400_000;
    const categories = [
      {
        id: "messengers",
        totalBytes: 4_820_000_000,
        optional: false,
        items: [
          {
            id: "messengers:tg",
            name: "Telegram Desktop (Media Cache)",
            path: "C:\\Users\\Demo\\AppData\\Roaming\\Telegram Desktop\\tdata\\user_data",
            sizeBytes: 3_640_000_000,
            fileCount: 1420,
            isDir: true,
            modifiedAtMs: now - 2 * day,
          },
          {
            id: "messengers:discord",
            name: "Discord (Cache)",
            path: "C:\\Users\\Demo\\AppData\\Roaming\\discord\\Cache",
            sizeBytes: 1_180_000_000,
            fileCount: 830,
            isDir: true,
            modifiedAtMs: now - 5 * day,
          },
        ],
      },
      {
        id: "browsers",
        totalBytes: 2_310_000_000,
        optional: false,
        items: [
          {
            id: "browsers:chrome",
            name: "Google Chrome (Cache)",
            path: "C:\\Users\\Demo\\AppData\\Local\\Google\\Chrome\\User Data\\Default\\Cache",
            sizeBytes: 1_750_000_000,
            fileCount: 3120,
            isDir: true,
            modifiedAtMs: now - 1 * day,
          },
          {
            id: "browsers:edge",
            name: "Microsoft Edge (Cache)",
            path: "C:\\Users\\Demo\\AppData\\Local\\Microsoft\\Edge\\User Data\\Default\\Cache",
            sizeBytes: 560_000_000,
            fileCount: 910,
            isDir: true,
            modifiedAtMs: now - 14 * day,
          },
        ],
      },
      {
        id: "installers",
        totalBytes: 3_150_000_000,
        optional: false,
        items: [
          {
            id: "installers:iso",
            name: "ubuntu-24.04-desktop.iso",
            path: "C:\\Users\\Demo\\Downloads\\ubuntu-24.04-desktop.iso",
            sizeBytes: 2_890_000_000,
            fileCount: 1,
            isDir: false,
            modifiedAtMs: now - 95 * day,
          },
          {
            id: "installers:exe",
            name: "old-driver-setup.exe",
            path: "C:\\Users\\Demo\\Downloads\\old-driver-setup.exe",
            sizeBytes: 260_000_000,
            fileCount: 1,
            isDir: false,
            modifiedAtMs: now - 48 * day,
          },
        ],
      },
      {
        id: "system",
        totalBytes: 940_000_000,
        optional: false,
        items: [
          {
            id: "system:temp",
            name: "Temp: installer-unpack-991",
            path: "C:\\Users\\Demo\\AppData\\Local\\Temp\\installer-unpack-991",
            sizeBytes: 940_000_000,
            fileCount: 412,
            isDir: true,
            modifiedAtMs: now - 21 * day,
          },
        ],
      },
    ];

    if (withDevtools) {
      categories.push({
        id: "devtools",
        totalBytes: 5_400_000_000,
        optional: true,
        items: [
          {
            id: "devtools:target",
            name: "Projects\\old-app\\target",
            path: "C:\\Users\\Demo\\Projects\\old-app\\target",
            sizeBytes: 3_900_000_000,
            fileCount: 12400,
            isDir: true,
            modifiedAtMs: now - 63 * day,
          },
          {
            id: "devtools:nm",
            name: "Projects\\landing\\node_modules",
            path: "C:\\Users\\Demo\\Projects\\landing\\node_modules",
            sizeBytes: 1_500_000_000,
            fileCount: 28100,
            isDir: true,
            modifiedAtMs: now - 110 * day,
          },
        ],
      });
    }

    const totalBytes = categories.reduce((acc, c) => acc + c.totalBytes, 0);
    return { categories, totalBytes, scanDurationMs: 840 };
  }

  async function runScan() {
    isScanning = true;
    errorMessage = null;
    cleanResult = null;
    try {
      let result: ScanResult;
      if (isTauriRuntime()) {
        isDemoMode = false;
        result = await invoke<ScanResult>("scan_storage", {
          includeDevtools,
        });
      } else {
        isDemoMode = true;
        await new Promise((r) => setTimeout(r, 400));
        result = buildDemoScan(includeDevtools);
      }

      scanResult = result;
      const nextSelected = new Set<string>();
      for (const cat of result.categories) {
        for (const item of cat.items) {
          nextSelected.add(item.id);
        }
      }
      selectedIds = nextSelected;
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isScanning = false;
    }
  }

  async function confirmAndClean() {
    showConfirmModal = false;
    await runClean();
  }

  async function runClean() {
    if (selectedPaths.length === 0) return;
    isCleaning = true;
    errorMessage = null;
    try {
      let result: CleanResult;
      if (isTauriRuntime()) {
        result = await invoke<CleanResult>("clean_selected", {
          paths: selectedPaths,
        });
      } else {
        await new Promise((r) => setTimeout(r, 400));
        result = {
          freedBytes: selectedBytes,
          deletedCount: selectedPaths.length,
          skippedPaths: [],
          durationMs: 1200,
        };
      }
      cleanResult = result;
      await refreshAfterClean();
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isCleaning = false;
    }
  }

  async function refreshAfterClean() {
    if (!isTauriRuntime()) {
      if (!scanResult) return;
      const remaining = scanResult.categories.map((cat) => {
        const items = cat.items.filter((i) => !selectedIds.has(i.id));
        const totalBytes = items.reduce((acc, i) => acc + i.sizeBytes, 0);
        return { ...cat, items, totalBytes };
      });
      scanResult = {
        ...scanResult,
        categories: remaining,
        totalBytes: remaining.reduce((acc, c) => acc + c.totalBytes, 0),
      };
      selectedIds = new Set();
      return;
    }
    const res = await invoke<ScanResult>("scan_storage", {
      includeDevtools,
    });
    scanResult = res;
    selectedIds = new Set();
  }

  async function loadActivity() {
    isLoadingActivity = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        isDemoMode = false;
        activity = await invoke<ActivitySnapshot>("get_system_activity");
      } else {
        isDemoMode = true;
        await new Promise((r) => setTimeout(r, 300));
        activity = {
          globalCpuPercent: 18.4,
          totalMemoryBytes: 34_359_738_368,
          usedMemoryBytes: 15_200_000_000,
          topMemory: [
            { name: "Google Chrome", rawName: "chrome", processCount: 14, memoryBytes: 3_420_000_000, cpuPercent: 6.2 },
            { name: "Visual Studio Code", rawName: "code", processCount: 8, memoryBytes: 1_950_000_000, cpuPercent: 3.1 },
            { name: "Windows System Services", rawName: "svchost", processCount: 64, memoryBytes: 1_410_000_000, cpuPercent: 1.4 },
            { name: "Telegram Desktop", rawName: "telegram", processCount: 1, memoryBytes: 680_000_000, cpuPercent: 0.5 },
            { name: "Discord", rawName: "discord", processCount: 5, memoryBytes: 540_000_000, cpuPercent: 1.1 },
          ],
          topCpu: [
            { name: "Google Chrome", rawName: "chrome", processCount: 14, memoryBytes: 3_420_000_000, cpuPercent: 6.2 },
            { name: "Visual Studio Code", rawName: "code", processCount: 8, memoryBytes: 1_950_000_000, cpuPercent: 3.1 },
            { name: "Windows System Services", rawName: "svchost", processCount: 64, memoryBytes: 1_410_000_000, cpuPercent: 1.4 },
            { name: "Discord", rawName: "discord", processCount: 5, memoryBytes: 540_000_000, cpuPercent: 1.1 },
            { name: "Telegram Desktop", rawName: "telegram", processCount: 1, memoryBytes: 680_000_000, cpuPercent: 0.5 },
          ],
          networks: [
            { name: "Wi-Fi", rxBytesPerSec: 124_000, txBytesPerSec: 28_000, totalRxBytes: 4_800_000_000, totalTxBytes: 910_000_000 },
          ],
        };
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingActivity = false;
    }
  }

  async function loadStartup() {
    isLoadingStartup = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        isDemoMode = false;
        startupEntries = await invoke<StartupEntry[]>("get_startup_entries");
      } else {
        isDemoMode = true;
        await new Promise((r) => setTimeout(r, 250));
        startupEntries = [
          { id: "reg:Telegram", name: "Telegram Desktop", command: "\"C:\\Users\\Demo\\AppData\\Roaming\\Telegram Desktop\\Telegram.exe\" -autostart", source: "Registry (HKCU\\Run)", enabled: true },
          { id: "reg:Discord", name: "Discord", command: "\"C:\\Users\\Demo\\AppData\\Local\\Discord\\Update.exe\" --processStart Discord.exe", source: "Registry (HKCU\\Run)", enabled: true },
          { id: "reg:Steam", name: "Steam", command: "\"C:\\Program Files (x86)\\Steam\\steam.exe\" -silent", source: "Registry (Paused by AirPC)", enabled: false },
        ];
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingStartup = false;
    }
  }

  async function toggleStartup(entry: StartupEntry) {
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        startupEntries = await invoke<StartupEntry[]>("set_startup_enabled", {
          id: entry.id,
          enable: !entry.enabled,
        });
      } else if (startupEntries) {
        startupEntries = startupEntries.map((e) =>
          e.id === entry.id ? { ...e, enabled: !e.enabled } : e
        );
      }
    } catch (err) {
      errorMessage = String(err);
    }
  }

  async function loadPassport() {
    isLoadingPassport = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        isDemoMode = false;
        passport = await invoke<PcPassport>("get_pc_passport");
      } else {
        isDemoMode = true;
        await new Promise((r) => setTimeout(r, 250));
        passport = {
          hostName: "DEMO-PC",
          osName: "Windows",
          osVersion: "11 Pro (24H2)",
          kernelVersion: "26100",
          uptimeSeconds: 18420,
          cpuBrand: "AMD Ryzen 7 7840HS w/ Radeon 780M Graphics",
          physicalCores: 8,
          logicalCores: 16,
          totalMemoryBytes: 34_359_738_368,
          usedMemoryBytes: 15_200_000_000,
          disks: [
            { name: "System", mountPoint: "C:\\", fileSystem: "NTFS", kind: "SSD", totalBytes: 512_000_000_000, availableBytes: 142_000_000_000, isRemovable: false },
          ],
          battery: { chargePercent: 84, status: "AC / Charging", healthPercent: null },
        };
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingPassport = false;
    }
  }

  function toggleItem(id: string) {
    const next = new Set(selectedIds);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    selectedIds = next;
  }

  function toggleCategorySelection(catId: string) {
    if (!scanResult) return;
    const cat = scanResult.categories.find((c) => c.id === catId);
    if (!cat || cat.items.length === 0) return;

    const allChecked = cat.items.every((item) => selectedIds.has(item.id));
    const next = new Set(selectedIds);
    for (const item of cat.items) {
      if (allChecked) {
        next.delete(item.id);
      } else {
        next.add(item.id);
      }
    }
    selectedIds = next;
  }

  function toggleExpand(catId: string) {
    const next = new Set(expandedCategories);
    if (next.has(catId)) {
      next.delete(catId);
    } else {
      next.add(catId);
    }
    expandedCategories = next;
  }

  async function copyReport() {
    if (!cleanResult) return;
    const text = t.reportTemplate(
      formatBytes(cleanResult.freedBytes, lang),
      formatDuration(cleanResult.durationMs, lang)
    );
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 2000);
    } catch {
      // Ignore clipboard failures in restricted contexts
    }
  }

  function categoryIcon(id: string) {
    switch (id) {
      case "messengers":
        return MessageSquare;
      case "browsers":
        return Globe;
      case "installers":
        return FolderArchive;
      case "system":
        return Wrench;
      case "devtools":
        return Code2;
      default:
        return HardDrive;
    }
  }
</script>

<div class="min-h-screen bg-slate-950 text-slate-100">
  <!-- Top Header -->
  <header class="sticky top-0 z-30 border-b border-slate-800/80 bg-slate-900/85 backdrop-blur">
    <div class="mx-auto flex max-w-5xl items-center justify-between gap-4 px-6 py-3.5">
      <div class="flex items-center gap-3.5">
        <img
          src="/logo.jpg"
          alt="AirPC"
          class="h-11 w-11 rounded-xl border border-slate-700/70 object-cover shadow-md"
        />
        <div>
          <div class="flex items-center gap-2">
            <h1 class="text-xl font-bold tracking-tight text-white">AirPC</h1>
            <span
              class="rounded-full border border-sky-500/30 bg-sky-500/10 px-2 py-0.5 text-[11px] font-medium text-sky-300"
            >
              v0.3.0
            </span>
          </div>
          <p class="text-xs text-slate-400">{t.tagline}</p>
        </div>
      </div>

      <div class="flex items-center gap-2.5">
        <!-- Safety Pill with Hover Tooltip -->
        <div class="group/safety relative hidden md:block">
          <div
            class="flex cursor-help items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-xs font-medium text-emerald-300"
          >
            <ShieldCheck class="h-3.5 w-3.5" />
            <span>{t.safetyPill}</span>
          </div>
          <div
            class="pointer-events-none absolute right-0 top-full z-40 mt-2 w-72 rounded-xl border border-slate-700 bg-slate-900 p-3 text-xs leading-relaxed text-slate-200 opacity-0 shadow-xl transition-opacity duration-150 group-hover/safety:opacity-100"
          >
            {t.safetyTooltip}
          </div>
        </div>

        <!-- About Button -->
        <button
          type="button"
          onclick={() => (showAboutModal = true)}
          class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-700/80 bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-600 hover:text-white"
        >
          <Info class="h-3.5 w-3.5 text-sky-400" />
          <span>{t.aboutBtn}</span>
        </button>

        <!-- RU / EN Switcher -->
        <div
          class="flex rounded-lg border border-slate-700/80 bg-slate-900 p-0.5 text-xs font-semibold"
          role="group"
          aria-label="Language"
        >
          <button
            type="button"
            onclick={() => (lang = "ru")}
            class="cursor-pointer rounded-md px-2.5 py-1 transition {lang === 'ru'
              ? 'bg-sky-500 text-slate-950 shadow-sm'
              : 'text-slate-400 hover:text-slate-200'}"
          >
            RU
          </button>
          <button
            type="button"
            onclick={() => (lang = "en")}
            class="cursor-pointer rounded-md px-2.5 py-1 transition {lang === 'en'
              ? 'bg-sky-500 text-slate-950 shadow-sm'
              : 'text-slate-400 hover:text-slate-200'}"
          >
            EN
          </button>
        </div>
      </div>
    </div>

    <!-- Navigation Tabs -->
    <div class="mx-auto flex max-w-5xl gap-1 overflow-x-auto px-6 pb-2.5">
      <button
        type="button"
        onclick={() => switchTab("cleaner")}
        class="inline-flex cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-semibold transition {activeTab === 'cleaner'
          ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/40'
          : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
      >
        <Trash2 class="h-3.5 w-3.5" />
        <span>{t.tabs.cleaner}</span>
      </button>

      <button
        type="button"
        onclick={() => switchTab("activity")}
        class="inline-flex cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-semibold transition {activeTab === 'activity'
          ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/40'
          : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
      >
        <Activity class="h-3.5 w-3.5" />
        <span>{t.tabs.activity}</span>
      </button>

      <button
        type="button"
        onclick={() => switchTab("startup")}
        class="inline-flex cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-semibold transition {activeTab === 'startup'
          ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/40'
          : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
      >
        <Power class="h-3.5 w-3.5" />
        <span>{t.tabs.startup}</span>
      </button>

      <button
        type="button"
        onclick={() => switchTab("passport")}
        class="inline-flex cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-semibold transition {activeTab === 'passport'
          ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/40'
          : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
      >
        <Laptop class="h-3.5 w-3.5" />
        <span>{t.tabs.passport}</span>
      </button>
    </div>
  </header>

  <main class="mx-auto max-w-5xl space-y-6 px-6 py-6">
    {#if isDemoMode}
      <div
        class="rounded-xl border border-amber-500/30 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-200"
      >
        {t.demoBadge}
      </div>
    {/if}

    {#if errorMessage}
      <div
        class="rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200"
      >
        <strong class="font-semibold">{t.errorTitle}:</strong>
        {errorMessage}
      </div>
    {/if}

    <!-- TAB 1: CLEANER -->
    {#if activeTab === "cleaner"}
      {#if cleanResult}
        <section
          class="rounded-2xl border border-emerald-500/40 bg-gradient-to-br from-emerald-500/15 via-slate-900 to-sky-500/10 p-6 shadow-lg"
        >
          <div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
            <div class="space-y-1">
              <div class="flex items-center gap-2 text-emerald-300">
                <Sparkles class="h-5 w-5" />
                <h2 class="text-xl font-bold text-white">
                  {t.freedBannerTitle(
                    formatBytes(cleanResult.freedBytes, lang),
                    formatDuration(cleanResult.durationMs, lang)
                  )}
                </h2>
              </div>
              <p class="text-sm text-slate-300">
                {t.freedBannerSub(
                  cleanResult.deletedCount,
                  cleanResult.skippedPaths.length
                )}
              </p>
            </div>

            <button
              type="button"
              onclick={copyReport}
              class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-xl border border-emerald-400/40 bg-emerald-500/20 px-4 py-2.5 text-sm font-semibold text-emerald-100 transition hover:bg-emerald-500/30"
            >
              {#if copied}
                <Check class="h-4 w-4" />
                <span>{t.copiedReport}</span>
              {:else}
                <Copy class="h-4 w-4" />
                <span>{t.copyReport}</span>
              {/if}
            </button>
          </div>
        </section>
      {/if}

      <section
        class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 shadow-sm"
      >
        <div class="flex flex-col justify-between gap-4 lg:flex-row lg:items-center">
          <div class="grid grid-cols-2 gap-4 sm:flex sm:items-center sm:gap-8">
            <div>
              <p class="text-xs font-medium text-slate-400">
                {t.foundTotalLabel}
              </p>
              <p class="mt-0.5 text-2xl font-bold text-white">
                {scanResult ? formatBytes(scanResult.totalBytes, lang) : "—"}
              </p>
            </div>
            <div>
              <p class="text-xs font-medium text-slate-400">
                {t.selectedToFreeLabel}
              </p>
              <p class="mt-0.5 text-2xl font-bold text-sky-400">
                {scanResult ? formatBytes(selectedBytes, lang) : "—"}
              </p>
            </div>
            {#if scanResult}
              <div>
                <p class="text-xs font-medium text-slate-400">
                  {t.scanTimeLabel}
                </p>
                <p class="mt-0.5 text-lg font-semibold text-slate-200">
                  {formatDuration(scanResult.scanDurationMs, lang)}
                </p>
              </div>
            {/if}
          </div>

          <div class="flex flex-wrap items-center gap-3">
            <button
              type="button"
              onclick={runScan}
              disabled={isScanning || isCleaning}
              class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-sky-500 px-4 py-2.5 text-sm font-semibold text-slate-950 shadow-sm transition hover:bg-sky-400 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <RefreshCw class="h-4 w-4 {isScanning ? 'animate-spin' : ''}" />
              <span>
                {isScanning
                  ? t.scanningBtn
                  : scanResult
                    ? t.rescanBtn
                    : t.scanBtn}
              </span>
            </button>

            {#if scanResult && selectedPaths.length > 0}
              <button
                type="button"
                onclick={() => (showConfirmModal = true)}
                disabled={isCleaning || isScanning}
                class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-emerald-500 px-4 py-2.5 text-sm font-semibold text-slate-950 shadow-sm transition hover:bg-emerald-400 disabled:cursor-not-allowed disabled:opacity-50"
              >
                <Trash2 class="h-4 w-4" />
                <span>
                  {isCleaning
                    ? t.cleaningBtn
                    : `${t.cleanBtn} (${formatBytes(selectedBytes, lang)})`}
                </span>
              </button>
            {/if}
          </div>
        </div>

        <div
          class="mt-4 flex items-center justify-between gap-3 border-t border-slate-800/80 pt-3.5"
        >
          <div class="flex items-center gap-2">
            <label class="flex cursor-pointer items-center gap-2.5 text-sm">
              <input
                type="checkbox"
                bind:checked={includeDevtools}
                class="h-4 w-4 rounded border-slate-600 bg-slate-800 text-sky-500 focus:ring-sky-500"
              />
              <span class="font-medium text-slate-200">{t.devToggleLabel}</span>
              <span class="hidden text-xs text-slate-400 sm:inline">
                — {t.devToggleHint}
              </span>
            </label>

            <div class="group/dev relative">
              <HelpCircle class="h-4 w-4 cursor-help text-slate-500 hover:text-sky-400" />
              <div
                class="pointer-events-none absolute bottom-full left-0 z-40 mb-2 w-72 rounded-xl border border-slate-700 bg-slate-900 p-3 text-xs leading-relaxed text-slate-200 opacity-0 shadow-xl transition-opacity duration-150 group-hover/dev:opacity-100"
              >
                {t.devTooltip}
              </div>
            </div>
          </div>
        </div>
      </section>

      {#if !scanResult && !isScanning}
        <section
          class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/30 p-10 text-center"
        >
          <HardDrive class="mx-auto h-10 w-10 text-sky-400" />
          <h2 class="mt-3 text-lg font-semibold text-white">{t.welcomeTitle}</h2>
          <p class="mx-auto mt-1.5 max-w-xl text-sm text-slate-400">
            {t.welcomeText}
          </p>
        </section>
      {/if}

      {#if scanResult}
        <section class="space-y-3">
          {#each scanResult.categories as cat (cat.id)}
            {@const copy = t.categories[cat.id] ?? {
              title: cat.id,
              description: "",
              safetyNote: "",
              tooltipDetail: "",
            }}
            {@const Icon = categoryIcon(cat.id)}
            {@const isExpanded = expandedCategories.has(cat.id)}
            {@const checkedCount = cat.items.filter((i) =>
              selectedIds.has(i.id)
            ).length}
            {@const allChecked =
              cat.items.length > 0 && checkedCount === cat.items.length}
            {@const catSelectedBytes = cat.items
              .filter((i) => selectedIds.has(i.id))
              .reduce((acc, i) => acc + i.sizeBytes, 0)}

            <div
              class="rounded-2xl border border-slate-800 bg-slate-900/70 transition hover:border-slate-700"
            >
              <div class="flex flex-col gap-3 p-5 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex items-start gap-3.5">
                  <input
                    type="checkbox"
                    checked={allChecked}
                    indeterminate={checkedCount > 0 && !allChecked}
                    disabled={cat.items.length === 0}
                    onchange={() => toggleCategorySelection(cat.id)}
                    aria-label={copy.title}
                    class="mt-1 h-4 w-4 cursor-pointer rounded border-slate-600 bg-slate-800 text-sky-500 focus:ring-sky-500 disabled:cursor-not-allowed disabled:opacity-40"
                  />

                  <div
                    class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-slate-800 text-sky-400"
                  >
                    <Icon class="h-5 w-5" />
                  </div>

                  <div class="space-y-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <h3 class="text-base font-semibold text-white">
                        {copy.title}
                      </h3>
                      <span
                        class="rounded-md bg-slate-800 px-2 py-0.5 text-xs text-slate-300"
                      >
                        {t.itemsFound(cat.items.length)}
                      </span>

                      {#if copy.tooltipDetail}
                        <div class="group/cat relative">
                          <HelpCircle
                            class="h-4 w-4 cursor-help text-slate-500 transition hover:text-sky-400"
                          />
                          <div
                            class="pointer-events-none absolute bottom-full left-0 z-40 mb-2 w-72 rounded-xl border border-slate-700 bg-slate-900 p-3 text-xs leading-relaxed text-slate-200 opacity-0 shadow-xl transition-opacity duration-150 group-hover/cat:opacity-100"
                          >
                            {copy.tooltipDetail}
                          </div>
                        </div>
                      {/if}
                    </div>
                    <p class="text-sm text-slate-300">{copy.description}</p>
                    <p class="text-xs text-emerald-300/90">{copy.safetyNote}</p>
                  </div>
                </div>

                <div class="flex items-center justify-between gap-4 sm:justify-end">
                  <div class="text-right">
                    <p class="text-lg font-bold text-white">
                      {formatBytes(cat.totalBytes, lang)}
                    </p>
                    {#if cat.items.length > 0 && catSelectedBytes !== cat.totalBytes}
                      <p class="text-xs text-sky-400">
                        {formatBytes(catSelectedBytes, lang)}
                      </p>
                    {/if}
                  </div>

                  {#if cat.items.length > 0}
                    <button
                      type="button"
                      onclick={() => toggleExpand(cat.id)}
                      class="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-slate-700 bg-slate-800/80 px-2.5 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-slate-700"
                    >
                      {#if isExpanded}
                        <ChevronDown class="h-3.5 w-3.5" />
                        <span>{t.hideDetails}</span>
                      {:else}
                        <ChevronRight class="h-3.5 w-3.5" />
                        <span>{t.showDetails}</span>
                      {/if}
                    </button>
                  {/if}
                </div>
              </div>

              {#if cat.items.length === 0}
                <div
                  class="border-t border-slate-800/70 px-5 py-2.5 text-xs text-slate-500"
                >
                  {t.emptyCategory}
                </div>
              {:else if isExpanded}
                <div
                  class="divide-y divide-slate-800/60 border-t border-slate-800/80 bg-slate-950/50"
                >
                  {#each cat.items as item (item.id)}
                    {@const shortDate = formatDateShort(item.modifiedAtMs, lang)}
                    {@const relAge = formatRelativeAge(item.modifiedAtMs, lang)}
                    {@const fullDate = formatDateTime(item.modifiedAtMs, lang)}

                    <label
                      class="group/item relative flex cursor-pointer items-center justify-between gap-4 px-5 py-2.5 transition hover:bg-slate-900/80"
                    >
                      <div class="flex min-w-0 items-center gap-3">
                        <input
                          type="checkbox"
                          checked={selectedIds.has(item.id)}
                          onchange={() => toggleItem(item.id)}
                          class="h-4 w-4 shrink-0 rounded border-slate-600 bg-slate-800 text-sky-500"
                        />
                        <div class="min-w-0">
                          <div class="flex flex-wrap items-center gap-2">
                            <p class="truncate text-sm font-medium text-slate-200">
                              {item.name}
                            </p>
                            {#if item.modifiedAtMs}
                              <span
                                class="inline-flex items-center gap-1 rounded-md border border-slate-800 bg-slate-900/90 px-1.5 py-0.5 text-[11px] text-slate-400"
                              >
                                <Calendar class="h-3 w-3 text-slate-500" />
                                <span>{shortDate}</span>
                                {#if relAge}
                                  <span class="text-slate-500">({relAge})</span>
                                {/if}
                              </span>
                            {/if}
                          </div>
                          <p class="truncate text-xs text-slate-500">
                            {item.path}
                          </p>
                        </div>
                      </div>

                      <div class="shrink-0 text-right">
                        <p class="text-sm font-semibold text-slate-200">
                          {formatBytes(item.sizeBytes, lang)}
                        </p>
                        <p class="text-[11px] text-slate-500">
                          {t.filesCount(item.fileCount)}
                        </p>
                      </div>

                      <div
                        class="pointer-events-none absolute bottom-full left-12 z-40 mb-1.5 hidden w-96 max-w-[calc(100%-3rem)] rounded-xl border border-slate-700 bg-slate-900/95 p-3.5 text-xs shadow-2xl backdrop-blur group-hover/item:block"
                      >
                        <p class="font-semibold text-white">{item.name}</p>
                        <p class="mt-1 break-all font-mono text-[11px] text-slate-400">
                          {item.path}
                        </p>
                        <div class="mt-2 grid grid-cols-2 gap-2 border-t border-slate-800 pt-2 text-[11px]">
                          <div>
                            <span class="text-slate-400">{t.modifiedLabel}:</span>
                            <span class="ml-1 font-medium text-slate-200">{fullDate}</span>
                          </div>
                          <div>
                            <span class="text-slate-400">{t.typeLabel}:</span>
                            <span class="ml-1 font-medium text-slate-200">
                              {item.isDir ? t.typeFolder : t.typeFile}
                            </span>
                          </div>
                        </div>
                        <p class="mt-2 flex items-center gap-1.5 text-[11px] text-emerald-300">
                          <ShieldCheck class="h-3.5 w-3.5 shrink-0" />
                          <span>{t.itemTrashHint}</span>
                        </p>
                      </div>
                    </label>
                  {/each}
                </div>
              {/if}
            </div>
          {/each}
        </section>
      {/if}

    <!-- TAB 2: WHAT'S SLOW? (ACTIVITY) -->
    {:else if activeTab === "activity"}
      <section class="flex flex-col justify-between gap-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5 sm:flex-row sm:items-center">
        <div>
          <h2 class="text-lg font-bold text-white">{t.activityTitle}</h2>
          <p class="mt-0.5 text-xs text-slate-400">{t.activitySubtitle}</p>
        </div>
        <button
          type="button"
          onclick={loadActivity}
          disabled={isLoadingActivity}
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
        >
          <RefreshCw class="h-3.5 w-3.5 {isLoadingActivity ? 'animate-spin' : ''}" />
          <span>{t.activityRefresh}</span>
        </button>
      </section>

      {#if activity}
        <div class="grid gap-4 sm:grid-cols-2">
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
            <p class="text-xs text-slate-400">{t.activityRamLabel}</p>
            <p class="mt-1 text-xl font-bold text-white">
              {formatBytes(activity.usedMemoryBytes, lang)} / {formatBytes(activity.totalMemoryBytes, lang)}
            </p>
          </div>
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
            <p class="text-xs text-slate-400">{t.activityCpuLabel}</p>
            <p class="mt-1 text-xl font-bold text-sky-400">
              {activity.globalCpuPercent.toFixed(1)}%
            </p>
          </div>
        </div>

        <div class="grid gap-4 lg:grid-cols-2">
          <!-- Top 5 RAM -->
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Cpu class="h-4 w-4 text-sky-400" />
              <span>{t.activityTopRam}</span>
            </h3>
            <div class="space-y-2.5">
              {#each activity.topMemory as app}
                <div class="flex items-center justify-between rounded-xl border border-slate-800/80 bg-slate-950/50 px-3.5 py-2.5">
                  <div>
                    <p class="text-sm font-medium text-white">{app.name}</p>
                    <p class="text-[11px] text-slate-500">{t.activityProcesses(app.processCount)}</p>
                  </div>
                  <p class="text-sm font-bold text-sky-300">{formatBytes(app.memoryBytes, lang)}</p>
                </div>
              {/each}
            </div>
          </section>

          <!-- Top 5 CPU -->
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Activity class="h-4 w-4 text-emerald-400" />
              <span>{t.activityTopCpu}</span>
            </h3>
            <div class="space-y-2.5">
              {#each activity.topCpu as app}
                <div class="flex items-center justify-between rounded-xl border border-slate-800/80 bg-slate-950/50 px-3.5 py-2.5">
                  <div>
                    <p class="text-sm font-medium text-white">{app.name}</p>
                    <p class="text-[11px] text-slate-500">{t.activityProcesses(app.processCount)}</p>
                  </div>
                  <p class="text-sm font-bold text-emerald-300">{app.cpuPercent.toFixed(1)}%</p>
                </div>
              {/each}
            </div>
          </section>
        </div>

        <!-- Network Interfaces -->
        <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
            <Network class="h-4 w-4 text-sky-400" />
            <span>{t.activityNetworkTitle}</span>
          </h3>
          {#if activity.networks.length === 0}
            <p class="text-xs text-slate-500">{t.activityNoNetwork}</p>
          {:else}
            <div class="space-y-2">
              {#each activity.networks as net}
                <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800/80 bg-slate-950/50 px-4 py-2.5 text-xs">
                  <span class="font-semibold text-white">{net.name}</span>
                  <div class="flex gap-4 text-slate-300">
                    <span>↓ {formatBytes(net.rxBytesPerSec, lang)}/s</span>
                    <span>↑ {formatBytes(net.txBytesPerSec, lang)}/s</span>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {/if}

    <!-- TAB 3: STARTUP AUDITOR -->
    {:else if activeTab === "startup"}
      <section class="flex flex-col justify-between gap-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5 sm:flex-row sm:items-center">
        <div>
          <h2 class="text-lg font-bold text-white">{t.startupTitle}</h2>
          <p class="mt-0.5 text-xs text-slate-400">{t.startupSubtitle}</p>
          <p class="mt-1 text-xs text-emerald-300/90">{t.startupSafetyNote}</p>
        </div>
        <button
          type="button"
          onclick={loadStartup}
          disabled={isLoadingStartup}
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
        >
          <RefreshCw class="h-3.5 w-3.5 {isLoadingStartup ? 'animate-spin' : ''}" />
          <span>{t.startupRefresh}</span>
        </button>
      </section>

      {#if startupEntries}
        {#if startupEntries.length === 0}
          <div class="rounded-2xl border border-dashed border-slate-800 p-8 text-center text-sm text-slate-400">
            {t.startupEmpty}
          </div>
        {:else}
          <section class="divide-y divide-slate-800/70 rounded-2xl border border-slate-800 bg-slate-900/70">
            {#each startupEntries as entry (entry.id)}
              <div class="flex flex-col justify-between gap-3 p-4 sm:flex-row sm:items-center">
                <div class="min-w-0 space-y-1">
                  <div class="flex items-center gap-2">
                    <span class="text-sm font-semibold text-white">{entry.name}</span>
                    <span
                      class="rounded-full px-2 py-0.5 text-[11px] font-medium {entry.enabled
                        ? 'bg-emerald-500/15 text-emerald-300'
                        : 'bg-slate-800 text-slate-400'}"
                    >
                      {entry.enabled ? t.startupEnabled : t.startupDisabled}
                    </span>
                  </div>
                  <p class="truncate font-mono text-[11px] text-slate-400">{entry.command}</p>
                  <p class="text-[11px] text-slate-500">{entry.source}</p>
                </div>

                <button
                  type="button"
                  onclick={() => toggleStartup(entry)}
                  class="shrink-0 cursor-pointer rounded-xl border px-3.5 py-2 text-xs font-semibold transition {entry.enabled
                    ? 'border-amber-500/40 bg-amber-500/15 text-amber-200 hover:bg-amber-500/25'
                    : 'border-emerald-500/40 bg-emerald-500/15 text-emerald-200 hover:bg-emerald-500/25'}"
                >
                  {entry.enabled ? t.startupDisableBtn : t.startupEnableBtn}
                </button>
              </div>
            {/each}
          </section>
        {/if}
      {/if}

    <!-- TAB 4: PC PASSPORT -->
    {:else if activeTab === "passport"}
      <section class="flex flex-col justify-between gap-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5 sm:flex-row sm:items-center">
        <div>
          <h2 class="text-lg font-bold text-white">{t.passportTitle}</h2>
          <p class="mt-0.5 text-xs text-slate-400">{t.passportSubtitle}</p>
        </div>
        <button
          type="button"
          onclick={loadPassport}
          disabled={isLoadingPassport}
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
        >
          <RefreshCw class="h-3.5 w-3.5 {isLoadingPassport ? 'animate-spin' : ''}" />
          <span>{t.passportRefresh}</span>
        </button>
      </section>

      {#if passport}
        <div class="grid gap-4 sm:grid-cols-2">
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportOsLabel}</p>
            <p class="text-base font-bold text-white">
              {passport.osName} {passport.osVersion}
            </p>
            <p class="text-xs text-slate-500">{passport.hostName} • Kernel {passport.kernelVersion}</p>
          </div>

          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportUptimeLabel}</p>
            <p class="text-base font-bold text-white">
              {formatUptime(passport.uptimeSeconds, lang)}
            </p>
          </div>

          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportCpuLabel}</p>
            <p class="text-sm font-bold text-white">{passport.cpuBrand}</p>
            <p class="text-xs text-sky-300">
              {t.passportCoresLabel(passport.physicalCores, passport.logicalCores)}
            </p>
          </div>

          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportRamLabel}</p>
            <p class="text-base font-bold text-white">
              {formatBytes(passport.totalMemoryBytes, lang)}
            </p>
            <p class="text-xs text-slate-400">
              {formatBytes(passport.usedMemoryBytes, lang)} in use
            </p>
          </div>
        </div>

        <!-- Disks -->
        <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
            <HardDrive class="h-4 w-4 text-sky-400" />
            <span>{t.passportDisksTitle}</span>
          </h3>
          <div class="space-y-3">
            {#each passport.disks as disk}
              {@const usedPct = disk.totalBytes > 0
                ? Math.round(((disk.totalBytes - disk.availableBytes) / disk.totalBytes) * 100)
                : 0}
              <div class="rounded-xl border border-slate-800/80 bg-slate-950/50 p-3.5">
                <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
                  <span class="font-semibold text-white">
                    {disk.mountPoint} {disk.name ? `(${disk.name})` : ""} • {disk.kind} ({disk.fileSystem})
                  </span>
                  <span class="text-xs text-slate-300">
                    {t.passportFreeOf(
                      formatBytes(disk.availableBytes, lang),
                      formatBytes(disk.totalBytes, lang)
                    )}
                  </span>
                </div>
                <div class="mt-2 h-2 w-full overflow-hidden rounded-full bg-slate-800">
                  <div
                    class="h-full rounded-full {usedPct > 90 ? 'bg-rose-500' : 'bg-sky-500'}"
                    style="width: {usedPct}%"
                  ></div>
                </div>
              </div>
            {/each}
          </div>
        </section>

        <!-- Battery -->
        <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h3 class="mb-2 flex items-center gap-2 text-sm font-semibold text-white">
            <BatteryCharging class="h-4 w-4 text-emerald-400" />
            <span>{t.passportBatteryTitle}</span>
          </h3>
          {#if passport.battery}
            <p class="text-sm text-slate-200">
              {passport.battery.chargePercent !== null && passport.battery.chargePercent !== undefined
                ? `${passport.battery.chargePercent}% — `
                : ""}{passport.battery.status}
            </p>
          {:else}
            <p class="text-xs text-slate-400">{t.passportNoBattery}</p>
          {/if}
        </section>
      {/if}
    {/if}
  </main>

  <!-- About Modal -->
  {#if showAboutModal}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="about-title"
    >
      <div
        class="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl"
      >
        <div class="flex items-start justify-between gap-4">
          <div class="flex items-center gap-3.5">
            <img
              src="/logo.jpg"
              alt="AirPC"
              class="h-12 w-12 rounded-xl border border-slate-700 object-cover"
            />
            <div>
              <h2 id="about-title" class="text-lg font-bold text-white">
                {t.aboutTitle}
              </h2>
              <p class="text-xs text-sky-300">{t.aboutSubtitle}</p>
            </div>
          </div>
          <button
            type="button"
            onclick={() => (showAboutModal = false)}
            class="cursor-pointer rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
            aria-label={t.closeBtn}
          >
            <X class="h-5 w-5" />
          </button>
        </div>

        <p class="mt-4 text-sm leading-relaxed text-slate-300">
          {t.aboutBody}
        </p>

        <div class="mt-4 rounded-xl border border-emerald-500/25 bg-emerald-500/10 p-4">
          <p class="flex items-center gap-1.5 text-xs font-semibold text-emerald-300">
            <ShieldCheck class="h-4 w-4" />
            <span>{t.aboutGuaranteesTitle}</span>
          </p>
          <ul class="mt-2 space-y-1.5 text-xs text-slate-200">
            {#each t.aboutGuarantees as point}
              <li class="flex items-start gap-2">
                <span class="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400"></span>
                <span>{point}</span>
              </li>
            {/each}
          </ul>
        </div>

        <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-800 pt-4 text-xs text-slate-400">
          <span>{t.aboutStackLabel}</span>
          <span>{t.aboutLicenseLabel}</span>
        </div>

        <div class="mt-4 flex items-center justify-between gap-3">
          <a
            href="https://github.com/pirotehnikng-cloud/AirPC"
            target="_blank"
            rel="noreferrer"
            class="text-xs font-medium text-sky-400 underline-offset-2 hover:underline"
          >
            {t.aboutGithubLabel}
          </a>
          <button
            type="button"
            onclick={() => (showAboutModal = false)}
            class="cursor-pointer rounded-xl bg-slate-800 px-4 py-2 text-xs font-semibold text-white transition hover:bg-slate-700"
          >
            {t.closeBtn}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Pre-Clean Confirmation Modal -->
  {#if showConfirmModal}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-title"
    >
      <div
        class="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl"
      >
        <div class="flex items-start gap-3">
          <div
            class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400"
          >
            <Trash2 class="h-5 w-5" />
          </div>
          <div>
            <h2 id="confirm-title" class="text-base font-bold text-white">
              {t.confirmTitle}
            </h2>
            <p class="mt-1 text-sm font-medium text-sky-300">
              {t.confirmSubtitle(
                selectedPaths.length,
                formatBytes(selectedBytes, lang)
              )}
            </p>
          </div>
        </div>

        <div class="mt-4 space-y-1.5 rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-xs">
          {#each selectedCategorySummary as row}
            {@const catTitle = t.categories[row.id]?.title ?? row.id}
            <div class="flex items-center justify-between text-slate-300">
              <span>{catTitle} ({row.count})</span>
              <span class="font-semibold text-white">
                {formatBytes(row.bytes, lang)}
              </span>
            </div>
          {/each}
        </div>

        <div
          class="mt-4 flex items-start gap-2 rounded-xl border border-emerald-500/25 bg-emerald-500/10 p-3 text-xs leading-relaxed text-emerald-200"
        >
          <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
          <span>{t.confirmReassurance}</span>
        </div>

        <div class="mt-5 flex items-center justify-end gap-2.5">
          <button
            type="button"
            onclick={() => (showConfirmModal = false)}
            class="cursor-pointer rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-xs font-semibold text-slate-200 transition hover:bg-slate-700"
          >
            {t.confirmCancel}
          </button>
          <button
            type="button"
            onclick={confirmAndClean}
            class="cursor-pointer rounded-xl bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-emerald-400"
          >
            {t.confirmProceed}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
