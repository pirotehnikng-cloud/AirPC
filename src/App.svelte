<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    Check,
    ChevronDown,
    ChevronRight,
    Code2,
    Copy,
    FolderArchive,
    Globe,
    HardDrive,
    MessageSquare,
    RefreshCw,
    ShieldCheck,
    Sparkles,
    Trash2,
    Wrench,
  } from "lucide-svelte";
  import { formatBytes, formatDuration } from "./lib/format";
  import { detectInitialLang, translations } from "./lib/i18n";
  import type { CleanResult, Lang, ScanResult } from "./lib/types";

  let lang = $state<Lang>(detectInitialLang());
  let includeDevtools = $state(false);
  let isScanning = $state(false);
  let isCleaning = $state(false);
  let scanResult = $state<ScanResult | null>(null);
  let cleanResult = $state<CleanResult | null>(null);
  let errorMessage = $state<string | null>(null);
  let isDemoMode = $state(false);
  let copied = $state(false);

  // Selected item IDs (default: all non-empty items checked after scan)
  let selectedIds = $state<Set<string>>(new Set());
  // Expanded category IDs
  let expandedCategories = $state<Set<string>>(new Set());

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

  function buildDemoScan(withDevtools: boolean): ScanResult {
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
          },
          {
            id: "messengers:discord",
            name: "Discord (Cache)",
            path: "C:\\Users\\Demo\\AppData\\Roaming\\discord\\Cache",
            sizeBytes: 1_180_000_000,
            fileCount: 830,
            isDir: true,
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
          },
          {
            id: "browsers:edge",
            name: "Microsoft Edge (Cache)",
            path: "C:\\Users\\Demo\\AppData\\Local\\Microsoft\\Edge\\User Data\\Default\\Cache",
            sizeBytes: 560_000_000,
            fileCount: 910,
            isDir: true,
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
          },
          {
            id: "installers:exe",
            name: "old-driver-setup.exe",
            path: "C:\\Users\\Demo\\Downloads\\old-driver-setup.exe",
            sizeBytes: 260_000_000,
            fileCount: 1,
            isDir: false,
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
          },
          {
            id: "devtools:nm",
            name: "Projects\\landing\\node_modules",
            path: "C:\\Users\\Demo\\Projects\\landing\\node_modules",
            sizeBytes: 1_500_000_000,
            fileCount: 28100,
            isDir: true,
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
        await new Promise((r) => setTimeout(r, 450));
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
        await new Promise((r) => setTimeout(r, 450));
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
      // Remove cleaned items in demo mode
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
  <header class="border-b border-slate-800/80 bg-slate-900/60 backdrop-blur">
    <div class="mx-auto flex max-w-5xl items-center justify-between gap-4 px-6 py-4">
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
              v0.1
            </span>
          </div>
          <p class="text-xs text-slate-400">{t.tagline}</p>
        </div>
      </div>

      <div class="flex items-center gap-3">
        <div
          class="hidden items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-xs font-medium text-emerald-300 sm:flex"
        >
          <ShieldCheck class="h-3.5 w-3.5" />
          <span>{t.safetyPill}</span>
        </div>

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

    <!-- Clean Result Viral Card -->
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

    <!-- Control & Summary Bar -->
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
              onclick={runClean}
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

      <!-- Developer Mode Toggle -->
      <div
        class="mt-4 flex items-center justify-between gap-3 border-t border-slate-800/80 pt-3.5"
      >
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
      </div>
    </section>

    <!-- Welcome Empty State -->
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

    <!-- Category Cards -->
    {#if scanResult}
      <section class="space-y-3">
        {#each scanResult.categories as cat (cat.id)}
          {@const copy = t.categories[cat.id] ?? {
            title: cat.id,
            description: "",
            safetyNote: "",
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
                  <label
                    class="flex cursor-pointer items-center justify-between gap-4 px-5 py-2.5 transition hover:bg-slate-900/60"
                  >
                    <div class="flex min-w-0 items-center gap-3">
                      <input
                        type="checkbox"
                        checked={selectedIds.has(item.id)}
                        onchange={() => toggleItem(item.id)}
                        class="h-4 w-4 shrink-0 rounded border-slate-600 bg-slate-800 text-sky-500"
                      />
                      <div class="min-w-0">
                        <p class="truncate text-sm font-medium text-slate-200">
                          {item.name}
                        </p>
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
                  </label>
                {/each}
              </div>
            {/if}
          </div>
        {/each}
      </section>
    {/if}
  </main>
</div>
