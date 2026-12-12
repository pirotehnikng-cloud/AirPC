export type Lang = "ru" | "en";
export type ActiveTab =
  | "cleaner"
  | "analyzer"
  | "duplicates"
  | "activity"
  | "startup"
  | "passport";

export interface CleanableItem {
  id: string;
  name: string;
  path: string;
  sizeBytes: number;
  fileCount: number;
  isDir: boolean;
  modifiedAtMs?: number | null;
}

export interface CategoryScan {
  id: string;
  totalBytes: number;
  items: CleanableItem[];
  optional: boolean;
}

export interface ScanResult {
  categories: CategoryScan[];
  totalBytes: number;
  scanDurationMs: number;
}

export interface CleanResult {
  freedBytes: number;
  deletedCount: number;
  skippedPaths: string[];
  durationMs: number;
}

export interface TrashInfo {
  sizeBytes: number;
  itemCount: number;
  supported: boolean;
}

export interface AnalyzedEntry {
  name: string;
  path: string;
  sizeBytes: number;
  fileCount: number;
  isDir: boolean;
  modifiedAtMs?: number | null;
}

export interface DirectoryAnalysis {
  currentPath: string;
  parentPath?: string | null;
  totalBytes: number;
  entries: AnalyzedEntry[];
  durationMs: number;
}

export interface DuplicateFile {
  name: string;
  path: string;
  modifiedAtMs?: number | null;
}

export interface DuplicateGroup {
  hash: string;
  sizeBytes: number;
  wastedBytes: number;
  files: DuplicateFile[];
}

export interface DuplicateScanResult {
  scannedPath: string;
  totalWastedBytes: number;
  groupCount: number;
  groups: DuplicateGroup[];
  durationMs: number;
}

export interface QuickPath {
  label: string;
  path: string;
}

export interface AppUsage {
  name: string;
  rawName: string;
  processCount: number;
  memoryBytes: number;
  cpuPercent: number;
}

export interface NetworkSummary {
  name: string;
  rxBytesPerSec: number;
  txBytesPerSec: number;
  totalRxBytes: number;
  totalTxBytes: number;
}

export interface ActivitySnapshot {
  topMemory: AppUsage[];
  topCpu: AppUsage[];
  networks: NetworkSummary[];
  totalMemoryBytes: number;
  usedMemoryBytes: number;
  globalCpuPercent: number;
}

export interface StartupEntry {
  id: string;
  name: string;
  command: string;
  source: string;
  enabled: boolean;
}

export interface DiskInfo {
  name: string;
  mountPoint: string;
  fileSystem: string;
  kind: string;
  totalBytes: number;
  availableBytes: number;
  isRemovable: boolean;
}

export interface PhysicalDiskHealth {
  name: string;
  mediaType: string;
  healthStatus: string;
}

export interface BatteryInfo {
  chargePercent?: number | null;
  status: string;
  healthPercent?: number | null;
  wearPercent?: number | null;
}

export interface PcPassport {
  hostName: string;
  osName: string;
  osVersion: string;
  kernelVersion: string;
  uptimeSeconds: number;
  cpuBrand: string;
  physicalCores: number;
  logicalCores: number;
  totalMemoryBytes: number;
  usedMemoryBytes: number;
  disks: DiskInfo[];
  physicalDisks: PhysicalDiskHealth[];
  battery?: BatteryInfo | null;
}

export interface CleanHistoryEntry {
  timestampMs: number;
  freedBytes: number;
  deletedCount: number;
}

export interface CleanHistory {
  totalFreedBytes: number;
  totalCleanRuns: number;
  entries: CleanHistoryEntry[];
}

export interface UpdateInfo {
  latestVersion: string;
  url: string;
  hasUpdate: boolean;
}
