export type Lang = "ru" | "en";
export type ThemeMode = "dark" | "light";
export type ActiveTab =
  | "cleaner"
  | "analyzer"
  | "duplicates"
  | "activity"
  | "startup"
  | "apps"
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

export interface LargeFilesResult {
  scannedPath: string;
  minMb: number;
  totalBytes: number;
  files: AnalyzedEntry[];
  durationMs: number;
}

export interface InstalledApp {
  id: string;
  name: string;
  publisher: string;
  version: string;
  installDate: string;
  estimatedBytes: number;
  uninstallString: string;
}

export interface AppDataLeftover {
  name: string;
  path: string;
  location: string;
  sizeBytes: number;
  modifiedAtMs?: number | null;
}

export interface HealthVerdict {
  cleanableBytes: number;
  trashBytes: number;
  startupEnabledCount: number;
  memoryUsedPercent: number;
  cpuPercent: number;
  score: number;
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

export interface GpuInfo {
  name: string;
  vramBytes?: number | null;
  driverVersion: string;
  resolution: string;
  refreshRate?: number | null;
}

export interface RamModuleInfo {
  slot: string;
  manufacturer: string;
  partNumber: string;
  capacityBytes: number;
  speedMhz?: number | null;
  memoryType: string;
}

export interface MotherboardInfo {
  manufacturer: string;
  product: string;
  biosVersion: string;
  biosDate: string;
  systemModel: string;
  architecture: string;
}

export interface CpuDetailInfo {
  name: string;
  manufacturer: string;
  socket: string;
  maxClockMhz?: number | null;
  l2CacheKb?: number | null;
  l3CacheKb?: number | null;
  physicalCores: number;
  logicalCores: number;
}

export interface NetworkAdapterInfo {
  name: string;
  macAddress: string;
  ips: string[];
}

export interface AudioDeviceInfo {
  name: string;
  manufacturer: string;
}

export interface DetailedPassport {
  gpus: GpuInfo[];
  ramModules: RamModuleInfo[];
  motherboard: MotherboardInfo;
  cpu: CpuDetailInfo;
  networkAdapters: NetworkAdapterInfo[];
  audioDevices: AudioDeviceInfo[];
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
