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
  revealBtn: string;
  installerAgeLabel: string;
  daysOption: (days: number) => string;
  searchPlaceholder: string;
  sortBySize: string;
  sortByDate: string;
  noSearchMatches: string;
  lifetimeFreedLabel: (size: string, runs: number) => string;
  trashTitle: string;
  trashItems: (count: number) => string;
  emptyTrashBtn: string;
  emptyingTrashBtn: string;
  emptyTrashConfirmTitle: string;
  emptyTrashConfirmText: string;
  emptyTrashProceed: string;
  updateAvailable: (ver: string) => string;
  checkUpdatesBtn: string;
  checkingUpdates: string;
  upToDate: string;
  tabs: {
    cleaner: string;
    analyzer: string;
    duplicates: string;
    activity: string;
    startup: string;
    apps: string;
    passport: string;
  };
  themeToggleTitle: string;
  analyzerModeFolders: string;
  analyzerModeLargeFiles: string;
  largeFilesMinLabel: string;
  largeFilesSummary: (count: number, size: string, duration: string) => string;
  largeFilesNone: string;
  appsTitle: string;
  appsSubtitle: string;
  appsSearchPlaceholder: string;
  appsUninstallBtn: string;
  appsEmpty: string;
  appsCount: (count: number) => string;
  passportExportTxt: string;
  passportExportJson: string;
  healthTitle: string;
  healthBtn: string;
  healthScanning: string;
  healthScoreLabel: (score: number) => string;
  healthGoodText: string;
  healthWarnText: string;
  healthMetricCache: string;
  healthMetricTrash: string;
  healthMetricStartup: string;
  healthMetricLoad: string;
  appsLeftoversBtn: string;
  appsLeftoversScanning: string;
  appsLeftoversTitle: string;
  appsLeftoversHint: string;
  appsLeftoversEmpty: string;
  excludeBtn: string;
  exclusionsTitle: (count: number) => string;
  exclusionsEmpty: string;
  restoreExclusionBtn: string;
  clearExclusionsBtn: string;
  historyToggle: string;
  historyDeletedCount: (count: number) => string;
  duplicatesTitle: string;
  duplicatesSubtitle: string;
  duplicatesScanBtn: string;
  duplicatesScanningBtn: string;
  duplicatesEmpty: string;
  duplicatesNoneFound: string;
  duplicatesSummary: (groups: number, wasted: string, duration: string) => string;
  duplicatesKeepBadge: string;
  duplicatesMoveSelected: (count: number, size: string) => string;
  killAppBtn: string;
  killAppConfirmTitle: (name: string) => string;
  killAppConfirmText: (name: string, count: number) => string;
  killAppProceed: string;
  analyzerTitle: string;
  analyzerSubtitle: string;
  analyzerScanBtn: string;
  analyzerUpBtn: string;
  analyzerPathPlaceholder: string;
  analyzerEmpty: string;
  analyzerTopLabel: (count: number, duration: string) => string;
  passportHealthTitle: string;
  passportBatteryHealth: (health: number, wear: number) => string;
  passportDetailsShow: string;
  passportDetailsHide: string;
  passportDetailsLoading: string;
  passportCopySpecs: string;
  passportGpuTitle: string;
  passportRamModulesTitle: string;
  passportMotherboardTitle: string;
  passportCpuDetailTitle: string;
  passportNetworkAdaptersTitle: string;
  passportAudioTitle: string;
  passportDriverLabel: string;
  passportResolutionLabel: string;
  passportVramLabel: string;
  passportBiosLabel: string;
  passportSocketLabel: string;
  passportMaxClockLabel: string;
  passportCacheLabel: string;
  passportArchLabel: string;
  passportModelLabel: string;
  passportEmptyDetail: string;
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
    aboutSubtitle: "Версия 0.8.0 • Open-Source (MIT)",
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
    revealBtn: "Показать в папке",
    installerAgeLabel: "Установщики старше",
    daysOption: (days) => `${days} дн.`,
    searchPlaceholder: "Поиск по имени файла...",
    sortBySize: "По размеру",
    sortByDate: "По дате",
    noSearchMatches: "По запросу ничего не найдено.",
    lifetimeFreedLabel: (size, runs) =>
      `За всё время освобождено: ${size} (${runs} очист.)`,
    trashTitle: "Системная Корзина",
    trashItems: (count) => `${count} объект(ов) в Корзине`,
    emptyTrashBtn: "Очистить Корзину",
    emptyingTrashBtn: "Очищаю...",
    emptyTrashConfirmTitle: "Окончательно очистить Корзину?",
    emptyTrashConfirmText:
      "Внимание: файлы внутри системной Корзины будут удалены безвозвратно. Убедитесь, что там не осталось нужных файлов.",
    emptyTrashProceed: "Очистить навсегда",
    updateAvailable: (ver) => `Доступна новая версия AirPC v${ver}!`,
    checkUpdatesBtn: "Проверить обновления",
    checkingUpdates: "Проверяю...",
    upToDate: "У вас установлена последняя версия.",
    tabs: {
      cleaner: "Очиститель",
      analyzer: "Анализ диска",
      duplicates: "Дубликаты",
      activity: "Кто тормозит?",
      startup: "Автозагрузка",
      apps: "Программы",
      passport: "Паспорт ПК",
    },
    themeToggleTitle: "Переключить светлую / тёмную тему",
    analyzerModeFolders: "Папки и файлы (Топ-20)",
    analyzerModeLargeFiles: "Крупные файлы (Топ-50)",
    largeFilesMinLabel: "От размера",
    largeFilesSummary: (count, size, duration) =>
      `Найдено крупных файлов: ${count} на ${size} за ${duration}`,
    largeFilesNone: "Крупных файлов больше выбранного порога не найдено.",
    appsTitle: "Установленные программы",
    appsSubtitle: "Список программ с размером и быстрым запуском стандартного удаления.",
    appsSearchPlaceholder: "Поиск программы или издателя...",
    appsUninstallBtn: "Удалить",
    appsEmpty: "Программы не найдены (функция доступна на Windows).",
    appsCount: (count) => `Программ: ${count}`,
    passportExportTxt: "Скачать .TXT",
    passportExportJson: "Скачать .JSON",
    healthTitle: "Вердикт здоровья ПК в 1 клик",
    healthBtn: "Проверить здоровье ПК",
    healthScanning: "Проверяю...",
    healthScoreLabel: (score) => `Оценка: ${score}/100`,
    healthGoodText: "Компьютер в отличной форме!",
    healthWarnText: "Есть что почистить или оптимизировать — посмотрите карточки ниже.",
    healthMetricCache: "Безопасный кэш",
    healthMetricTrash: "Корзина",
    healthMetricStartup: "В автозагрузке",
    healthMetricLoad: "Нагрузка RAM / CPU",
    appsLeftoversBtn: "Найти хвосты в AppData",
    appsLeftoversScanning: "Ищу остатки...",
    appsLeftoversTitle: "Возможные остатки в AppData (≥ 10 МБ)",
    appsLeftoversHint: "Папки в AppData, не совпавшие с установленными программами. Перед удалением откройте папку и убедитесь, что она больше не нужна.",
    appsLeftoversEmpty: "Крупных остаточных папок в AppData не найдено.",
    excludeBtn: "Не показывать (исключить)",
    exclusionsTitle: (count) => `Исключения (${count})`,
    exclusionsEmpty: "Список исключений пуст.",
    restoreExclusionBtn: "Вернуть",
    clearExclusionsBtn: "Очистить все",
    historyToggle: "История",
    historyDeletedCount: (count) => `${count} поз.`,
    duplicatesTitle: "Поиск дубликатов файлов",
    duplicatesSubtitle:
      "Сравнивает файлы по точному содержимому (SHA-256). Самая старая копия по умолчанию остаётся нетронутой.",
    duplicatesScanBtn: "Найти дубликаты",
    duplicatesScanningBtn: "Ищу...",
    duplicatesEmpty: "Выберите папку выше (например, Загрузки или Документы), чтобы найти одинаковые файлы.",
    duplicatesNoneFound: "Дубликаты не найдены — всё чисто!",
    duplicatesSummary: (groups, wasted, duration) =>
      `Групп дубликатов: ${groups} • Лишнего места: ${wasted} • ${duration}`,
    duplicatesKeepBadge: "оставим",
    duplicatesMoveSelected: (count, size) => `В корзину (${count} шт. / ${size})`,
    killAppBtn: "Закрыть",
    killAppConfirmTitle: (name) => `Завершить «${name}»?`,
    killAppConfirmText: (name, count) =>
      `Будут закрыты все процессы «${name}» (${count} шт.). Несохранённые данные в этом приложении могут быть потеряны.`,
    killAppProceed: "Да, закрыть",
    analyzerTitle: "Куда пропало место?",
    analyzerSubtitle:
      "Выберите диск или папку — AirPC покажет топ-20 самых тяжёлых папок и файлов с визуальной шкалой.",
    analyzerScanBtn: "Анализировать",
    analyzerUpBtn: "Вверх",
    analyzerPathPlaceholder: "Введите путь, например C:\\ или D:\\",
    analyzerEmpty: "Выберите диск или папку выше, чтобы увидеть, кто занимает больше всего места.",
    analyzerTopLabel: (count, duration) => `Показано топ-${count} за ${duration}`,
    passportHealthTitle: "Здоровье накопителей (SSD / HDD)",
    passportBatteryHealth: (health, wear) => `Здоровье: ${health}% (износ ${wear}%)`,
    passportDetailsShow: "Показать подробные характеристики ПК",
    passportDetailsHide: "Скрыть подробные характеристики",
    passportDetailsLoading: "Собираю подробную информацию о железе...",
    passportCopySpecs: "Скопировать весь паспорт ПК",
    passportGpuTitle: "Видеокарты (GPU)",
    passportRamModulesTitle: "Планки оперативной памяти (RAM)",
    passportMotherboardTitle: "Материнская плата и BIOS",
    passportCpuDetailTitle: "Процессор (подробно)",
    passportNetworkAdaptersTitle: "Сетевые адаптеры",
    passportAudioTitle: "Звуковые устройства",
    passportDriverLabel: "Драйвер",
    passportResolutionLabel: "Экран",
    passportVramLabel: "Видеопамять",
    passportBiosLabel: "BIOS",
    passportSocketLabel: "Сокет",
    passportMaxClockLabel: "Макс. частота",
    passportCacheLabel: "Кэш",
    passportArchLabel: "Архитектура",
    passportModelLabel: "Модель системы",
    passportEmptyDetail: "Нет данных для этой ОС или устройства.",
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
      games: {
        title: "Игры и шейдеры",
        description:
          "Кэш Steam (shadercache, depotcache), Epic Games, NVIDIA DXCache/GLCache, AMD и DirectX.",
        safetyNote:
          "Сами игры и сохранения не трогаем — удаляется только временный кэш шейдеров и веб-окна.",
        tooltipDetail:
          "Видеодрайверы и лаунчеры заново сгенерируют нужные шейдеры при следующем запуске игры.",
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
    aboutSubtitle: "Version 0.8.0 • Open-Source (MIT)",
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
    revealBtn: "Reveal in folder",
    installerAgeLabel: "Installers older than",
    daysOption: (days) => `${days}d`,
    searchPlaceholder: "Filter by filename...",
    sortBySize: "By size",
    sortByDate: "By date",
    noSearchMatches: "No matching items.",
    lifetimeFreedLabel: (size, runs) =>
      `Freed all-time: ${size} (${runs} cleanups)`,
    trashTitle: "OS Recycle Bin / Trash",
    trashItems: (count) => `${count} item(s) in Trash`,
    emptyTrashBtn: "Empty Trash",
    emptyingTrashBtn: "Emptying...",
    emptyTrashConfirmTitle: "Permanently empty Recycle Bin?",
    emptyTrashConfirmText:
      "Warning: files inside the OS Recycle Bin will be permanently deleted. Make sure you don't need anything inside.",
    emptyTrashProceed: "Empty permanently",
    updateAvailable: (ver) => `AirPC v${ver} is available!`,
    checkUpdatesBtn: "Check for updates",
    checkingUpdates: "Checking...",
    upToDate: "You are on the latest version.",
    tabs: {
      cleaner: "Cleaner",
      analyzer: "Disk Analyzer",
      duplicates: "Duplicates",
      activity: "What's Slow?",
      startup: "Startup",
      apps: "Apps",
      passport: "PC Passport",
    },
    themeToggleTitle: "Switch Light / Dark theme",
    analyzerModeFolders: "Folders & Files (Top 20)",
    analyzerModeLargeFiles: "Large Files (Top 50)",
    largeFilesMinLabel: "Min size",
    largeFilesSummary: (count, size, duration) =>
      `Found ${count} large file(s) totaling ${size} in ${duration}`,
    largeFilesNone: "No files found above the selected size threshold.",
    appsTitle: "Installed Programs",
    appsSubtitle: "List of installed software with size and one-click OS uninstaller launch.",
    appsSearchPlaceholder: "Search app or publisher...",
    appsUninstallBtn: "Uninstall",
    appsEmpty: "No installed apps found (supported on Windows).",
    appsCount: (count) => `Apps: ${count}`,
    passportExportTxt: "Save .TXT",
    passportExportJson: "Save .JSON",
    healthTitle: "One-Click PC Health Verdict",
    healthBtn: "Check PC Health",
    healthScanning: "Checking...",
    healthScoreLabel: (score) => `Score: ${score}/100`,
    healthGoodText: "Your PC is in great shape!",
    healthWarnText: "A few optimizations available — review the metrics below.",
    healthMetricCache: "Safe cache",
    healthMetricTrash: "OS Trash",
    healthMetricStartup: "Startup apps",
    healthMetricLoad: "RAM / CPU load",
    appsLeftoversBtn: "Scan AppData Leftovers",
    appsLeftoversScanning: "Scanning...",
    appsLeftoversTitle: "Potential AppData Leftovers (≥ 10 MB)",
    appsLeftoversHint: "AppData folders not matching currently installed programs. Reveal in folder before moving to Trash.",
    appsLeftoversEmpty: "No large leftover folders found in AppData.",
    excludeBtn: "Ignore (exclude from scans)",
    exclusionsTitle: (count) => `Exclusions (${count})`,
    exclusionsEmpty: "No excluded paths yet.",
    restoreExclusionBtn: "Restore",
    clearExclusionsBtn: "Clear all",
    historyToggle: "History",
    historyDeletedCount: (count) => `${count} items`,
    duplicatesTitle: "Duplicate File Finder",
    duplicatesSubtitle:
      "Compares files by exact content (SHA-256). The oldest copy stays unchecked by default.",
    duplicatesScanBtn: "Find Duplicates",
    duplicatesScanningBtn: "Scanning...",
    duplicatesEmpty: "Pick a folder above (e.g. Downloads or Home) to find byte-identical files.",
    duplicatesNoneFound: "No duplicate files found!",
    duplicatesSummary: (groups, wasted, duration) =>
      `${groups} duplicate group(s) • Wasted: ${wasted} • ${duration}`,
    duplicatesKeepBadge: "keep",
    duplicatesMoveSelected: (count, size) => `Move to Trash (${count} / ${size})`,
    killAppBtn: "End app",
    killAppConfirmTitle: (name) => `Close "${name}"?`,
    killAppConfirmText: (name, count) =>
      `This will terminate all ${count} process(es) of "${name}". Unsaved work in that app may be lost.`,
    killAppProceed: "Yes, close it",
    analyzerTitle: "Where did the disk space go?",
    analyzerSubtitle:
      "Pick any drive or folder to see the Top 20 heaviest folders and files with visual bars.",
    analyzerScanBtn: "Analyze",
    analyzerUpBtn: "Up",
    analyzerPathPlaceholder: "Enter path, e.g. C:\\ or D:\\",
    analyzerEmpty: "Select a drive or folder above to find what uses the most space.",
    analyzerTopLabel: (count, duration) => `Showing top ${count} in ${duration}`,
    passportHealthTitle: "Drive Health (SSD / HDD)",
    passportBatteryHealth: (health, wear) => `Health: ${health}% (wear ${wear}%)`,
    passportDetailsShow: "Show detailed hardware specs",
    passportDetailsHide: "Hide detailed specs",
    passportDetailsLoading: "Gathering detailed hardware info...",
    passportCopySpecs: "Copy full PC specs",
    passportGpuTitle: "Graphics Cards (GPU)",
    passportRamModulesTitle: "Memory Modules (RAM)",
    passportMotherboardTitle: "Motherboard & BIOS",
    passportCpuDetailTitle: "Processor (Detailed)",
    passportNetworkAdaptersTitle: "Network Adapters",
    passportAudioTitle: "Audio Devices",
    passportDriverLabel: "Driver",
    passportResolutionLabel: "Display",
    passportVramLabel: "VRAM",
    passportBiosLabel: "BIOS",
    passportSocketLabel: "Socket",
    passportMaxClockLabel: "Max Clock",
    passportCacheLabel: "Cache",
    passportArchLabel: "Architecture",
    passportModelLabel: "System Model",
    passportEmptyDetail: "No data reported on this OS or device.",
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
      games: {
        title: "Games & Shader Cache",
        description:
          "Steam (shadercache, depotcache), Epic Games, NVIDIA DXCache/GLCache, AMD & DirectX cache.",
        safetyNote:
          "Installed games and save files are never touched — only temporary shader and web caches.",
        tooltipDetail:
          "Drivers and game launchers rebuild shader caches automatically on next launch if needed.",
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
