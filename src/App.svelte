<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import {
    Activity,
    ArrowUp,
    ArrowUpDown,
    BatteryCharging,
    Calendar,
    Check,
    ChevronDown,
    ChevronRight,
    Code2,
    Copy,
    Cpu,
    Download,
    EyeOff,
    Files,
    Folder,
    FolderArchive,
    FolderOpen,
    Gamepad2,
    Globe,
    HardDrive,
    HeartPulse,
    HelpCircle,
    History,
    Info,
    Laptop,
    MessageSquare,
    Monitor,
    Moon,
    Network,
    Package,
    PieChart,
    Power,
    RefreshCw,
    Search,
    ShieldCheck,
    Sparkles,
    SquareX,
    Sun,
    Trash2,
    Volume2,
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
    CleanHistory,
    AppDataLeftover,
    CleanResult,
    CleanableItem,
    DetailedPassport,
    DirectoryAnalysis,
    DuplicateScanResult,
    HealthVerdict,
    InstalledApp,
    Lang,
    LargeFilesResult,
    PcPassport,
    QuickPath,
    ScanResult,
    StartupEntry,
    ThemeMode,
    TrashInfo,
    UpdateInfo,
    AppUsage,
  } from "./lib/types";

  const APP_VERSION = "0.8.0";
  const HISTORY_KEY = "airpc_clean_history";
  const EXCLUSIONS_KEY = "airpc_excluded_paths";
  const THEME_KEY = "airpc_theme";
  const AGE_OPTIONS = [7, 30, 90, 365];
  const LARGE_MB_OPTIONS = [50, 100, 500, 1024];
  const PROTECTED_APPS = new Set([
    "svchost",
    "runtimebroker",
    "dllhost",
    "conhost",
    "csrss",
    "services",
    "lsass",
    "winlogon",
    "dwm",
    "explorer",
    "searchhost",
    "searchindexer",
    "system",
    "smss",
    "wininit",
    "airpc",
    "kernel_task",
    "launchd",
    "systemd",
  ]);

  let lang = $state<Lang>(detectInitialLang());
  let theme = $state<ThemeMode>("dark");
  let activeTab = $state<ActiveTab>("cleaner");

  // Cleaner state
  let includeDevtools = $state(false);
  let minInstallerDays = $state(30);
  let isScanning = $state(false);
  let isCleaning = $state(false);
  let scanResult = $state<ScanResult | null>(null);
  let cleanResult = $state<CleanResult | null>(null);
  let selectedIds = $state<Set<string>>(new Set());
  let expandedCategories = $state<Set<string>>(new Set());
  let searchQueries = $state<Record<string, string>>({});
  let sortModes = $state<Record<string, "size" | "date">>({});
  let copied = $state(false);

  // Trash state
  let trashInfo = $state<TrashInfo | null>(null);
  let isEmptyingTrash = $state(false);
  let showEmptyTrashModal = $state(false);

  // Lifetime history
  let cleanHistory = $state<CleanHistory>({
    totalFreedBytes: 0,
    totalCleanRuns: 0,
    entries: [],
  });
  let showHistory = $state(false);

  // Exclusions (whitelist)
  let excludedPaths = $state<string[]>([]);
  let showExclusionsModal = $state(false);

  // Duplicates state
  let dupInput = $state("");
  let isScanningDups = $state(false);
  let dupResult = $state<DuplicateScanResult | null>(null);
  let selectedDupPaths = $state<Set<string>>(new Set());

  // Kill app confirmation
  let killTarget = $state<AppUsage | null>(null);

  // Update checker
  let updateInfo = $state<UpdateInfo | null>(null);
  let isCheckingUpdates = $state(false);
  let updateCheckedOnce = $state(false);

  // Analyzer state
  let quickPaths = $state<QuickPath[]>([]);
  let analyzerInput = $state("");
  let analyzerMode = $state<"folders" | "large">("folders");
  let minLargeMb = $state(100);
  let isAnalyzing = $state(false);
  let analysis = $state<DirectoryAnalysis | null>(null);
  let largeFiles = $state<LargeFilesResult | null>(null);

  // Apps state
  let isLoadingApps = $state(false);
  let installedApps = $state<InstalledApp[] | null>(null);
  let appsSearch = $state("");
  let isScanningLeftovers = $state(false);
  let appdataLeftovers = $state<AppDataLeftover[] | null>(null);

  // Health verdict state
  let isCheckingHealth = $state(false);
  let healthVerdict = $state<HealthVerdict | null>(null);

  // Activity state
  let isLoadingActivity = $state(false);
  let activity = $state<ActivitySnapshot | null>(null);

  // Startup state
  let isLoadingStartup = $state(false);
  let startupEntries = $state<StartupEntry[] | null>(null);

  // Passport state
  let isLoadingPassport = $state(false);
  let passport = $state<PcPassport | null>(null);
  let showDetailedPassport = $state(false);
  let isLoadingDetails = $state(false);
  let detailedPassport = $state<DetailedPassport | null>(null);
  let specsCopied = $state(false);

  // Shared UI state
  let errorMessage = $state<string | null>(null);
  let isDemoMode = $state(false);
  let showAboutModal = $state(false);
  let showConfirmModal = $state(false);

  const t = $derived(translations[lang]);

  const isTauriRuntime = () =>
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  onMount(() => {
    try {
      const saved = localStorage.getItem(HISTORY_KEY);
      if (saved) {
        const parsed = JSON.parse(saved) as Partial<CleanHistory>;
        cleanHistory = {
          totalFreedBytes: Number(parsed.totalFreedBytes ?? 0),
          totalCleanRuns: Number(parsed.totalCleanRuns ?? 0),
          entries: Array.isArray(parsed.entries) ? parsed.entries : [],
        };
      }
      const savedExcl = localStorage.getItem(EXCLUSIONS_KEY);
      if (savedExcl) {
        const arr = JSON.parse(savedExcl);
        if (Array.isArray(arr)) excludedPaths = arr.map(String);
      }
      const savedTheme = localStorage.getItem(THEME_KEY);
      if (savedTheme === "light" || savedTheme === "dark") {
        theme = savedTheme;
      }
    } catch {
      // Ignore invalid localStorage
    }
    loadTrashInfo();
    checkForUpdates(true);
  });

  function toggleTheme() {
    theme = theme === "dark" ? "light" : "dark";
    try {
      localStorage.setItem(THEME_KEY, theme);
    } catch {
      // Ignore storage errors
    }
  }

  function saveExclusions(next: string[]) {
    excludedPaths = next;
    try {
      localStorage.setItem(EXCLUSIONS_KEY, JSON.stringify(next));
    } catch {
      // Ignore storage errors
    }
  }

  function excludePath(path: string, itemId: string, event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    if (!excludedPaths.includes(path)) {
      saveExclusions([...excludedPaths, path]);
    }
    const nextSel = new Set(selectedIds);
    nextSel.delete(itemId);
    selectedIds = nextSel;
  }

  function restoreExclusion(path: string) {
    saveExclusions(excludedPaths.filter((p) => p !== path));
  }

  function clearExclusions() {
    saveExclusions([]);
  }

  function saveHistory(freedBytes: number, deletedCount: number) {
    if (freedBytes <= 0 && deletedCount <= 0) return;
    const entry = { timestampMs: Date.now(), freedBytes, deletedCount };
    cleanHistory = {
      totalFreedBytes: cleanHistory.totalFreedBytes + freedBytes,
      totalCleanRuns: cleanHistory.totalCleanRuns + 1,
      entries: [entry, ...cleanHistory.entries].slice(0, 20),
    };
    try {
      localStorage.setItem(HISTORY_KEY, JSON.stringify(cleanHistory));
    } catch {
      // Ignore storage errors
    }
  }

  function isNewerVersion(latest: string, current: string): boolean {
    const a = latest.replace(/^v/i, "").split(".").map((n) => parseInt(n, 10) || 0);
    const b = current.replace(/^v/i, "").split(".").map((n) => parseInt(n, 10) || 0);
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
      const av = a[i] ?? 0;
      const bv = b[i] ?? 0;
      if (av > bv) return true;
      if (av < bv) return false;
    }
    return false;
  }

  async function checkForUpdates(silent = false) {
    if (!silent) {
      isCheckingUpdates = true;
    }
    try {
      const res = await fetch(
        "https://api.github.com/repos/pirotehnikng-cloud/AirPC/releases/latest",
        { headers: { Accept: "application/vnd.github+json" } }
      );
      if (!res.ok) return;
      const data = await res.json();
      const tag = String(data.tag_name ?? "").replace(/^v/i, "");
      if (!tag) return;
      updateInfo = {
        latestVersion: tag,
        url:
          data.html_url ||
          "https://github.com/pirotehnikng-cloud/AirPC/releases/latest",
        hasUpdate: isNewerVersion(tag, APP_VERSION),
      };
      updateCheckedOnce = true;
    } catch {
      // Silently ignore offline/network errors
    } finally {
      isCheckingUpdates = false;
    }
  }

  async function loadTrashInfo() {
    if (!isTauriRuntime()) return;
    try {
      trashInfo = await invoke<TrashInfo>("fetch_trash_info");
    } catch {
      // Ignore unsupported platforms
    }
  }

  async function confirmEmptyTrash() {
    showEmptyTrashModal = false;
    if (!isTauriRuntime()) return;
    isEmptyingTrash = true;
    errorMessage = null;
    try {
      await invoke("empty_os_trash");
      await loadTrashInfo();
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isEmptyingTrash = false;
    }
  }

  async function revealInFolder(path: string, event?: MouseEvent) {
    if (event) {
      event.preventDefault();
      event.stopPropagation();
    }
    if (!isTauriRuntime()) return;
    try {
      await invoke("reveal_path", { path });
    } catch (err) {
      errorMessage = String(err);
    }
  }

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
        return { id: cat.id, count: items.length, bytes };
      })
      .filter((c) => c.count > 0);
  });

  function getFilteredSortedItems(catId: string, items: CleanableItem[]): CleanableItem[] {
    const q = (searchQueries[catId] ?? "").trim().toLowerCase();
    const excl = new Set(excludedPaths);
    const filtered = items.filter((i) => {
      if (excl.has(i.path)) return false;
      if (!q) return true;
      return i.name.toLowerCase().includes(q) || i.path.toLowerCase().includes(q);
    });
    const mode = sortModes[catId] ?? "size";
    filtered.sort((a, b) => {
      if (mode === "date") {
        return (b.modifiedAtMs ?? 0) - (a.modifiedAtMs ?? 0);
      }
      return b.sizeBytes - a.sizeBytes;
    });
    return filtered;
  }

  function toggleSortMode(catId: string) {
    const cur = sortModes[catId] ?? "size";
    sortModes = { ...sortModes, [catId]: cur === "size" ? "date" : "size" };
  }

  function switchTab(tab: ActiveTab) {
    activeTab = tab;
    errorMessage = null;
    if ((tab === "analyzer" || tab === "duplicates") && quickPaths.length === 0) {
      loadQuickPaths();
    } else if (tab === "activity" && !activity && !isLoadingActivity) {
      loadActivity();
    } else if (tab === "startup" && !startupEntries && !isLoadingStartup) {
      loadStartup();
    } else if (tab === "apps" && !installedApps && !isLoadingApps) {
      loadInstalledApps();
    } else if (tab === "passport" && !passport && !isLoadingPassport) {
      loadPassport();
    }
  }

  async function scanDuplicates(targetPath: string) {
    const clean = targetPath.trim();
    if (!clean) return;
    dupInput = clean;
    isScanningDups = true;
    errorMessage = null;
    try {
      let res: DuplicateScanResult;
      if (isTauriRuntime()) {
        res = await invoke<DuplicateScanResult>("scan_duplicates", { path: clean });
      } else {
        await new Promise((r) => setTimeout(r, 300));
        res = {
          scannedPath: clean,
          totalWastedBytes: 420_000_000,
          groupCount: 1,
          durationMs: 510,
          groups: [
            {
              hash: "abc123",
              sizeBytes: 420_000_000,
              wastedBytes: 420_000_000,
              files: [
                { name: "video.mp4", path: `${clean}\\video.mp4`, modifiedAtMs: Date.now() - 20 * 86_400_000 },
                { name: "video (1).mp4", path: `${clean}\\video (1).mp4`, modifiedAtMs: Date.now() - 5 * 86_400_000 },
              ],
            },
          ],
        };
      }
      dupResult = res;
      const pre = new Set<string>();
      for (const g of res.groups) {
        // Keep the oldest (index 0) unchecked, check extra copies
        g.files.slice(1).forEach((f) => pre.add(f.path));
      }
      selectedDupPaths = pre;
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isScanningDups = false;
    }
  }

  const selectedDupBytes = $derived.by(() => {
    if (!dupResult) return 0;
    let sum = 0;
    for (const g of dupResult.groups) {
      for (const f of g.files) {
        if (selectedDupPaths.has(f.path)) sum += g.sizeBytes;
      }
    }
    return sum;
  });

  function toggleDupPath(path: string) {
    const next = new Set(selectedDupPaths);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    selectedDupPaths = next;
  }

  async function cleanSelectedDuplicates() {
    if (selectedDupPaths.size === 0) return;
    isCleaning = true;
    errorMessage = null;
    try {
      const paths = [...selectedDupPaths];
      if (isTauriRuntime()) {
        const res = await invoke<CleanResult>("clean_selected", { paths });
        saveHistory(res.freedBytes, res.deletedCount);
        await loadTrashInfo();
      } else {
        saveHistory(selectedDupBytes, paths.length);
      }
      if (dupInput) await scanDuplicates(dupInput);
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isCleaning = false;
    }
  }

  async function confirmKillApp() {
    if (!killTarget) return;
    const target = killTarget;
    killTarget = null;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        await invoke("kill_app", { rawName: target.rawName });
        await loadActivity();
      }
    } catch (err) {
      errorMessage = String(err);
    }
  }

  async function loadQuickPaths() {
    if (isTauriRuntime()) {
      try {
        quickPaths = await invoke<QuickPath[]>("get_quick_analyzer_paths");
      } catch {
        quickPaths = [];
      }
    } else {
      quickPaths = [
        { label: "Home", path: "C:\\Users\\Demo" },
        { label: "Downloads", path: "C:\\Users\\Demo\\Downloads" },
        { label: "C:\\", path: "C:\\" },
      ];
    }
  }

  async function analyzePath(targetPath: string) {
    const clean = targetPath.trim();
    if (!clean) return;
    analyzerInput = clean;
    isAnalyzing = true;
    errorMessage = null;
    try {
      if (analyzerMode === "large") {
        if (isTauriRuntime()) {
          largeFiles = await invoke<LargeFilesResult>("scan_large_files", {
            path: clean,
            minMb: minLargeMb,
          });
        } else {
          await new Promise((r) => setTimeout(r, 250));
          largeFiles = {
            scannedPath: clean,
            minMb: minLargeMb,
            totalBytes: 4_120_000_000,
            durationMs: 390,
            files: [
              { name: "backup-2025.iso", path: `${clean}\\backup-2025.iso`, sizeBytes: 3_120_000_000, fileCount: 1, isDir: false, modifiedAtMs: Date.now() - 40 * 86_400_000 },
              { name: "screen-recording.mp4", path: `${clean}\\Videos\\screen-recording.mp4`, sizeBytes: 1_000_000_000, fileCount: 1, isDir: false, modifiedAtMs: Date.now() - 12 * 86_400_000 },
            ],
          };
        }
      } else {
        if (isTauriRuntime()) {
          analysis = await invoke<DirectoryAnalysis>("analyze_path", { path: clean });
        } else {
          await new Promise((r) => setTimeout(r, 300));
          analysis = {
            currentPath: clean,
            parentPath: "C:\\",
            totalBytes: 120_000_000_000,
            durationMs: 420,
            entries: [
              { name: "Downloads", path: `${clean}\\Downloads`, sizeBytes: 64_000_000_000, fileCount: 412, isDir: true, modifiedAtMs: Date.now() - 86_400_000 },
              { name: "Projects", path: `${clean}\\Projects`, sizeBytes: 38_000_000_000, fileCount: 54000, isDir: true, modifiedAtMs: Date.now() - 5 * 86_400_000 },
            ],
          };
        }
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isAnalyzing = false;
    }
  }

  async function trashSingleFile(path: string) {
    isCleaning = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        const res = await invoke<CleanResult>("clean_selected", { paths: [path] });
        saveHistory(res.freedBytes, res.deletedCount);
        await loadTrashInfo();
      }
      if (largeFiles) {
        const remaining = largeFiles.files.filter((f) => f.path !== path);
        largeFiles = {
          ...largeFiles,
          files: remaining,
          totalBytes: remaining.reduce((a, f) => a + f.sizeBytes, 0),
        };
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isCleaning = false;
    }
  }

  async function runHealthCheck() {
    isCheckingHealth = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        healthVerdict = await invoke<HealthVerdict>("get_health_verdict");
      } else {
        await new Promise((r) => setTimeout(r, 350));
        healthVerdict = {
          cleanableBytes: 11_220_000_000,
          trashBytes: 2_400_000_000,
          startupEnabledCount: 5,
          memoryUsedPercent: 44,
          cpuPercent: 18.4,
          score: 88,
        };
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isCheckingHealth = false;
    }
  }

  async function loadAppDataLeftovers() {
    isScanningLeftovers = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        appdataLeftovers = await invoke<AppDataLeftover[]>("get_appdata_leftovers");
      } else {
        await new Promise((r) => setTimeout(r, 300));
        appdataLeftovers = [
          { name: "OldAppSetup", path: "C:\\Users\\Demo\\AppData\\Local\\OldAppSetup", location: "AppData\\Local", sizeBytes: 480_000_000, modifiedAtMs: Date.now() - 90 * 86_400_000 },
        ];
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isScanningLeftovers = false;
    }
  }

  async function trashLeftover(path: string) {
    isCleaning = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        const res = await invoke<CleanResult>("clean_selected", { paths: [path] });
        saveHistory(res.freedBytes, res.deletedCount);
        await loadTrashInfo();
      }
      if (appdataLeftovers) {
        appdataLeftovers = appdataLeftovers.filter((l) => l.path !== path);
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isCleaning = false;
    }
  }

  async function loadInstalledApps() {
    isLoadingApps = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        installedApps = await invoke<InstalledApp[]>("get_installed_apps");
      } else {
        await new Promise((r) => setTimeout(r, 200));
        installedApps = [
          { id: "1", name: "Visual Studio Code", publisher: "Microsoft Corporation", version: "1.96.0", installDate: "2025-11-10", estimatedBytes: 420_000_000, uninstallString: "unins000.exe" },
          { id: "2", name: "Telegram Desktop", publisher: "Telegram FZ-LLC", version: "5.9.0", installDate: "2025-08-22", estimatedBytes: 185_000_000, uninstallString: "unins000.exe" },
        ];
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingApps = false;
    }
  }

  async function launchUninstaller(app: InstalledApp) {
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        await invoke("run_app_uninstaller", { uninstallString: app.uninstallString });
      }
    } catch (err) {
      errorMessage = String(err);
    }
  }

  const filteredApps = $derived.by(() => {
    if (!installedApps) return [];
    const q = appsSearch.trim().toLowerCase();
    if (!q) return installedApps;
    return installedApps.filter(
      (a) =>
        a.name.toLowerCase().includes(q) ||
        a.publisher.toLowerCase().includes(q)
    );
  });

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
          minInstallerDays,
        });
      } else {
        isDemoMode = true;
        await new Promise((r) => setTimeout(r, 350));
        result = buildDemoScan(includeDevtools);
      }

      scanResult = result;
      const excl = new Set(excludedPaths);
      const nextSelected = new Set<string>();
      for (const cat of result.categories) {
        for (const item of cat.items) {
          if (!excl.has(item.path)) {
            nextSelected.add(item.id);
          }
        }
      }
      selectedIds = nextSelected;
      await loadTrashInfo();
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
        await new Promise((r) => setTimeout(r, 350));
        result = {
          freedBytes: selectedBytes,
          deletedCount: selectedPaths.length,
          skippedPaths: [],
          durationMs: 1100,
        };
      }
      cleanResult = result;
      saveHistory(result.freedBytes, result.deletedCount);
      await refreshAfterClean();
      await loadTrashInfo();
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
      minInstallerDays,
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
        await new Promise((r) => setTimeout(r, 250));
        activity = {
          globalCpuPercent: 18.4,
          totalMemoryBytes: 34_359_738_368,
          usedMemoryBytes: 15_200_000_000,
          topMemory: [
            { name: "Google Chrome", rawName: "chrome", processCount: 14, memoryBytes: 3_420_000_000, cpuPercent: 6.2 },
            { name: "Visual Studio Code", rawName: "code", processCount: 8, memoryBytes: 1_950_000_000, cpuPercent: 3.1 },
          ],
          topCpu: [
            { name: "Google Chrome", rawName: "chrome", processCount: 14, memoryBytes: 3_420_000_000, cpuPercent: 6.2 },
            { name: "Visual Studio Code", rawName: "code", processCount: 8, memoryBytes: 1_950_000_000, cpuPercent: 3.1 },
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
        await new Promise((r) => setTimeout(r, 200));
        startupEntries = [
          { id: "reg:Telegram", name: "Telegram Desktop", command: "\"Telegram.exe\" -autostart", source: "Registry (HKCU\\Run)", enabled: true },
          { id: "reg:Steam", name: "Steam", command: "\"steam.exe\" -silent", source: "Registry (Paused by AirPC)", enabled: false },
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
        await new Promise((r) => setTimeout(r, 200));
        passport = {
          hostName: "DEMO-PC",
          osName: "Windows",
          osVersion: "11 Pro (24H2)",
          kernelVersion: "26100",
          uptimeSeconds: 18420,
          cpuBrand: "AMD Ryzen 7 7840HS",
          physicalCores: 8,
          logicalCores: 16,
          totalMemoryBytes: 34_359_738_368,
          usedMemoryBytes: 15_200_000_000,
          disks: [
            { name: "System", mountPoint: "C:\\", fileSystem: "NTFS", kind: "SSD", totalBytes: 512_000_000_000, availableBytes: 142_000_000_000, isRemovable: false },
          ],
          physicalDisks: [
            { name: "Samsung SSD 990 PRO 1TB", mediaType: "SSD", healthStatus: "Healthy" },
          ],
          battery: { chargePercent: 84, status: "AC / Charging", healthPercent: 92, wearPercent: 8 },
        };
      }
      if (showDetailedPassport) {
        await loadDetailedPassport();
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingPassport = false;
    }
  }

  async function loadDetailedPassport() {
    isLoadingDetails = true;
    errorMessage = null;
    try {
      if (isTauriRuntime()) {
        detailedPassport = await invoke<DetailedPassport>("get_detailed_passport");
      } else {
        await new Promise((r) => setTimeout(r, 250));
        detailedPassport = {
          gpus: [
            { name: "NVIDIA GeForce RTX 4060 Laptop GPU", vramBytes: 8_589_934_592, driverVersion: "32.0.15.7615", resolution: "2560x1600", refreshRate: 165 },
            { name: "AMD Radeon 780M Graphics", vramBytes: 536_870_912, driverVersion: "31.0.24002.92", resolution: "2560x1600", refreshRate: 165 },
          ],
          ramModules: [
            { slot: "DIMM 0", manufacturer: "Samsung", partNumber: "M425R2GA3BB0-CWMOD", capacityBytes: 17_179_869_184, speedMhz: 5600, memoryType: "DDR5" },
            { slot: "DIMM 1", manufacturer: "Samsung", partNumber: "M425R2GA3BB0-CWMOD", capacityBytes: 17_179_869_184, speedMhz: 5600, memoryType: "DDR5" },
          ],
          motherboard: {
            manufacturer: "ASUSTeK COMPUTER INC.",
            product: "G614JV",
            biosVersion: "G614JV.329",
            biosDate: "2024-09-12",
            systemModel: "ASUS ROG Strix G16",
            architecture: "x86_64",
          },
          cpu: {
            name: "AMD Ryzen 7 7840HS w/ Radeon 780M Graphics",
            manufacturer: "AuthenticAMD",
            socket: "FP8",
            maxClockMhz: 3801,
            l2CacheKb: 8192,
            l3CacheKb: 16384,
            physicalCores: 8,
            logicalCores: 16,
          },
          networkAdapters: [
            { name: "Intel(R) Wi-Fi 6E AX211 160MHz", macAddress: "AA:BB:CC:DD:EE:FF", ips: ["192.168.1.42"] },
          ],
          audioDevices: [
            { name: "Realtek High Definition Audio", manufacturer: "Realtek" },
          ],
        };
      }
    } catch (err) {
      errorMessage = String(err);
    } finally {
      isLoadingDetails = false;
    }
  }

  async function toggleDetailedPassport() {
    showDetailedPassport = !showDetailedPassport;
    if (showDetailedPassport && !detailedPassport && !isLoadingDetails) {
      await loadDetailedPassport();
    }
  }

  function buildPassportText(): string {
    if (!passport || !detailedPassport) return "";
    const lines: string[] = [
      `=== AirPC Hardware Passport (v${APP_VERSION}) ===`,
      `Host: ${passport.hostName}`,
      `OS: ${passport.osName} ${passport.osVersion} (Kernel ${passport.kernelVersion})`,
      `Model: ${detailedPassport.motherboard.systemModel || "-"}`,
      `Motherboard: ${detailedPassport.motherboard.manufacturer} ${detailedPassport.motherboard.product}`,
      `BIOS: ${detailedPassport.motherboard.biosVersion} (${detailedPassport.motherboard.biosDate})`,
      `CPU: ${detailedPassport.cpu.name} (${detailedPassport.cpu.physicalCores}C/${detailedPassport.cpu.logicalCores}T, ${detailedPassport.cpu.maxClockMhz ?? "?"} MHz)`,
      `RAM: ${formatBytes(passport.totalMemoryBytes, lang)}`,
      ...detailedPassport.ramModules.map(
        (r) => `  - ${r.slot}: ${formatBytes(r.capacityBytes, lang)} ${r.memoryType} ${r.speedMhz ?? ""}MHz (${r.manufacturer} ${r.partNumber})`
      ),
      `GPU:`,
      ...detailedPassport.gpus.map(
        (g) => `  - ${g.name} (${g.vramBytes ? formatBytes(g.vramBytes, lang) : "N/A"}, driver ${g.driverVersion}, ${g.resolution}${g.refreshRate ? ` @ ${g.refreshRate}Hz` : ""})`
      ),
      `Drives:`,
      ...passport.disks.map(
        (d) => `  - ${d.mountPoint} ${d.kind} (${d.fileSystem}): ${formatBytes(d.availableBytes, lang)} free / ${formatBytes(d.totalBytes, lang)}`
      ),
    ];
    return lines.join("\n");
  }

  async function copyFullPassport() {
    const text = buildPassportText();
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      specsCopied = true;
      setTimeout(() => {
        specsCopied = false;
      }, 2000);
    } catch {
      // Ignore clipboard failures
    }
  }

  function downloadPassport(format: "txt" | "json") {
    if (!passport || !detailedPassport) return;
    const content =
      format === "json"
        ? JSON.stringify({ passport, detailed: detailedPassport }, null, 2)
        : buildPassportText();
    const mime = format === "json" ? "application/json" : "text/plain;charset=utf-8";
    const blob = new Blob([content], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `AirPC-Passport-${passport.hostName || "PC"}.${format}`;
    a.click();
    URL.revokeObjectURL(url);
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
      // Ignore clipboard failures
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
      case "games":
        return Gamepad2;
      case "system":
        return Wrench;
      case "devtools":
        return Code2;
      default:
        return HardDrive;
    }
  }
