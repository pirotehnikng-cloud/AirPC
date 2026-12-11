<div align="center">
  <img src="./assets/logo.jpg" alt="Логотип AirPC" width="110" style="border-radius: 20px;" />
  <h1>AirPC</h1>
  <p><strong>«Рентген компа» и безопасный очиститель кэша на Rust + Tauri v2 + Svelte</strong></p>
  <p>
    <a href="https://github.com/pirotehnikng-cloud/AirPC/releases">
      <img src="https://img.shields.io/github/downloads/pirotehnikng-cloud/AirPC/total?style=flat-square&color=10b981&label=%D0%A1%D0%BA%D0%B0%D1%87%D0%B8%D0%B2%D0%B0%D0%BD%D0%B8%D0%B9" alt="Всего скачиваний" />
    </a>
    <a href="https://github.com/pirotehnikng-cloud/AirPC/releases/latest">
      <img src="https://img.shields.io/github/v/release/pirotehnikng-cloud/AirPC?style=flat-square&color=0ea5e9&label=%D0%A0%D0%B5%D0%BB%D0%B8%D0%B7" alt="Последний релиз" />
    </a>
  </p>
  <p>
    <a href="./README.md">English</a> | Русский · <a href="https://github.com/pirotehnikng-cloud/AirPC/releases">Скачать</a> · <a href="./SPEC.md">Спецификация</a>
  </p>
</div>

---

## Зачем нужен AirPC?

Большинство «очистителей ПК» перегружены рекламой, подписками или непонятными кнопками с риском удалить что-то нужное. **AirPC** переводит состояние диска, процессов и железа на человеческий язык: помогает освободить десятки гигабайт за секунды и увидеть, кто тормозит компьютер — **без страха сломать систему**.

### Правила безопасности
- **Удаление только в Корзину ОС:** AirPC перемещает файлы в системную Корзину (крейт `trash`), а не стирает их мимо неё.
- **Даты файлов и подтверждение:** у каждого файла видна дата изменения и всплывающая карточка с деталями, а перед очисткой показывается окно подтверждения.
- **Важное не трогаем:** пароли, история браузера, открытые вкладки, переписки и сессии мессенджеров остаются на месте.
- **Два языка сразу (RU / EN):** переключатель в шапке + автоопределение языка системы.

---

## Возможности (v0.3.0)

### 1. Безопасный очиститель (*«Где мои гигабайты?»*)
- **Мессенджеры** — кэш медиафайлов Telegram Desktop (`user_data`), Discord и WhatsApp *(чаты и вход не трогаем; медиа при необходимости подгрузятся из облака)*.
- **Браузеры** — временный кэш Chrome, Edge, Яндекс Браузера, Brave и Firefox *(пароли, закладки, история и вкладки не трогаем)*.
- **Забытые установщики** — `.exe`, `.msi`, `.dmg`, `.pkg`, `.iso`, `.zip`, `.rar`, `.7z` в папке `Загрузки` старше 30 дней.
- **Система и Temp** — временные файлы программ и логи *(занятые системой файлы пропускаются автоматически)*.
- **Для разработчиков (опционально)** — кэши `npm`, `pip`, `Cargo`, а также папки `node_modules` и `target/` в проектах.

### 2. «Кто тормозит?» (*«Кто сейчас тормозит и жрёт сеть?»*)
- Сгруппированный **топ-5 программ по памяти (RAM) и нагрузке (CPU)** на понятном языке (без сотен дублей `svchost.exe` и вкладок).
- Текущая сетевая активность по интерфейсам (`↓` приём / `↑` отдача).

### 3. Ревизор автозагрузки
- Список пользовательских программ в автозапуске (`HKCU\Run` и папка `Автозагрузка` на Windows, `LaunchAgents` на macOS, `~/.config/autostart` на Linux).
- **Обратимое отключение/включение в один клик** без риска задеть системные службы.

### 4. Паспорт ПК
- Сводка на одном экране: ОС, ядро, время работы, процессор и ядра, оперативная память, диски (`SSD`/`HDD`, шкала свободного места) и статус батареи ноутбука.

---

## Скачать

Готовые сборки доступны в разделе [**GitHub Releases**](https://github.com/pirotehnikng-cloud/AirPC/releases):
- **Windows Портативная (без установки):** `AirPC-*-windows-x64-portable.exe` или `.zip`
- **Windows Установщик:** `*-setup.exe` / `.msi`
- **macOS:** `.dmg`

---

## Стек

- **Desktop & Backend:** [Tauri v2](https://v2.tauri.app/) + **Rust** (`jwalk`, `rayon`, `trash`, `sysinfo`, `dirs`, `winreg`)
- **Frontend:** **Svelte 5** + **TypeScript** + **Tailwind CSS v4** + **Lucide Icons**
- **Сборка и релизы:** GitHub Actions (`.github/workflows/ci.yml` и `.github/workflows/release.yml`)

---

## Локальная сборка

### Что понадобится
- [Node.js](https://nodejs.org/) (v20+)
- [Rust](https://rustup.rs/) (stable)
- Зависимости платформы для [Tauri v2](https://v2.tauri.app/start/prerequisites/)

### Команды
```bash
# Установить зависимости фронтенда
npm install

# Запустить в режиме разработки
npm run tauri dev

# Собрать релизный установщик (.exe / .msi / .dmg)
npm run tauri build
```

---

## Лицензия

[MIT](./LICENSE)
