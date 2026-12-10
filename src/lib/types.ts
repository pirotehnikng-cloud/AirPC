export type Lang = "ru" | "en";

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
