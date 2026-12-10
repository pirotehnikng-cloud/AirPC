import type { Lang } from "./types";

interface CategoryCopy {
  title: string;
  description: string;
  safetyNote: string;
  tooltipDetail: string;
}

export interface Translations {
  tagline: string;
  safetyPill: string;
  safetyTooltip: string;
  aboutBtn: string;
  aboutTitle: string;
  aboutSubtitle: string;
  aboutBody: string;
  aboutGuaranteesTitle: string;
  aboutGuarantees: string[];
  aboutStackLabel: string;
  aboutLicenseLabel: string;
  aboutGithubLabel: string;
  closeBtn: string;
  scanBtn: string;
  scanningBtn: string;
  rescanBtn: string;
  cleanBtn: string;
  cleaningBtn: string;
  devToggleLabel: string;
  devToggleHint: string;
  devTooltip: string;
  foundTotalLabel: string;
  selectedToFreeLabel: string;
  scanTimeLabel: string;
  itemsFound: (count: number) => string;
  filesCount: (count: number) => string;
  modifiedLabel: string;
  typeLabel: string;
  typeFile: string;
  typeFolder: string;
  itemTrashHint: string;
  emptyCategory: string;
  showDetails: string;
  hideDetails: string;
  freedBannerTitle: (size: string, duration: string) => string;
  freedBannerSub: (deleted: number, skipped: number) => string;
  copyReport: string;
  copiedReport: string;
  reportTemplate: (size: string, duration: string) => string;
  welcomeTitle: string;
  welcomeText: string;
  demoBadge: string;
  errorTitle: string;
  confirmTitle: string;
  confirmSubtitle: (count: number, size: string) => string;
  confirmReassurance: string;
  confirmCancel: string;
  confirmProceed: string;
  tabs: {
    cleaner: string;
    activity: string;
    startup: string;
    passport: string;
  };
  activityTitle: string;
  activitySubtitle: string;
  activityRefresh: string;
  activityRamLabel: string;
  activityCpuLabel: string;
  activityTopRam: string;
  activityTopCpu: string;
  activityNetworkTitle: string;
  activityProcesses: (count: number) => string;
  activityNoNetwork: string;
  startupTitle: string;
  startupSubtitle: string;
  startupSafetyNote: string;
  startupRefresh: string;
  startupEnabled: string;
  startupDisabled: string;
  startupEnableBtn: string;
  startupDisableBtn: string;
  startupEmpty: string;
  passportTitle: string;
  passportSubtitle: string;
  passportRefresh: string;
  passportOsLabel: string;
  passportUptimeLabel: string;
  passportCpuLabel: string;
  passportCoresLabel: (phys: number, log: number) => string;
  passportRamLabel: string;
  passportDisksTitle: string;
  passportFreeOf: (free: string, total: string) => string;
  passportBatteryTitle: string;
  passportNoBattery: string;
  categories: Record<string, CategoryCopy>;
}

