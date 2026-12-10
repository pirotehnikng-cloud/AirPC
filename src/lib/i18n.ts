import type { Lang } from "./types";

interface CategoryCopy {
  title: string;
  description: string;
  safetyNote: string;
}

export interface Translations {
  tagline: string;
  safetyPill: string;
  scanBtn: string;
  scanningBtn: string;
  rescanBtn: string;
  cleanBtn: string;
  cleaningBtn: string;
  devToggleLabel: string;
  devToggleHint: string;
  foundTotalLabel: string;
  selectedToFreeLabel: string;
  scanTimeLabel: string;
  itemsFound: (count: number) => string;
  filesCount: (count: number) => string;
  emptyCategory: string;
  showDetails: string;
  hideDetails: string;
  selectAll: string;
  deselectAll: string;
  freedBannerTitle: (size: string, duration: string) => string;
  freedBannerSub: (deleted: number, skipped: number) => string;
  copyReport: string;
  copiedReport: string;
  reportTemplate: (size: string, duration: string) => string;
  welcomeTitle: string;
  welcomeText: string;
  demoBadge: string;
  errorTitle: string;
  categories: Record<string, CategoryCopy>;
}

export const translations: Record<Lang, Translations> = {
  ru: {
    tagline: "Рентген компа и безопасный очиститель кэша",
    safetyPill: "Удаление только в Корзину ОС — ничего не пропадает навсегда",
    scanBtn: "Просканировать ПК",
    scanningBtn: "Сканирую...",
    rescanBtn: "Обновить скан",
    cleanBtn: "В корзину",
    cleaningBtn: "Очищаю...",
    devToggleLabel: "Режим разработчика",
    devToggleHint: "Искать node_modules, target/ в Rust, кэш npm / pip / cargo",
    foundTotalLabel: "Найдено безопасного кэша",
    selectedToFreeLabel: "Выбрано к очистке",
    scanTimeLabel: "Время скана",
    itemsFound: (count) => `${count} поз.`,
    filesCount: (count) => `${count} файл(ов)`,
    emptyCategory: "Здесь всё чисто — лишнего кэша не найдено.",
    showDetails: "Показать файлы и папки",
    hideDetails: "Скрыть список",
    selectAll: "Выбрать все",
    deselectAll: "Снять все",
    freedBannerTitle: (size, duration) =>
      `Освобождено ${size} за ${duration}!`,
    freedBannerSub: (deleted, skipped) =>
      skipped > 0
        ? `Перемещено в Корзину: ${deleted}. Пропущено занятых системой объектов: ${skipped}.`
        : `Перемещено в Корзину: ${deleted}. Все данные можно при желании восстановить из Корзины.`,
    copyReport: "Скопировать отчёт",
    copiedReport: "Скопировано!",
    reportTemplate: (size, duration) =>
      `AirPC освободил ${size} за ${duration} без удаления важных файлов!`,
    welcomeTitle: "Где ваши гигабайты?",
    welcomeText:
      "Нажмите «Просканировать ПК», чтобы за пару секунд увидеть, сколько места занимают кэши мессенджеров, браузеров, старые установщики и временные файлы.",
    demoBadge: "Предпросмотр интерфейса (вне окна Tauri показаны демо-данные)",
    errorTitle: "Ошибка",
    categories: {
      messengers: {
        title: "Мессенджеры",
        description: "Кэш медиафайлов Telegram Desktop, Discord и WhatsApp.",
        safetyNote:
          "Медиа удалятся только с диска и при необходимости подгрузятся из облака. Чаты и вход не трогаем.",
      },
      browsers: {
        title: "Браузеры",
        description: "Временный кэш Chrome, Edge, Яндекс Браузера, Brave и Firefox.",
        safetyNote:
          "Пароли, закладки, история и открытые вкладки остаются нетронутыми.",
      },
      installers: {
        title: "Забытые установщики",
        description:
          "Установщики (.exe, .msi, .dmg, .iso) и архивы в «Загрузках» старше 30 дней.",
        safetyNote:
          "Раскройте список, чтобы снять галочку с нужных файлов перед отправкой в Корзину.",
      },
      system: {
        title: "Система и Temp",
        description: "Временные файлы приложений, кэш распаковки и системные логи.",
        safetyNote:
          "Файлы, занятые работающими программами, пропускаются автоматически.",
      },
      devtools: {
        title: "Для разработчиков",
        description:
          "Кэши npm, pip, Cargo, а также папки node_modules и target/ в проектах.",
        safetyNote:
          "Восстанавливаются командами npm install / cargo build. Проверьте список перед очисткой.",
      },
    },
  },
  en: {
    tagline: "Human-friendly PC X-ray & safe cache cleaner",
    safetyPill: "Moves files to OS Trash only — nothing is permanently wiped",
    scanBtn: "Scan PC",
    scanningBtn: "Scanning...",
    rescanBtn: "Rescan",
    cleanBtn: "Move to Trash",
    cleaningBtn: "Cleaning...",
    devToggleLabel: "Developer mode",
    devToggleHint: "Include node_modules, Rust target/, npm / pip / cargo caches",
    foundTotalLabel: "Safe cache found",
    selectedToFreeLabel: "Selected to free",
    scanTimeLabel: "Scan time",
    itemsFound: (count) => `${count} items`,
    filesCount: (count) => `${count} file(s)`,
    emptyCategory: "All clean here — no extra cache found.",
    showDetails: "Show folders & files",
    hideDetails: "Hide list",
    selectAll: "Select all",
    deselectAll: "Deselect all",
    freedBannerTitle: (size, duration) =>
      `Freed ${size} in ${duration}!`,
    freedBannerSub: (deleted, skipped) =>
      skipped > 0
        ? `Moved to Trash: ${deleted}. Skipped in-use items: ${skipped}.`
        : `Moved to Trash: ${deleted}. You can still restore anything from the OS Trash.`,
    copyReport: "Copy report",
    copiedReport: "Copied!",
    reportTemplate: (size, duration) =>
      `AirPC freed ${size} in ${duration} without touching important files!`,
    welcomeTitle: "Where did your gigabytes go?",
    welcomeText:
      "Click “Scan PC” to see in seconds how much space is used by messenger caches, browser caches, old installers, and temp files.",
    demoBadge: "UI preview mode (showing sample data outside Tauri window)",
    errorTitle: "Error",
    categories: {
      messengers: {
        title: "Messengers",
        description: "Media caches from Telegram Desktop, Discord, and WhatsApp.",
        safetyNote:
          "Media is removed from disk only and can re-download from the cloud. Chats and logins stay intact.",
      },
      browsers: {
        title: "Browsers",
        description: "Temporary web cache from Chrome, Edge, Yandex, Brave, and Firefox.",
        safetyNote:
          "Passwords, bookmarks, history, and open tabs are never touched.",
      },
      installers: {
        title: "Forgotten Installers",
        description:
          "Installers (.exe, .msi, .dmg, .iso) and archives in Downloads older than 30 days.",
        safetyNote:
          "Expand the list to uncheck anything you still want to keep before moving to Trash.",
      },
      system: {
        title: "System & Temp",
        description: "Temporary app files, installer leftovers, and system logs.",
        safetyNote:
          "Files currently locked by running apps are skipped automatically.",
      },
      devtools: {
        title: "Developer Caches",
        description:
          "npm, pip, Cargo caches, plus node_modules and Rust target/ folders.",
        safetyNote:
          "Can be rebuilt anytime via npm install / cargo build. Review the list before cleaning.",
      },
    },
  },
};

export function detectInitialLang(): Lang {
  if (typeof navigator !== "undefined") {
    const lang = navigator.language.toLowerCase();
    if (lang.startsWith("ru") || lang.startsWith("uk") || lang.startsWith("be")) {
      return "ru";
    }
  }
  return "en";
}