</script>

<div class="min-h-screen bg-slate-950 text-slate-100 {theme === 'light' ? 'theme-light' : ''}">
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
              v{APP_VERSION}
            </span>
            {#if updateInfo?.hasUpdate}
              <a
                href={updateInfo.url}
                target="_blank"
                rel="noreferrer"
                class="inline-flex items-center gap-1 rounded-full border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold text-amber-200 hover:bg-amber-500/25"
              >
                <Download class="h-3 w-3" />
                <span>v{updateInfo.latestVersion}</span>
              </a>
            {/if}
          </div>
          <p class="text-xs text-slate-400">{t.tagline}</p>
        </div>
      </div>

      <div class="flex items-center gap-2.5">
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

        <button
          type="button"
          onclick={() => (showAboutModal = true)}
          class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-700/80 bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-600 hover:text-white"
        >
          <Info class="h-3.5 w-3.5 text-sky-400" />
          <span>{t.aboutBtn}</span>
        </button>

        <button
          type="button"
          onclick={toggleTheme}
          title={t.themeToggleTitle}
          class="cursor-pointer rounded-lg border border-slate-700/80 bg-slate-900 p-1.5 text-slate-300 transition hover:border-slate-600 hover:text-white"
        >
          {#if theme === "dark"}
            <Sun class="h-3.5 w-3.5 text-amber-300" />
          {:else}
            <Moon class="h-3.5 w-3.5 text-sky-400" />
          {/if}
        </button>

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
      {#each [
        { id: "cleaner", icon: Trash2, label: t.tabs.cleaner },
        { id: "analyzer", icon: PieChart, label: t.tabs.analyzer },
        { id: "duplicates", icon: Files, label: t.tabs.duplicates },
        { id: "activity", icon: Activity, label: t.tabs.activity },
        { id: "startup", icon: Power, label: t.tabs.startup },
        { id: "apps", icon: Package, label: t.tabs.apps },
        { id: "passport", icon: Laptop, label: t.tabs.passport },
      ] as tab (tab.id)}
        {@const TabIcon = tab.icon}
        <button
          type="button"
          onclick={() => switchTab(tab.id as ActiveTab)}
          class="inline-flex shrink-0 cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-semibold transition {activeTab === tab.id
            ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/40'
            : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
        >
          <TabIcon class="h-3.5 w-3.5" />
          <span>{tab.label}</span>
        </button>
      {/each}
    </div>
  </header>

  <main class="mx-auto max-w-5xl space-y-6 px-6 py-6">
    {#if isDemoMode}
      <div class="rounded-xl border border-amber-500/30 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-200">
        {t.demoBadge}
      </div>
    {/if}

    {#if errorMessage}
      <div class="rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200">
        <strong class="font-semibold">{t.errorTitle}:</strong>
        {errorMessage}
      </div>
    {/if}

    <!-- TAB 1: CLEANER -->
    {#if activeTab === "cleaner"}
      <!-- One-Click PC Health Verdict -->
      <section class="rounded-2xl border border-slate-800 bg-gradient-to-r from-sky-500/10 via-slate-900/80 to-emerald-500/10 p-4">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex items-center gap-3">
            <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-sky-500/15 text-sky-400">
              <HeartPulse class="h-5 w-5" />
            </div>
            <div>
              <h2 class="text-sm font-bold text-white">{t.healthTitle}</h2>
              {#if healthVerdict}
                <p class="text-xs {healthVerdict.score >= 80 ? 'text-emerald-300' : 'text-amber-300'}">
                  {t.healthScoreLabel(healthVerdict.score)} — {healthVerdict.score >= 80 ? t.healthGoodText : t.healthWarnText}
                </p>
              {/if}
            </div>
          </div>
          <button
            type="button"
            onclick={runHealthCheck}
            disabled={isCheckingHealth}
            class="inline-flex cursor-pointer items-center gap-2 rounded-xl border border-sky-500/40 bg-sky-500/15 px-3.5 py-2 text-xs font-semibold text-sky-200 transition hover:bg-sky-500/25 disabled:opacity-50"
          >
            <RefreshCw class="h-3.5 w-3.5 {isCheckingHealth ? 'animate-spin' : ''}" />
            <span>{isCheckingHealth ? t.healthScanning : t.healthBtn}</span>
          </button>
        </div>

        {#if healthVerdict}
          <div class="mt-3 grid grid-cols-2 gap-2.5 border-t border-slate-800/70 pt-3 sm:grid-cols-4 text-xs">
            <div class="rounded-xl border border-slate-800/80 bg-slate-950/50 p-2.5">
              <p class="text-slate-400">{t.healthMetricCache}</p>
              <p class="mt-0.5 font-bold text-sky-300">{formatBytes(healthVerdict.cleanableBytes, lang)}</p>
            </div>
            <div class="rounded-xl border border-slate-800/80 bg-slate-950/50 p-2.5">
              <p class="text-slate-400">{t.healthMetricTrash}</p>
              <p class="mt-0.5 font-bold text-amber-300">{formatBytes(healthVerdict.trashBytes, lang)}</p>
            </div>
            <button
              type="button"
              onclick={() => switchTab("startup")}
              class="cursor-pointer rounded-xl border border-slate-800/80 bg-slate-950/50 p-2.5 text-left hover:border-sky-500/40"
            >
              <p class="text-slate-400">{t.healthMetricStartup}</p>
              <p class="mt-0.5 font-bold text-white">{healthVerdict.startupEnabledCount}</p>
            </button>
            <button
              type="button"
              onclick={() => switchTab("activity")}
              class="cursor-pointer rounded-xl border border-slate-800/80 bg-slate-950/50 p-2.5 text-left hover:border-sky-500/40"
            >
              <p class="text-slate-400">{t.healthMetricLoad}</p>
              <p class="mt-0.5 font-bold text-emerald-300">{healthVerdict.memoryUsedPercent}% / {healthVerdict.cpuPercent.toFixed(0)}%</p>
            </button>
          </div>
        {/if}
      </section>

      {#if cleanHistory.totalFreedBytes > 0}
        <div class="rounded-xl border border-emerald-500/25 bg-emerald-500/10 px-4 py-2 text-xs text-emerald-200">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <Sparkles class="h-3.5 w-3.5 text-emerald-400" />
              <span class="font-semibold">
                {t.lifetimeFreedLabel(
                  formatBytes(cleanHistory.totalFreedBytes, lang),
                  cleanHistory.totalCleanRuns
                )}
              </span>
            </div>
            {#if cleanHistory.entries.length > 0}
              <button
                type="button"
                onclick={() => (showHistory = !showHistory)}
                class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-emerald-500/30 bg-emerald-500/10 px-2 py-0.5 text-[11px] font-medium text-emerald-200 hover:bg-emerald-500/20"
              >
                <History class="h-3 w-3" />
                <span>{t.historyToggle}</span>
              </button>
            {/if}
          </div>
          {#if showHistory && cleanHistory.entries.length > 0}
            <div class="mt-2 space-y-1 border-t border-emerald-500/20 pt-2 text-[11px] text-emerald-100/80">
              {#each cleanHistory.entries as h}
                <div class="flex items-center justify-between">
                  <span>{formatDateTime(h.timestampMs, lang)}</span>
                  <span class="font-semibold">
                    {formatBytes(h.freedBytes, lang)} • {t.historyDeletedCount(h.deletedCount)}
                  </span>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if cleanResult}
        <section class="rounded-2xl border border-emerald-500/40 bg-gradient-to-br from-emerald-500/15 via-slate-900 to-sky-500/10 p-6 shadow-lg">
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
                {t.freedBannerSub(cleanResult.deletedCount, cleanResult.skippedPaths.length)}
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

      <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 shadow-sm">
        <div class="flex flex-col justify-between gap-4 lg:flex-row lg:items-center">
          <div class="grid grid-cols-2 gap-4 sm:flex sm:items-center sm:gap-8">
            <div>
              <p class="text-xs font-medium text-slate-400">{t.foundTotalLabel}</p>
              <p class="mt-0.5 text-2xl font-bold text-white">
                {scanResult ? formatBytes(scanResult.totalBytes, lang) : "—"}
              </p>
            </div>
            <div>
              <p class="text-xs font-medium text-slate-400">{t.selectedToFreeLabel}</p>
              <p class="mt-0.5 text-2xl font-bold text-sky-400">
                {scanResult ? formatBytes(selectedBytes, lang) : "—"}
              </p>
            </div>
            {#if scanResult}
              <div>
                <p class="text-xs font-medium text-slate-400">{t.scanTimeLabel}</p>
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
              class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-sky-500 px-4 py-2.5 text-sm font-semibold text-slate-950 shadow-sm transition hover:bg-sky-400 disabled:opacity-50"
            >
              <RefreshCw class="h-4 w-4 {isScanning ? 'animate-spin' : ''}" />
              <span>{isScanning ? t.scanningBtn : scanResult ? t.rescanBtn : t.scanBtn}</span>
            </button>

            {#if scanResult && selectedPaths.length > 0}
              <button
                type="button"
                onclick={() => (showConfirmModal = true)}
                disabled={isCleaning || isScanning}
                class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-emerald-500 px-4 py-2.5 text-sm font-semibold text-slate-950 shadow-sm transition hover:bg-emerald-400 disabled:opacity-50"
              >
                <Trash2 class="h-4 w-4" />
                <span>
                  {isCleaning ? t.cleaningBtn : `${t.cleanBtn} (${formatBytes(selectedBytes, lang)})`}
                </span>
              </button>
            {/if}
          </div>
        </div>

        <div class="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800/80 pt-3.5">
          <div class="flex items-center gap-2">
            <label class="flex cursor-pointer items-center gap-2.5 text-sm">
              <input
                type="checkbox"
                bind:checked={includeDevtools}
                class="h-4 w-4 rounded border-slate-600 bg-slate-800 text-sky-500 focus:ring-sky-500"
              />
              <span class="font-medium text-slate-200">{t.devToggleLabel}</span>
              <span class="hidden text-xs text-slate-400 sm:inline">— {t.devToggleHint}</span>
            </label>
            <div class="group/dev relative">
              <HelpCircle class="h-4 w-4 cursor-help text-slate-500 hover:text-sky-400" />
              <div class="pointer-events-none absolute bottom-full left-0 z-40 mb-2 w-72 rounded-xl border border-slate-700 bg-slate-900 p-3 text-xs leading-relaxed text-slate-200 opacity-0 shadow-xl transition-opacity group-hover/dev:opacity-100">
                {t.devTooltip}
              </div>
            </div>
          </div>

          <!-- Exclusions & Installer Age Selector -->
          <div class="flex flex-wrap items-center gap-3 text-xs">
            {#if excludedPaths.length > 0}
              <button
                type="button"
                onclick={() => (showExclusionsModal = true)}
                class="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1 font-medium text-slate-200 hover:border-sky-500/40"
              >
                <EyeOff class="h-3.5 w-3.5 text-sky-400" />
                <span>{t.exclusionsTitle(excludedPaths.length)}</span>
              </button>
            {/if}
            <span class="text-slate-400">{t.installerAgeLabel}:</span>
            <div class="flex rounded-lg border border-slate-800 bg-slate-950 p-0.5">
              {#each AGE_OPTIONS as days}
                <button
                  type="button"
                  onclick={() => {
                    minInstallerDays = days;
                    if (scanResult) runScan();
                  }}
                  class="cursor-pointer rounded-md px-2 py-1 font-medium transition {minInstallerDays === days
                    ? 'bg-sky-500 text-slate-950'
                    : 'text-slate-400 hover:text-slate-200'}"
                >
                  {t.daysOption(days)}
                </button>
              {/each}
            </div>
          </div>
        </div>
      </section>

      <!-- OS Trash Card -->
      {#if trashInfo && trashInfo.supported && (trashInfo.itemCount > 0 || trashInfo.sizeBytes > 0)}
        <section class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-800 bg-slate-900/60 px-5 py-3.5">
          <div class="flex items-center gap-3">
            <Trash2 class="h-5 w-5 text-amber-400" />
            <div>
              <p class="text-sm font-semibold text-white">{t.trashTitle}</p>
              <p class="text-xs text-slate-400">
                {t.trashItems(trashInfo.itemCount)} • {formatBytes(trashInfo.sizeBytes, lang)}
              </p>
            </div>
          </div>
          <button
            type="button"
            onclick={() => (showEmptyTrashModal = true)}
            disabled={isEmptyingTrash}
            class="cursor-pointer rounded-xl border border-rose-500/40 bg-rose-500/15 px-3.5 py-2 text-xs font-semibold text-rose-200 transition hover:bg-rose-500/25 disabled:opacity-50"
          >
            {isEmptyingTrash ? t.emptyingTrashBtn : t.emptyTrashBtn}
          </button>
        </section>
      {/if}

      {#if !scanResult && !isScanning}
        <section class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/30 p-10 text-center">
          <HardDrive class="mx-auto h-10 w-10 text-sky-400" />
          <h2 class="mt-3 text-lg font-semibold text-white">{t.welcomeTitle}</h2>
          <p class="mx-auto mt-1.5 max-w-xl text-sm text-slate-400">{t.welcomeText}</p>
        </section>
      {/if}

      {#if scanResult}
        <section class="space-y-3">
          {#each scanResult.categories as cat (cat.id)}
            {@const copy = t.categories[cat.id] ?? { title: cat.id, description: "", safetyNote: "", tooltipDetail: "" }}
            {@const Icon = categoryIcon(cat.id)}
            {@const isExpanded = expandedCategories.has(cat.id)}
            {@const checkedCount = cat.items.filter((i) => selectedIds.has(i.id)).length}
            {@const allChecked = cat.items.length > 0 && checkedCount === cat.items.length}
            {@const catSelectedBytes = cat.items.filter((i) => selectedIds.has(i.id)).reduce((acc, i) => acc + i.sizeBytes, 0)}
            {@const visibleItems = getFilteredSortedItems(cat.id, cat.items)}
            {@const sortMode = sortModes[cat.id] ?? "size"}

            <div class="rounded-2xl border border-slate-800 bg-slate-900/70 transition hover:border-slate-700">
              <div class="flex flex-col gap-3 p-5 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex items-start gap-3.5">
                  <input
                    type="checkbox"
                    checked={allChecked}
                    indeterminate={checkedCount > 0 && !allChecked}
                    disabled={cat.items.length === 0}
                    onchange={() => toggleCategorySelection(cat.id)}
                    aria-label={copy.title}
                    class="mt-1 h-4 w-4 cursor-pointer rounded border-slate-600 bg-slate-800 text-sky-500 disabled:opacity-40"
                  />
                  <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-slate-800 text-sky-400">
                    <Icon class="h-5 w-5" />
                  </div>
                  <div class="space-y-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <h3 class="text-base font-semibold text-white">{copy.title}</h3>
                      <span class="rounded-md bg-slate-800 px-2 py-0.5 text-xs text-slate-300">
                        {t.itemsFound(cat.items.length)}
                      </span>
                      {#if copy.tooltipDetail}
                        <div class="group/cat relative">
                          <HelpCircle class="h-4 w-4 cursor-help text-slate-500 hover:text-sky-400" />
                          <div class="pointer-events-none absolute bottom-full left-0 z-40 mb-2 w-72 rounded-xl border border-slate-700 bg-slate-900 p-3 text-xs leading-relaxed text-slate-200 opacity-0 shadow-xl transition-opacity group-hover/cat:opacity-100">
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
                    <p class="text-lg font-bold text-white">{formatBytes(cat.totalBytes, lang)}</p>
                    {#if cat.items.length > 0 && catSelectedBytes !== cat.totalBytes}
                      <p class="text-xs text-sky-400">{formatBytes(catSelectedBytes, lang)}</p>
                    {/if}
                  </div>
                  {#if cat.items.length > 0}
                    <button
                      type="button"
                      onclick={() => toggleExpand(cat.id)}
                      class="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-slate-700 bg-slate-800/80 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700"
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
                <div class="border-t border-slate-800/70 px-5 py-2.5 text-xs text-slate-500">
                  {t.emptyCategory}
                </div>
              {:else if isExpanded}
                <!-- Search & Sort toolbar -->
                <div class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-800/80 bg-slate-900/50 px-5 py-2.5">
                  <div class="relative flex-1 min-w-[200px]">
                    <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-500" />
                    <input
                      type="text"
                      value={searchQueries[cat.id] ?? ""}
                      oninput={(e) => {
                        searchQueries = { ...searchQueries, [cat.id]: (e.currentTarget as HTMLInputElement).value };
                      }}
                      placeholder={t.searchPlaceholder}
                      class="w-full rounded-lg border border-slate-800 bg-slate-950 py-1.5 pl-8 pr-3 text-xs text-slate-200 placeholder-slate-500 focus:border-sky-500 focus:outline-none"
                    />
                  </div>
                  <button
                    type="button"
                    onclick={() => toggleSortMode(cat.id)}
                    class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700"
                  >
                    <ArrowUpDown class="h-3.5 w-3.5 text-sky-400" />
                    <span>{sortMode === "size" ? t.sortBySize : t.sortByDate}</span>
                  </button>
                </div>

                <div class="divide-y divide-slate-800/60 border-t border-slate-800/80 bg-slate-950/50">
                  {#if visibleItems.length === 0}
                    <div class="px-5 py-4 text-center text-xs text-slate-500">
                      {t.noSearchMatches}
                    </div>
                  {/if}
                  {#each visibleItems as item (item.id)}
                    {@const shortDate = formatDateShort(item.modifiedAtMs, lang)}
                    {@const relAge = formatRelativeAge(item.modifiedAtMs, lang)}
                    {@const fullDate = formatDateTime(item.modifiedAtMs, lang)}

                    <label class="group/item relative flex cursor-pointer items-center justify-between gap-4 px-5 py-2.5 transition hover:bg-slate-900/80">
                      <div class="flex min-w-0 items-center gap-3">
                        <input
                          type="checkbox"
                          checked={selectedIds.has(item.id)}
                          onchange={() => toggleItem(item.id)}
                          class="h-4 w-4 shrink-0 rounded border-slate-600 bg-slate-800 text-sky-500"
                        />
                        <div class="min-w-0">
                          <div class="flex flex-wrap items-center gap-2">
                            <p class="truncate text-sm font-medium text-slate-200">{item.name}</p>
                            {#if item.modifiedAtMs}
                              <span class="inline-flex items-center gap-1 rounded-md border border-slate-800 bg-slate-900/90 px-1.5 py-0.5 text-[11px] text-slate-400">
                                <Calendar class="h-3 w-3 text-slate-500" />
                                <span>{shortDate}</span>
                                {#if relAge}
                                  <span class="text-slate-500">({relAge})</span>
                                {/if}
                              </span>
                            {/if}
                          </div>
                          <p class="truncate text-xs text-slate-500">{item.path}</p>
                        </div>
                      </div>

                      <div class="flex shrink-0 items-center gap-2">
                        <button
                          type="button"
                          title={t.excludeBtn}
                          onclick={(e) => excludePath(item.path, item.id, e)}
                          class="cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 transition hover:border-amber-500/40 hover:text-amber-300"
                        >
                          <EyeOff class="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          title={t.revealBtn}
                          onclick={(e) => revealInFolder(item.path, e)}
                          class="cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 transition hover:border-sky-500/40 hover:text-sky-300"
                        >
                          <FolderOpen class="h-3.5 w-3.5" />
                        </button>
                        <div class="min-w-[68px] text-right">
                          <p class="text-sm font-semibold text-slate-200">{formatBytes(item.sizeBytes, lang)}</p>
                          <p class="text-[11px] text-slate-500">{t.filesCount(item.fileCount)}</p>
                        </div>
                      </div>

                      <div class="pointer-events-none absolute bottom-full left-12 z-40 mb-1.5 hidden w-96 max-w-[calc(100%-3rem)] rounded-xl border border-slate-700 bg-slate-900/95 p-3.5 text-xs shadow-2xl backdrop-blur group-hover/item:block">
                        <p class="font-semibold text-white">{item.name}</p>
                        <p class="mt-1 break-all font-mono text-[11px] text-slate-400">{item.path}</p>
                        <div class="mt-2 grid grid-cols-2 gap-2 border-t border-slate-800 pt-2 text-[11px]">
                          <div>
                            <span class="text-slate-400">{t.modifiedLabel}:</span>
                            <span class="ml-1 font-medium text-slate-200">{fullDate}</span>
                          </div>
                          <div>
                            <span class="text-slate-400">{t.typeLabel}:</span>
                            <span class="ml-1 font-medium text-slate-200">{item.isDir ? t.typeFolder : t.typeFile}</span>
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

    <!-- TAB 2: DISK ANALYZER -->
    {:else if activeTab === "analyzer"}
      <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 class="text-lg font-bold text-white">{t.analyzerTitle}</h2>
            <p class="mt-0.5 text-xs text-slate-400">{t.analyzerSubtitle}</p>
          </div>
          <div class="flex rounded-xl border border-slate-800 bg-slate-950 p-0.5 text-xs font-semibold">
            <button
              type="button"
              onclick={() => (analyzerMode = "folders")}
              class="cursor-pointer rounded-lg px-3 py-1.5 transition {analyzerMode === 'folders'
                ? 'bg-sky-500 text-slate-950'
                : 'text-slate-400 hover:text-slate-200'}"
            >
              {t.analyzerModeFolders}
            </button>
            <button
              type="button"
              onclick={() => (analyzerMode = "large")}
              class="cursor-pointer rounded-lg px-3 py-1.5 transition {analyzerMode === 'large'
                ? 'bg-sky-500 text-slate-950'
                : 'text-slate-400 hover:text-slate-200'}"
            >
              {t.analyzerModeLargeFiles}
            </button>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="flex flex-wrap gap-2">
            {#each quickPaths as qp}
              <button
                type="button"
                onclick={() => analyzePath(qp.path)}
                class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-sky-500/40 hover:text-sky-300"
              >
                <HardDrive class="h-3.5 w-3.5" />
                <span>{qp.label}</span>
              </button>
            {/each}
          </div>

          {#if analyzerMode === "large"}
            <div class="flex items-center gap-2 text-xs">
              <span class="text-slate-400">{t.largeFilesMinLabel}:</span>
              <div class="flex rounded-lg border border-slate-800 bg-slate-950 p-0.5">
                {#each LARGE_MB_OPTIONS as mb}
                  <button
                    type="button"
                    onclick={() => {
                      minLargeMb = mb;
                      if (analyzerInput) analyzePath(analyzerInput);
                    }}
                    class="cursor-pointer rounded-md px-2 py-1 font-medium transition {minLargeMb === mb
                      ? 'bg-sky-500 text-slate-950'
                      : 'text-slate-400 hover:text-slate-200'}"
                  >
                    {mb >= 1024 ? "1 GB" : `${mb} MB`}
                  </button>
                {/each}
              </div>
            </div>
          {/if}
        </div>

        <div class="flex flex-wrap gap-2">
          {#if analyzerMode === "folders" && analysis?.parentPath}
            <button
              type="button"
              onclick={() => analyzePath(analysis!.parentPath!)}
              disabled={isAnalyzing}
              class="inline-flex cursor-pointer items-center gap-1 rounded-xl border border-slate-700 bg-slate-800 px-3 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-700"
            >
              <ArrowUp class="h-3.5 w-3.5" />
              <span>{t.analyzerUpBtn}</span>
            </button>
          {/if}
          <input
            type="text"
            bind:value={analyzerInput}
            placeholder={t.analyzerPathPlaceholder}
            onkeydown={(e) => {
              if (e.key === "Enter") analyzePath(analyzerInput);
            }}
            class="min-w-[240px] flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-sm text-white placeholder-slate-500 focus:border-sky-500 focus:outline-none"
          />
          <button
            type="button"
            onclick={() => analyzePath(analyzerInput)}
            disabled={isAnalyzing || !analyzerInput.trim()}
            class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            <RefreshCw class="h-3.5 w-3.5 {isAnalyzing ? 'animate-spin' : ''}" />
            <span>{t.analyzerScanBtn}</span>
          </button>
        </div>
      </section>

      {#if analyzerMode === "folders"}
        {#if !analysis && !isAnalyzing}
          <section class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/30 p-10 text-center text-sm text-slate-400">
            {t.analyzerEmpty}
          </section>
        {:else if analysis}
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-400">
              <span class="font-mono text-slate-200">{analysis.currentPath}</span>
              <span>{t.analyzerTopLabel(analysis.entries.length, formatDuration(analysis.durationMs, lang))}</span>
            </div>

            <div class="space-y-2.5">
              {#each analysis.entries as entry (entry.path)}
                {@const pct = analysis.totalBytes > 0 ? Math.max(2, Math.round((entry.sizeBytes / analysis.totalBytes) * 100)) : 0}
                <div class="rounded-xl border border-slate-800/80 bg-slate-950/50 p-3">
                  <div class="flex items-center justify-between gap-3">
                    <div class="flex min-w-0 items-center gap-2.5">
                      {#if entry.isDir}
                        <button
                          type="button"
                          onclick={() => analyzePath(entry.path)}
                          class="flex min-w-0 cursor-pointer items-center gap-2 text-left text-sm font-semibold text-sky-300 hover:underline"
                        >
                          <Folder class="h-4 w-4 shrink-0 text-sky-400" />
                          <span class="truncate">{entry.name}</span>
                        </button>
                      {:else}
                        <span class="truncate text-sm font-medium text-white">{entry.name}</span>
                      {/if}
                      {#if entry.modifiedAtMs}
                        <span class="hidden rounded bg-slate-900 px-1.5 py-0.5 text-[11px] text-slate-500 sm:inline">
                          {formatDateShort(entry.modifiedAtMs, lang)}
                        </span>
                      {/if}
                    </div>

                    <div class="flex shrink-0 items-center gap-3">
                      <button
                        type="button"
                        title={t.revealBtn}
                        onclick={(e) => revealInFolder(entry.path, e)}
                        class="cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 hover:border-sky-500/40 hover:text-sky-300"
                      >
                        <FolderOpen class="h-3.5 w-3.5" />
                      </button>
                      <div class="text-right">
                        <p class="text-sm font-bold text-white">{formatBytes(entry.sizeBytes, lang)}</p>
                        <p class="text-[11px] text-slate-500">{pct}%</p>
                      </div>
                    </div>
                  </div>
                  <div class="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-slate-800">
                    <div class="h-full rounded-full bg-sky-500" style="width: {pct}%"></div>
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {/if}
      {:else}
        {#if !largeFiles && !isAnalyzing}
          <section class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/30 p-10 text-center text-sm text-slate-400">
            {t.analyzerEmpty}
          </section>
        {:else if largeFiles && largeFiles.files.length === 0}
          <section class="rounded-2xl border border-emerald-500/30 bg-emerald-500/10 p-8 text-center text-sm font-medium text-emerald-200">
            {t.largeFilesNone}
          </section>
        {:else if largeFiles}
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
            <div class="text-xs font-medium text-slate-300">
              {t.largeFilesSummary(largeFiles.files.length, formatBytes(largeFiles.totalBytes, lang), formatDuration(largeFiles.durationMs, lang))}
            </div>
            <div class="divide-y divide-slate-800/60 rounded-xl border border-slate-800/80 bg-slate-950/50">
              {#each largeFiles.files as file (file.path)}
                <div class="flex items-center justify-between gap-3 px-4 py-2.5">
                  <div class="min-w-0">
                    <div class="flex items-center gap-2">
                      <span class="truncate text-sm font-medium text-white">{file.name}</span>
                      {#if file.modifiedAtMs}
                        <span class="rounded bg-slate-900 px-1.5 py-0.5 text-[11px] text-slate-500">
                          {formatDateShort(file.modifiedAtMs, lang)}
                        </span>
                      {/if}
                    </div>
                    <p class="truncate text-xs text-slate-500">{file.path}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-2">
                    <span class="text-sm font-bold text-sky-300">{formatBytes(file.sizeBytes, lang)}</span>
                    <button
                      type="button"
                      title={t.revealBtn}
                      onclick={(e) => revealInFolder(file.path, e)}
                      class="cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 hover:border-sky-500/40 hover:text-sky-300"
                    >
                      <FolderOpen class="h-3.5 w-3.5" />
                    </button>
                    <button
                      type="button"
                      title={t.cleanBtn}
                      onclick={() => trashSingleFile(file.path)}
                      class="cursor-pointer rounded-lg border border-rose-500/30 bg-rose-500/10 p-1.5 text-rose-300 hover:bg-rose-500/20"
                    >
                      <Trash2 class="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {/if}
      {/if}

    <!-- TAB: DUPLICATES -->
    {:else if activeTab === "duplicates"}
      <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div>
          <h2 class="text-lg font-bold text-white">{t.duplicatesTitle}</h2>
          <p class="mt-0.5 text-xs text-slate-400">{t.duplicatesSubtitle}</p>
        </div>

        <div class="flex flex-wrap gap-2">
          {#each quickPaths as qp}
            <button
              type="button"
              onclick={() => scanDuplicates(qp.path)}
              class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-sky-500/40 hover:text-sky-300"
            >
              <Folder class="h-3.5 w-3.5" />
              <span>{qp.label}</span>
            </button>
          {/each}
        </div>

        <div class="flex flex-wrap gap-2">
          <input
            type="text"
            bind:value={dupInput}
            placeholder={t.analyzerPathPlaceholder}
            onkeydown={(e) => {
              if (e.key === "Enter") scanDuplicates(dupInput);
            }}
            class="min-w-[240px] flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-sm text-white placeholder-slate-500 focus:border-sky-500 focus:outline-none"
          />
          <button
            type="button"
            onclick={() => scanDuplicates(dupInput)}
            disabled={isScanningDups || !dupInput.trim()}
            class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            <RefreshCw class="h-3.5 w-3.5 {isScanningDups ? 'animate-spin' : ''}" />
            <span>{isScanningDups ? t.duplicatesScanningBtn : t.duplicatesScanBtn}</span>
          </button>
          {#if dupResult && selectedDupPaths.size > 0}
            <button
              type="button"
              onclick={cleanSelectedDuplicates}
              disabled={isCleaning}
              class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-emerald-400 disabled:opacity-50"
            >
              <Trash2 class="h-3.5 w-3.5" />
              <span>{t.duplicatesMoveSelected(selectedDupPaths.size, formatBytes(selectedDupBytes, lang))}</span>
            </button>
          {/if}
        </div>
      </section>

      {#if !dupResult && !isScanningDups}
        <section class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/30 p-10 text-center text-sm text-slate-400">
          {t.duplicatesEmpty}
        </section>
      {:else if dupResult && dupResult.groups.length === 0}
        <section class="rounded-2xl border border-emerald-500/30 bg-emerald-500/10 p-8 text-center text-sm font-medium text-emerald-200">
          {t.duplicatesNoneFound}
        </section>
      {:else if dupResult}
        <div class="rounded-xl border border-slate-800 bg-slate-900/60 px-4 py-2.5 text-xs font-medium text-slate-300">
          {t.duplicatesSummary(dupResult.groupCount, formatBytes(dupResult.totalWastedBytes, lang), formatDuration(dupResult.durationMs, lang))}
        </div>

        <section class="space-y-3">
          {#each dupResult.groups as group (group.hash)}
            <div class="rounded-2xl border border-slate-800 bg-slate-900/70">
              <div class="flex items-center justify-between border-b border-slate-800/80 px-4 py-2.5 text-xs">
                <span class="font-mono text-slate-400">SHA-256: {group.hash.slice(0, 12)}…</span>
                <span class="font-semibold text-amber-300">{formatBytes(group.sizeBytes, lang)} × {group.files.length}</span>
              </div>
              <div class="divide-y divide-slate-800/60">
                {#each group.files as file, idx (file.path)}
                  <label class="flex cursor-pointer items-center justify-between gap-3 px-4 py-2.5 hover:bg-slate-950/60">
                    <div class="flex min-w-0 items-center gap-3">
                      <input
                        type="checkbox"
                        checked={selectedDupPaths.has(file.path)}
                        onchange={() => toggleDupPath(file.path)}
                        class="h-4 w-4 shrink-0 rounded border-slate-600 bg-slate-800 text-sky-500"
                      />
                      <div class="min-w-0">
                        <div class="flex items-center gap-2">
                          <span class="truncate text-sm font-medium text-slate-200">{file.name}</span>
                          {#if idx === 0}
                            <span class="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-300">
                              {t.duplicatesKeepBadge}
                            </span>
                          {/if}
                        </div>
                        <p class="truncate text-xs text-slate-500">{file.path}</p>
                      </div>
                    </div>
                    <button
                      type="button"
                      title={t.revealBtn}
                      onclick={(e) => revealInFolder(file.path, e)}
                      class="shrink-0 cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 hover:border-sky-500/40 hover:text-sky-300"
                    >
                      <FolderOpen class="h-3.5 w-3.5" />
                    </button>
                  </label>
                {/each}
              </div>
            </div>
          {/each}
        </section>
      {/if}

    <!-- TAB 3: WHAT'S SLOW? (ACTIVITY) -->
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
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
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
            <p class="mt-1 text-xl font-bold text-sky-400">{activity.globalCpuPercent.toFixed(1)}%</p>
          </div>
        </div>

        <div class="grid gap-4 lg:grid-cols-2">
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Cpu class="h-4 w-4 text-sky-400" />
              <span>{t.activityTopRam}</span>
            </h3>
            <div class="space-y-2.5">
              {#each activity.topMemory as app}
                <div class="flex items-center justify-between gap-2 rounded-xl border border-slate-800/80 bg-slate-950/50 px-3.5 py-2.5">
                  <div class="min-w-0">
                    <p class="truncate text-sm font-medium text-white">{app.name}</p>
                    <p class="text-[11px] text-slate-500">{t.activityProcesses(app.processCount)}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-2">
                    <p class="text-sm font-bold text-sky-300">{formatBytes(app.memoryBytes, lang)}</p>
                    {#if !PROTECTED_APPS.has(app.rawName)}
                      <button
                        type="button"
                        title={t.killAppBtn}
                        onclick={() => (killTarget = app)}
                        class="cursor-pointer rounded-lg border border-rose-500/30 bg-rose-500/10 p-1 text-rose-300 hover:bg-rose-500/20"
                      >
                        <SquareX class="h-3.5 w-3.5" />
                      </button>
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
          </section>

          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Activity class="h-4 w-4 text-emerald-400" />
              <span>{t.activityTopCpu}</span>
            </h3>
            <div class="space-y-2.5">
              {#each activity.topCpu as app}
                <div class="flex items-center justify-between gap-2 rounded-xl border border-slate-800/80 bg-slate-950/50 px-3.5 py-2.5">
                  <div class="min-w-0">
                    <p class="truncate text-sm font-medium text-white">{app.name}</p>
                    <p class="text-[11px] text-slate-500">{t.activityProcesses(app.processCount)}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-2">
                    <p class="text-sm font-bold text-emerald-300">{app.cpuPercent.toFixed(1)}%</p>
                    {#if !PROTECTED_APPS.has(app.rawName)}
                      <button
                        type="button"
                        title={t.killAppBtn}
                        onclick={() => (killTarget = app)}
                        class="cursor-pointer rounded-lg border border-rose-500/30 bg-rose-500/10 p-1 text-rose-300 hover:bg-rose-500/20"
                      >
                        <SquareX class="h-3.5 w-3.5" />
                      </button>
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
          </section>
        </div>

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

    <!-- TAB 4: STARTUP AUDITOR -->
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
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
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

    <!-- TAB: INSTALLED APPS -->
    {:else if activeTab === "apps"}
      <section class="flex flex-col justify-between gap-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5 sm:flex-row sm:items-center">
        <div>
          <h2 class="text-lg font-bold text-white">{t.appsTitle}</h2>
          <p class="mt-0.5 text-xs text-slate-400">{t.appsSubtitle}</p>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onclick={loadAppDataLeftovers}
            disabled={isScanningLeftovers}
            class="inline-flex cursor-pointer items-center gap-2 rounded-xl border border-amber-500/40 bg-amber-500/15 px-3.5 py-2 text-xs font-semibold text-amber-200 hover:bg-amber-500/25 disabled:opacity-50"
          >
            <Search class="h-3.5 w-3.5 {isScanningLeftovers ? 'animate-spin' : ''}" />
            <span>{isScanningLeftovers ? t.appsLeftoversScanning : t.appsLeftoversBtn}</span>
          </button>
          <button
            type="button"
            onclick={loadInstalledApps}
            disabled={isLoadingApps}
            class="inline-flex cursor-pointer items-center gap-2 rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            <RefreshCw class="h-3.5 w-3.5 {isLoadingApps ? 'animate-spin' : ''}" />
            <span>{t.startupRefresh}</span>
          </button>
        </div>
      </section>

      {#if appdataLeftovers}
        <section class="rounded-2xl border border-amber-500/30 bg-slate-900/70 p-5 space-y-3">
          <div>
            <h3 class="text-sm font-bold text-amber-300">{t.appsLeftoversTitle}</h3>
            <p class="mt-0.5 text-xs text-slate-400">{t.appsLeftoversHint}</p>
          </div>
          {#if appdataLeftovers.length === 0}
            <p class="text-xs text-emerald-300">{t.appsLeftoversEmpty}</p>
          {:else}
            <div class="divide-y divide-slate-800/60 rounded-xl border border-slate-800/80 bg-slate-950/50">
              {#each appdataLeftovers as item (item.path)}
                <div class="flex items-center justify-between gap-3 px-4 py-2.5">
                  <div class="min-w-0">
                    <div class="flex items-center gap-2">
                      <span class="truncate text-sm font-medium text-white">{item.name}</span>
                      <span class="rounded bg-slate-900 px-1.5 py-0.5 text-[10px] text-slate-400">{item.location}</span>
                      {#if item.modifiedAtMs}
                        <span class="hidden rounded bg-slate-900 px-1.5 py-0.5 text-[11px] text-slate-500 sm:inline">
                          {formatDateShort(item.modifiedAtMs, lang)}
                        </span>
                      {/if}
                    </div>
                    <p class="truncate text-xs text-slate-500">{item.path}</p>
                  </div>
                  <div class="flex shrink-0 items-center gap-2">
                    <span class="text-sm font-bold text-amber-300">{formatBytes(item.sizeBytes, lang)}</span>
                    <button
                      type="button"
                      title={t.revealBtn}
                      onclick={(e) => revealInFolder(item.path, e)}
                      class="cursor-pointer rounded-lg border border-slate-800 bg-slate-900 p-1.5 text-slate-400 hover:border-sky-500/40 hover:text-sky-300"
                    >
                      <FolderOpen class="h-3.5 w-3.5" />
                    </button>
                    <button
                      type="button"
                      title={t.cleanBtn}
                      onclick={() => trashLeftover(item.path)}
                      class="cursor-pointer rounded-lg border border-rose-500/30 bg-rose-500/10 p-1.5 text-rose-300 hover:bg-rose-500/20"
                    >
                      <Trash2 class="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {/if}

      {#if installedApps}
        {#if installedApps.length === 0}
          <div class="rounded-2xl border border-dashed border-slate-800 p-8 text-center text-sm text-slate-400">
            {t.appsEmpty}
          </div>
        {:else}
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div class="relative flex-1 min-w-[220px]">
              <Search class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-500" />
              <input
                type="text"
                bind:value={appsSearch}
                placeholder={t.appsSearchPlaceholder}
                class="w-full rounded-xl border border-slate-800 bg-slate-900/80 py-2 pl-9 pr-3 text-sm text-white placeholder-slate-500 focus:border-sky-500 focus:outline-none"
              />
            </div>
            <span class="text-xs font-medium text-slate-400">{t.appsCount(filteredApps.length)}</span>
          </div>

          <section class="divide-y divide-slate-800/70 rounded-2xl border border-slate-800 bg-slate-900/70">
            {#each filteredApps as app (app.id)}
              <div class="flex flex-col justify-between gap-3 p-4 sm:flex-row sm:items-center">
                <div class="min-w-0 space-y-0.5">
                  <p class="truncate text-sm font-semibold text-white">{app.name}</p>
                  <p class="truncate text-xs text-slate-400">
                    {app.publisher || "—"}{app.version ? ` • v${app.version}` : ""}{app.installDate ? ` • ${app.installDate}` : ""}
                  </p>
                </div>
                <div class="flex shrink-0 items-center gap-3">
                  {#if app.estimatedBytes > 0}
                    <span class="text-sm font-bold text-sky-300">{formatBytes(app.estimatedBytes, lang)}</span>
                  {/if}
                  <button
                    type="button"
                    onclick={() => launchUninstaller(app)}
                    class="cursor-pointer rounded-xl border border-rose-500/35 bg-rose-500/15 px-3 py-1.5 text-xs font-semibold text-rose-200 hover:bg-rose-500/25"
                  >
                    {t.appsUninstallBtn}
                  </button>
                </div>
              </div>
            {/each}
          </section>
        {/if}
      {/if}

    <!-- TAB 5: PC PASSPORT -->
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
          class="inline-flex cursor-pointer items-center gap-2 self-start rounded-xl bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
        >
          <RefreshCw class="h-3.5 w-3.5 {isLoadingPassport ? 'animate-spin' : ''}" />
          <span>{t.passportRefresh}</span>
        </button>
      </section>

      {#if passport}
        <div class="grid gap-4 sm:grid-cols-2">
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportOsLabel}</p>
            <p class="text-base font-bold text-white">{passport.osName} {passport.osVersion}</p>
            <p class="text-xs text-slate-500">{passport.hostName} • Kernel {passport.kernelVersion}</p>
          </div>
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportUptimeLabel}</p>
            <p class="text-base font-bold text-white">{formatUptime(passport.uptimeSeconds, lang)}</p>
          </div>
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportCpuLabel}</p>
            <p class="text-sm font-bold text-white">{passport.cpuBrand}</p>
            <p class="text-xs text-sky-300">{t.passportCoresLabel(passport.physicalCores, passport.logicalCores)}</p>
          </div>
          <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-1">
            <p class="text-xs text-slate-400">{t.passportRamLabel}</p>
            <p class="text-base font-bold text-white">{formatBytes(passport.totalMemoryBytes, lang)}</p>
            <p class="text-xs text-slate-400">{formatBytes(passport.usedMemoryBytes, lang)} in use</p>
          </div>
        </div>

        <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
            <HardDrive class="h-4 w-4 text-sky-400" />
            <span>{t.passportDisksTitle}</span>
          </h3>
          <div class="space-y-3">
            {#each passport.disks as disk}
              {@const usedPct = disk.totalBytes > 0 ? Math.round(((disk.totalBytes - disk.availableBytes) / disk.totalBytes) * 100) : 0}
              <div class="rounded-xl border border-slate-800/80 bg-slate-950/50 p-3.5">
                <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
                  <span class="font-semibold text-white">
                    {disk.mountPoint} {disk.name ? `(${disk.name})` : ""} • {disk.kind} ({disk.fileSystem})
                  </span>
                  <span class="text-xs text-slate-300">
                    {t.passportFreeOf(formatBytes(disk.availableBytes, lang), formatBytes(disk.totalBytes, lang))}
                  </span>
                </div>
                <div class="mt-2 h-2 w-full overflow-hidden rounded-full bg-slate-800">
                  <div class="h-full rounded-full {usedPct > 90 ? 'bg-rose-500' : 'bg-sky-500'}" style="width: {usedPct}%"></div>
                </div>
              </div>
            {/each}
          </div>
        </section>

        {#if passport.physicalDisks.length > 0}
          <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 class="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <ShieldCheck class="h-4 w-4 text-emerald-400" />
              <span>{t.passportHealthTitle}</span>
            </h3>
            <div class="space-y-2">
              {#each passport.physicalDisks as pd}
                {@const isHealthy = pd.healthStatus.toLowerCase() === "healthy"}
                <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800/80 bg-slate-950/50 px-4 py-2.5 text-sm">
                  <span class="font-medium text-white">{pd.name} <span class="text-xs text-slate-400">({pd.mediaType})</span></span>
                  <span class="rounded-full px-2.5 py-0.5 text-xs font-semibold {isHealthy ? 'bg-emerald-500/15 text-emerald-300' : 'bg-amber-500/15 text-amber-300'}">
                    {pd.healthStatus}
                  </span>
                </div>
              {/each}
            </div>
          </section>
        {/if}

        <section class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h3 class="mb-2 flex items-center gap-2 text-sm font-semibold text-white">
            <BatteryCharging class="h-4 w-4 text-emerald-400" />
            <span>{t.passportBatteryTitle}</span>
          </h3>
          {#if passport.battery}
            <div class="space-y-1">
              <p class="text-sm text-slate-200">
                {passport.battery.chargePercent !== null && passport.battery.chargePercent !== undefined
                  ? `${passport.battery.chargePercent}% — `
                  : ""}{passport.battery.status}
              </p>
              {#if passport.battery.healthPercent !== null && passport.battery.healthPercent !== undefined}
                <p class="text-xs font-medium text-emerald-300">
                  {t.passportBatteryHealth(
                    passport.battery.healthPercent,
                    passport.battery.wearPercent ?? (100 - passport.battery.healthPercent)
                  )}
                </p>
              {/if}
            </div>
          {:else}
            <p class="text-xs text-slate-400">{t.passportNoBattery}</p>
          {/if}
        </section>

        <!-- Expandable Detailed Hardware Specs -->
        <section class="rounded-2xl border border-slate-800 bg-slate-900/70">
          <div class="flex flex-wrap items-center justify-between gap-3 p-5">
            <button
              type="button"
              onclick={toggleDetailedPassport}
              class="inline-flex cursor-pointer items-center gap-2 text-sm font-bold text-white transition hover:text-sky-300"
            >
              {#if showDetailedPassport}
                <ChevronDown class="h-4 w-4 text-sky-400" />
                <span>{t.passportDetailsHide}</span>
              {:else}
                <ChevronRight class="h-4 w-4 text-sky-400" />
                <span>{t.passportDetailsShow}</span>
              {/if}
            </button>

            {#if showDetailedPassport && detailedPassport}
              <div class="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onclick={() => downloadPassport("txt")}
                  class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-700"
                >
                  <Download class="h-3.5 w-3.5 text-emerald-400" />
                  <span>{t.passportExportTxt}</span>
                </button>
                <button
                  type="button"
                  onclick={() => downloadPassport("json")}
                  class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-700"
                >
                  <Download class="h-3.5 w-3.5 text-sky-400" />
                  <span>{t.passportExportJson}</span>
                </button>
                <button
                  type="button"
                  onclick={copyFullPassport}
                  class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-700"
                >
                  {#if specsCopied}
                    <Check class="h-3.5 w-3.5 text-emerald-400" />
                    <span>{t.copiedReport}</span>
                  {:else}
                    <Copy class="h-3.5 w-3.5 text-sky-400" />
                    <span>{t.passportCopySpecs}</span>
                  {/if}
                </button>
              </div>
            {/if}
          </div>

          {#if showDetailedPassport}
            <div class="space-y-4 border-t border-slate-800/80 p-5">
              {#if isLoadingDetails}
                <div class="flex items-center gap-2 text-xs text-slate-400">
                  <RefreshCw class="h-4 w-4 animate-spin text-sky-400" />
                  <span>{t.passportDetailsLoading}</span>
                </div>
              {:else if detailedPassport}
                <!-- GPUs -->
                <div class="space-y-2">
                  <h4 class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                    <Monitor class="h-4 w-4" />
                    <span>{t.passportGpuTitle}</span>
                  </h4>
                  {#if detailedPassport.gpus.length === 0}
                    <p class="text-xs text-slate-500">{t.passportEmptyDetail}</p>
                  {:else}
                    <div class="grid gap-2.5 sm:grid-cols-2">
                      {#each detailedPassport.gpus as gpu}
                        <div class="rounded-xl border border-slate-800 bg-slate-950/60 p-3.5 text-xs space-y-1">
                          <p class="text-sm font-semibold text-white">{gpu.name}</p>
                          {#if gpu.vramBytes}
                            <p class="text-slate-300"><span class="text-slate-500">{t.passportVramLabel}:</span> {formatBytes(gpu.vramBytes, lang)}</p>
                          {/if}
                          {#if gpu.driverVersion}
                            <p class="text-slate-300"><span class="text-slate-500">{t.passportDriverLabel}:</span> {gpu.driverVersion}</p>
                          {/if}
                          {#if gpu.resolution}
                            <p class="text-slate-300">
                              <span class="text-slate-500">{t.passportResolutionLabel}:</span>
                              {gpu.resolution}{gpu.refreshRate ? ` @ ${gpu.refreshRate} Hz` : ""}
                            </p>
                          {/if}
                        </div>
                      {/each}
                    </div>
                  {/if}
                </div>

                <!-- RAM Modules -->
                <div class="space-y-2">
                  <h4 class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                    <Cpu class="h-4 w-4" />
                    <span>{t.passportRamModulesTitle}</span>
                  </h4>
                  {#if detailedPassport.ramModules.length === 0}
                    <p class="text-xs text-slate-500">{t.passportEmptyDetail}</p>
                  {:else}
                    <div class="grid gap-2.5 sm:grid-cols-2">
                      {#each detailedPassport.ramModules as mod}
                        <div class="rounded-xl border border-slate-800 bg-slate-950/60 p-3.5 text-xs space-y-1">
                          <div class="flex items-center justify-between gap-2">
                            <span class="font-semibold text-white">{mod.slot || "RAM"} • {formatBytes(mod.capacityBytes, lang)}</span>
                            <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[11px] font-medium text-sky-300">
                              {mod.memoryType}{mod.speedMhz ? ` ${mod.speedMhz} MHz` : ""}
                            </span>
                          </div>
                          {#if mod.manufacturer || mod.partNumber}
                            <p class="font-mono text-[11px] text-slate-400">{mod.manufacturer} {mod.partNumber}</p>
                          {/if}
                        </div>
                      {/each}
                    </div>
                  {/if}
                </div>

                <!-- Motherboard & BIOS + CPU Details -->
                <div class="grid gap-3 lg:grid-cols-2">
                  <div class="rounded-xl border border-slate-800 bg-slate-950/60 p-4 text-xs space-y-1.5">
                    <h4 class="mb-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                      {t.passportMotherboardTitle}
                    </h4>
                    {#if detailedPassport.motherboard.systemModel}
                      <p class="text-slate-300"><span class="text-slate-500">{t.passportModelLabel}:</span> {detailedPassport.motherboard.systemModel}</p>
                    {/if}
                    {#if detailedPassport.motherboard.manufacturer || detailedPassport.motherboard.product}
                      <p class="text-white font-medium">{detailedPassport.motherboard.manufacturer} {detailedPassport.motherboard.product}</p>
                    {/if}
                    {#if detailedPassport.motherboard.biosVersion}
                      <p class="text-slate-300">
                        <span class="text-slate-500">{t.passportBiosLabel}:</span>
                        {detailedPassport.motherboard.biosVersion}{detailedPassport.motherboard.biosDate ? ` (${detailedPassport.motherboard.biosDate})` : ""}
                      </p>
                    {/if}
                    <p class="text-slate-300"><span class="text-slate-500">{t.passportArchLabel}:</span> {detailedPassport.motherboard.architecture}</p>
                  </div>

                  <div class="rounded-xl border border-slate-800 bg-slate-950/60 p-4 text-xs space-y-1.5">
                    <h4 class="mb-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                      {t.passportCpuDetailTitle}
                    </h4>
                    <p class="font-medium text-white">{detailedPassport.cpu.name}</p>
                    {#if detailedPassport.cpu.socket}
                      <p class="text-slate-300"><span class="text-slate-500">{t.passportSocketLabel}:</span> {detailedPassport.cpu.socket}</p>
                    {/if}
                    {#if detailedPassport.cpu.maxClockMhz}
                      <p class="text-slate-300"><span class="text-slate-500">{t.passportMaxClockLabel}:</span> {detailedPassport.cpu.maxClockMhz} MHz</p>
                    {/if}
                    {#if detailedPassport.cpu.l2CacheKb || detailedPassport.cpu.l3CacheKb}
                      <p class="text-slate-300">
                        <span class="text-slate-500">{t.passportCacheLabel}:</span>
                        {#if detailedPassport.cpu.l2CacheKb}L2 {(detailedPassport.cpu.l2CacheKb / 1024).toFixed(1)} MB {/if}
                        {#if detailedPassport.cpu.l3CacheKb}L3 {(detailedPassport.cpu.l3CacheKb / 1024).toFixed(1)} MB{/if}
                      </p>
                    {/if}
                    <p class="text-slate-300">{t.passportCoresLabel(detailedPassport.cpu.physicalCores, detailedPassport.cpu.logicalCores)}</p>
                  </div>
                </div>

                <!-- Network Adapters -->
                {#if detailedPassport.networkAdapters.length > 0}
                  <div class="space-y-2">
                    <h4 class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                      <Network class="h-4 w-4" />
                      <span>{t.passportNetworkAdaptersTitle}</span>
                    </h4>
                    <div class="space-y-2">
                      {#each detailedPassport.networkAdapters as net}
                        <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2.5 text-xs">
                          <div>
                            <p class="font-medium text-white">{net.name}</p>
                            {#if net.macAddress}
                              <p class="font-mono text-[11px] text-slate-500">MAC: {net.macAddress}</p>
                            {/if}
                          </div>
                          <div class="font-mono text-[11px] text-emerald-300">
                            {net.ips.join(", ")}
                          </div>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}

                <!-- Audio Devices -->
                {#if detailedPassport.audioDevices.length > 0}
                  <div class="space-y-2">
                    <h4 class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-sky-300">
                      <Volume2 class="h-4 w-4" />
                      <span>{t.passportAudioTitle}</span>
                    </h4>
                    <div class="grid gap-2 sm:grid-cols-2">
                      {#each detailedPassport.audioDevices as aud}
                        <div class="rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2.5 text-xs">
                          <p class="font-medium text-white">{aud.name}</p>
                          {#if aud.manufacturer}
                            <p class="text-[11px] text-slate-500">{aud.manufacturer}</p>
                          {/if}
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}
              {/if}
            </div>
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
      <div class="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <div class="flex items-start justify-between gap-4">
          <div class="flex items-center gap-3.5">
            <img src="/logo.jpg" alt="AirPC" class="h-12 w-12 rounded-xl border border-slate-700 object-cover" />
            <div>
              <h2 id="about-title" class="text-lg font-bold text-white">{t.aboutTitle}</h2>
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

        <p class="mt-4 text-sm leading-relaxed text-slate-300">{t.aboutBody}</p>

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

        <!-- Update Check inside About -->
        <div class="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/50 px-3.5 py-2.5 text-xs">
          {#if updateInfo?.hasUpdate}
            <a href={updateInfo.url} target="_blank" rel="noreferrer" class="font-semibold text-amber-300 hover:underline">
              {t.updateAvailable(updateInfo.latestVersion)}
            </a>
          {:else if updateCheckedOnce}
            <span class="text-emerald-300">{t.upToDate}</span>
          {:else}
            <span class="text-slate-400">GitHub Releases</span>
          {/if}
          <button
            type="button"
            onclick={() => checkForUpdates(false)}
            disabled={isCheckingUpdates}
            class="cursor-pointer rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-700 disabled:opacity-50"
          >
            {isCheckingUpdates ? t.checkingUpdates : t.checkUpdatesBtn}
          </button>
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
            class="cursor-pointer rounded-xl bg-slate-800 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-700"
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
      <div class="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400">
            <Trash2 class="h-5 w-5" />
          </div>
          <div>
            <h2 id="confirm-title" class="text-base font-bold text-white">{t.confirmTitle}</h2>
            <p class="mt-1 text-sm font-medium text-sky-300">
              {t.confirmSubtitle(selectedPaths.length, formatBytes(selectedBytes, lang))}
            </p>
          </div>
        </div>

        <div class="mt-4 space-y-1.5 rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-xs">
          {#each selectedCategorySummary as row}
            <div class="flex items-center justify-between text-slate-300">
              <span>{t.categories[row.id]?.title ?? row.id} ({row.count})</span>
              <span class="font-semibold text-white">{formatBytes(row.bytes, lang)}</span>
            </div>
          {/each}
        </div>

        <div class="mt-4 flex items-start gap-2 rounded-xl border border-emerald-500/25 bg-emerald-500/10 p-3 text-xs leading-relaxed text-emerald-200">
          <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
          <span>{t.confirmReassurance}</span>
        </div>

        <div class="mt-5 flex items-center justify-end gap-2.5">
          <button
            type="button"
            onclick={() => (showConfirmModal = false)}
            class="cursor-pointer rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-700"
          >
            {t.confirmCancel}
          </button>
          <button
            type="button"
            onclick={confirmAndClean}
            class="cursor-pointer rounded-xl bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-emerald-400"
          >
            {t.confirmProceed}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Exclusions Modal -->
  {#if showExclusionsModal}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
    >
      <div class="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <div class="flex items-center justify-between">
          <h2 class="text-base font-bold text-white">{t.exclusionsTitle(excludedPaths.length)}</h2>
          <button
            type="button"
            onclick={() => (showExclusionsModal = false)}
            class="cursor-pointer rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
            aria-label={t.closeBtn}
          >
            <X class="h-5 w-5" />
          </button>
        </div>
        {#if excludedPaths.length === 0}
          <p class="mt-4 text-sm text-slate-400">{t.exclusionsEmpty}</p>
        {:else}
          <div class="mt-4 max-h-64 space-y-2 overflow-y-auto">
            {#each excludedPaths as p (p)}
              <div class="flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3 py-2 text-xs">
                <span class="truncate font-mono text-slate-300">{p}</span>
                <button
                  type="button"
                  onclick={() => restoreExclusion(p)}
                  class="shrink-0 cursor-pointer rounded-lg border border-sky-500/30 bg-sky-500/10 px-2 py-1 text-[11px] font-medium text-sky-300 hover:bg-sky-500/20"
                >
                  {t.restoreExclusionBtn}
                </button>
              </div>
            {/each}
          </div>
        {/if}
        <div class="mt-5 flex items-center justify-between">
          {#if excludedPaths.length > 0}
            <button
              type="button"
              onclick={clearExclusions}
              class="cursor-pointer rounded-xl border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-xs font-semibold text-rose-200 hover:bg-rose-500/20"
            >
              {t.clearExclusionsBtn}
            </button>
          {:else}
            <span></span>
          {/if}
          <button
            type="button"
            onclick={() => (showExclusionsModal = false)}
            class="cursor-pointer rounded-xl bg-slate-800 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-700"
          >
            {t.closeBtn}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Kill App Confirmation Modal -->
  {#if killTarget}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
    >
      <div class="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <h2 class="text-base font-bold text-white">{t.killAppConfirmTitle(killTarget.name)}</h2>
        <p class="mt-2 text-sm text-slate-300">
          {t.killAppConfirmText(killTarget.name, killTarget.processCount)}
        </p>
        <div class="mt-5 flex items-center justify-end gap-2.5">
          <button
            type="button"
            onclick={() => (killTarget = null)}
            class="cursor-pointer rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-700"
          >
            {t.confirmCancel}
          </button>
          <button
            type="button"
            onclick={confirmKillApp}
            class="cursor-pointer rounded-xl bg-rose-500 px-4 py-2 text-xs font-semibold text-white hover:bg-rose-400"
          >
            {t.killAppProceed}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Empty OS Trash Confirmation Modal -->
  {#if showEmptyTrashModal}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
    >
      <div class="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <h2 class="text-base font-bold text-white">{t.emptyTrashConfirmTitle}</h2>
        <p class="mt-2 text-sm text-slate-300">{t.emptyTrashConfirmText}</p>
        <div class="mt-5 flex items-center justify-end gap-2.5">
          <button
            type="button"
            onclick={() => (showEmptyTrashModal = false)}
            class="cursor-pointer rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-700"
          >
            {t.confirmCancel}
          </button>
          <button
            type="button"
            onclick={confirmEmptyTrash}
            class="cursor-pointer rounded-xl bg-rose-500 px-4 py-2 text-xs font-semibold text-white hover:bg-rose-400"
          >
            {t.emptyTrashProceed}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
