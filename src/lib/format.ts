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

export function formatDateShort(ms: number | null | undefined, lang: Lang): string {
  if (!ms) return "—";
  const locale = lang === "ru" ? "ru-RU" : "en-US";
  return new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(new Date(ms));
}

export function formatDateTime(ms: number | null | undefined, lang: Lang): string {
  if (!ms) return "—";
  const locale = lang === "ru" ? "ru-RU" : "en-US";
  return new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(ms));
}

export function formatRelativeAge(ms: number | null | undefined, lang: Lang): string {
  if (!ms) return "";
  const diffDays = Math.max(0, Math.floor((Date.now() - ms) / 86_400_000));
  if (diffDays === 0) return lang === "ru" ? "сегодня" : "today";
  if (diffDays === 1) return lang === "ru" ? "вчера" : "yesterday";
  if (diffDays < 30) {
    return lang === "ru" ? `${diffDays} дн. назад` : `${diffDays}d ago`;
  }
  const months = Math.floor(diffDays / 30);
  if (months < 12) {
    return lang === "ru" ? `${months} мес. назад` : `${months}mo ago`;
  }
  const years = Math.floor(months / 12);
  return lang === "ru" ? `${years} г. назад` : `${years}y ago`;
}

export function formatUptime(seconds: number, lang: Lang): string {
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const mins = Math.floor((seconds % 3600) / 60);
  if (lang === "ru") {
    return days > 0 ? `${days} д ${hours} ч ${mins} мин` : `${hours} ч ${mins} мин`;
  }
  return days > 0 ? `${days}d ${hours}h ${mins}m` : `${hours}h ${mins}m`;
}
