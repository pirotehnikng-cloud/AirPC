import type { Lang } from "./types";

export function formatBytes(bytes: number, lang: Lang): string {
  if (bytes <= 0) {
    return lang === "ru" ? "0 Б" : "0 B";
  }
  const units =
    lang === "ru"
      ? ["Б", "КБ", "МБ", "ГБ", "ТБ"]
      : ["B", "KB", "MB", "GB", "TB"];
  const idx = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1
  );
  const value = bytes / Math.pow(1024, idx);
  return `${value >= 10 || idx === 0 ? value.toFixed(1) : value.toFixed(2)} ${units[idx]}`;
}

export function formatDuration(ms: number, lang: Lang): string {
  const sec = (ms / 1000).toFixed(1);
  return lang === "ru" ? `${sec} сек` : `${sec} s`;
}