export const translations: Record<Lang, Translations> = {
  ru: {
    tagline: "Рентген компа и безопасный очиститель кэша",
    safetyPill: "Удаление только в Корзину ОС",
    safetyTooltip:
      "AirPC никогда не стирает файлы мимо Корзины. Если что-то понадобится вернуть — откройте обычную Корзину и нажмите «Восстановить».",
    aboutBtn: "О программе",
    aboutTitle: "О программе AirPC",
    aboutSubtitle: "Версия 0.3.0 • Open-Source (MIT)",
    aboutBody:
      "AirPC — лёгкая утилита без рекламы и подписок, которая переводит состояние диска на понятный человеку язык и помогает освободить десятки гигабайт без риска сломать систему.",
    aboutGuaranteesTitle: "Почему это безопасно:",
    aboutGuarantees: [
      "Все выбранные файлы и папки отправляются в системную Корзину ОС, а не удаляются навсегда.",
      "Пароли, закладки, история браузеров, чаты и сессии мессенджеров никогда не затрагиваются.",
      "Перед очисткой можно раскрыть любую категорию, посмотреть дату файла и снять лишние галочки.",
    ],
    aboutStackLabel: "Стек: Rust + Tauri v2 + Svelte 5",
    aboutLicenseLabel: "Лицензия: MIT",
    aboutGithubLabel: "Страница проекта на GitHub",
    closeBtn: "Закрыть",
    scanBtn: "Просканировать ПК",
    scanningBtn: "Сканирую...",
    rescanBtn: "Обновить скан",
    cleanBtn: "В корзину",
    cleaningBtn: "Очищаю...",
    devToggleLabel: "Режим разработчика",
    devToggleHint: "Искать node_modules, target/ в Rust, кэш npm / pip / cargo",
    devTooltip:
      "Полезно для программистов: находит тяжёлые папки зависимостей и сборки в проектах. Сами исходники кода не трогаются, а зависимости легко восстанавливаются через npm install или cargo build.",
    foundTotalLabel: "Найдено безопасного кэша",
    selectedToFreeLabel: "Выбрано к очистке",
    scanTimeLabel: "Время скана",
    itemsFound: (count) => `${count} поз.`,
    filesCount: (count) => `${count} файл(ов)`,
    modifiedLabel: "Изменён",
    typeLabel: "Тип",
    typeFile: "Файл",
    typeFolder: "Папка",
    itemTrashHint: "Безопасно: переместится в Корзину ОС, при желании можно восстановить.",
    emptyCategory: "Здесь всё чисто — лишнего кэша не найдено.",
    showDetails: "Показать файлы и папки",
    hideDetails: "Скрыть список",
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
    confirmTitle: "Переместить выбранное в Корзину?",
    confirmSubtitle: (count, size) =>
      `Выбрано объектов: ${count} на сумму ${size}.`,
    confirmReassurance:
      "Не переживайте: файлы НЕ удаляются навсегда. Они попадут в обычную Корзину Windows/macOS, откуда их можно вернуть в любой момент.",
    confirmCancel: "Отмена",
    confirmProceed: "Да, переместить в Корзину",
    tabs: {
      cleaner: "Очиститель",
      activity: "Кто тормозит?",
      startup: "Автозагрузка",
      passport: "Паспорт ПК",
    },
    activityTitle: "Кто сейчас тормозит и жрёт сеть?",
    activitySubtitle:
      "Топ-5 программ по памяти и процессору, сгруппированных на понятном языке (без сотен дублей svchost).",
    activityRefresh: "Замерить заново",
    activityRamLabel: "Занято оперативной памяти",
    activityCpuLabel: "Общая нагрузка CPU",
    activityTopRam: "Топ-5 по памяти (RAM)",
    activityTopCpu: "Топ-5 по нагрузке (CPU)",
    activityNetworkTitle: "Сетевая активность (интерфейсы)",
    activityProcesses: (count) => `${count} проц.`,
    activityNoNetwork: "Активного трафика не зафиксировано.",
    startupTitle: "Ревизор автозагрузки",
    startupSubtitle:
      "Пользовательские программы, которые запускаются вместе с компьютером.",
    startupSafetyNote:
      "Отключение полностью обратимо в один клик — критичные системные службы сюда не попадают.",
    startupRefresh: "Обновить список",
    startupEnabled: "Включено",
    startupDisabled: "Отключено",
    startupEnableBtn: "Включить",
    startupDisableBtn: "Отключить",
    startupEmpty: "Пользовательских программ в автозагрузке не найдено.",
    passportTitle: "Паспорт ПК",
    passportSubtitle: "Вся ключевая информация о железе, дисках и системе на одном экране.",
    passportRefresh: "Обновить",
    passportOsLabel: "Система",
    passportUptimeLabel: "Время работы без перезагрузки",
    passportCpuLabel: "Процессор",
    passportCoresLabel: (phys, log) => `${phys} физ. / ${log} лог. ядер`,
    passportRamLabel: "Оперативная память",
    passportDisksTitle: "Диски и разделы",
    passportFreeOf: (free, total) => `Свободно ${free} из ${total}`,
    passportBatteryTitle: "Батарея",
    passportNoBattery: "Батарея не обнаружена (настольный ПК или нет данных).",
    categories: {
      messengers: {
        title: "Мессенджеры",
        description: "Кэш медиафайлов Telegram Desktop, Discord и WhatsApp.",
        safetyNote:
          "Медиа удалятся только с диска и при необходимости подгрузятся из облака. Чаты и вход не трогаем.",
        tooltipDetail:
          "Фото, видео и голосовые из чатов остаются в облаке мессенджера. При открытии старого чата они просто загрузятся заново.",
      },
      browsers: {
        title: "Браузеры",
        description: "Временный кэш Chrome, Edge, Яндекс Браузера, Brave и Firefox.",
        safetyNote:
          "Пароли, закладки, история и открытые вкладки остаются нетронутыми.",
        tooltipDetail:
          "Удаляются только временные картинки и скрипты сайтов. Вход в аккаунты, пароли, закладки и история не сбрасываются.",
      },
      installers: {
        title: "Забытые установщики",
        description:
          "Установщики (.exe, .msi, .dmg, .iso) и архивы в «Загрузках» старше 30 дней.",
        safetyNote:
          "Раскройте список, чтобы посмотреть дату каждого файла и снять галочку с нужных.",
        tooltipDetail:
          "Показаны только файлы, которые лежат в папке «Загрузки» дольше 30 дней. Если программа уже установлена — установщик больше не нужен.",
      },
      system: {
        title: "Система и Temp",
        description: "Временные файлы приложений, кэш распаковки и системные логи.",
        safetyNote:
          "Файлы, занятые работающими программами, пропускаются автоматически.",
        tooltipDetail:
          "Временные папки программ после обновлений и установок. Если файл сейчас используется системой, AirPC аккуратно пропустит его без ошибок.",
      },
      devtools: {
        title: "Для разработчиков",
        description:
          "Кэши npm, pip, Cargo, а также папки node_modules и target/ в проектах.",
        safetyNote:
          "Восстанавливаются командами npm install / cargo build. Проверьте список перед очисткой.",
        tooltipDetail:
          "Артефакты сборки и кэши пакетов. Удаление безопасно для исходного кода, но для старых проектов потребует повторной установки зависимостей при следующем запуске.",
      },
    },
  },
  en: {
    tagline: "Human-friendly PC X-ray & safe cache cleaner",
    safetyPill: "Moves to OS Trash only",
    safetyTooltip:
      "AirPC never wipes files permanently. If you ever need something back, just open your OS Recycle Bin / Trash and restore it.",
    aboutBtn: "About",
    aboutTitle: "About AirPC",
    aboutSubtitle: "Version 0.3.0 • Open-Source (MIT)",
    aboutBody:
      "AirPC is a lightweight, ad-free utility that translates disk usage into plain language so you can free tens of gigabytes in seconds without risking important files.",
    aboutGuaranteesTitle: "Why it's safe:",
    aboutGuarantees: [
      "All selected files and folders go to your OS Recycle Bin / Trash — never permanently deleted.",
      "Browser passwords, bookmarks, history, open tabs, and messenger logins/chats are never touched.",
      "Expand any category to check file modification dates and uncheck anything you want to keep.",
    ],
    aboutStackLabel: "Stack: Rust + Tauri v2 + Svelte 5",
    aboutLicenseLabel: "License: MIT",
    aboutGithubLabel: "GitHub Repository",
    closeBtn: "Close",
    scanBtn: "Scan PC",
    scanningBtn: "Scanning...",
    rescanBtn: "Rescan",
    cleanBtn: "Move to Trash",
    cleaningBtn: "Cleaning...",
    devToggleLabel: "Developer mode",
    devToggleHint: "Include node_modules, Rust target/, npm / pip / cargo caches",
    devTooltip:
      "Great for developers: finds heavy build and dependency folders in your projects. Source code is untouched, and dependencies can be rebuilt anytime.",
    foundTotalLabel: "Safe cache found",
    selectedToFreeLabel: "Selected to free",
    scanTimeLabel: "Scan time",
    itemsFound: (count) => `${count} items`,
    filesCount: (count) => `${count} file(s)`,
    modifiedLabel: "Modified",
    typeLabel: "Type",
    typeFile: "File",
    typeFolder: "Folder",
    itemTrashHint: "Safe: moves to OS Trash and can be restored anytime.",
    emptyCategory: "All clean here — no extra cache found.",
    showDetails: "Show folders & files",
    hideDetails: "Hide list",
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
    confirmTitle: "Move selected items to Trash?",
    confirmSubtitle: (count, size) =>
      `${count} item(s) selected, totaling ${size}.`,
    confirmReassurance:
      "Don't worry: files are NOT permanently deleted. They will be moved to your OS Recycle Bin / Trash where you can restore them anytime.",
    confirmCancel: "Cancel",
    confirmProceed: "Yes, move to Trash",
    tabs: {
      cleaner: "Cleaner",
      activity: "What's Slow?",
      startup: "Startup",
      passport: "PC Passport",
    },
    activityTitle: "Who is slowing down PC & network?",
    activitySubtitle:
      "Top 5 apps by RAM & CPU, grouped in plain language without hundreds of duplicate system processes.",
    activityRefresh: "Measure again",
    activityRamLabel: "RAM in use",
    activityCpuLabel: "Total CPU load",
    activityTopRam: "Top 5 by Memory (RAM)",
    activityTopCpu: "Top 5 by CPU",
    activityNetworkTitle: "Network Activity (Interfaces)",
    activityProcesses: (count) => `${count} proc.`,
    activityNoNetwork: "No active network traffic detected.",
    startupTitle: "Startup Auditor",
    startupSubtitle: "User programs that launch automatically when you log in.",
    startupSafetyNote:
      "Disabling is 100% reversible in one click — critical OS services are never touched.",
    startupRefresh: "Refresh list",
    startupEnabled: "Enabled",
    startupDisabled: "Paused",
    startupEnableBtn: "Enable",
    startupDisableBtn: "Disable",
    startupEmpty: "No user startup entries found.",
    passportTitle: "PC Passport",
    passportSubtitle: "Hardware, drives, and OS summary on a single screen.",
    passportRefresh: "Refresh",
    passportOsLabel: "Operating System",
    passportUptimeLabel: "Uptime",
    passportCpuLabel: "Processor",
    passportCoresLabel: (phys, log) => `${phys} physical / ${log} logical cores`,
    passportRamLabel: "Memory (RAM)",
    passportDisksTitle: "Drives & Storage",
    passportFreeOf: (free, total) => `${free} free of ${total}`,
    passportBatteryTitle: "Battery",
    passportNoBattery: "No battery detected (desktop PC or unavailable).",
    categories: {
      messengers: {
        title: "Messengers",
        description: "Media caches from Telegram Desktop, Discord, and WhatsApp.",
        safetyNote:
          "Media is removed from disk only and can re-download from the cloud. Chats and logins stay intact.",
        tooltipDetail:
          "Photos, videos, and voice messages remain safely in the cloud and will re-download automatically if you scroll back to them.",
      },
      browsers: {
        title: "Browsers",
        description: "Temporary web cache from Chrome, Edge, Yandex, Brave, and Firefox.",
        safetyNote:
          "Passwords, bookmarks, history, and open tabs are never touched.",
        tooltipDetail:
          "Only cached images and scripts are cleared. Saved passwords, logins, bookmarks, and browsing history stay intact.",
      },
      installers: {
        title: "Forgotten Installers",
        description:
          "Installers (.exe, .msi, .dmg, .iso) and archives in Downloads older than 30 days.",
        safetyNote:
          "Expand the list to check file dates and uncheck anything you still want to keep.",
        tooltipDetail:
          "Only shows files in Downloads that haven't been modified in over 30 days. Once an app is installed, its setup file is usually no longer needed.",
      },
      system: {
        title: "System & Temp",
        description: "Temporary app files, installer leftovers, and system logs.",
        safetyNote:
          "Files currently locked by running apps are skipped automatically.",
        tooltipDetail:
          "Leftover temporary folders from app updates and installers. Anything currently in use by Windows/macOS is skipped safely.",
      },
      devtools: {
        title: "Developer Caches",
        description:
          "npm, pip, Cargo caches, plus node_modules and Rust target/ folders.",
        safetyNote:
          "Can be rebuilt anytime via npm install / cargo build. Review the list before cleaning.",
        tooltipDetail:
          "Package caches and build artifacts. Your source code is never touched; dependencies just need to be reinstalled when you reopen an old project.",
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
