<div align="center">
  <img src="./assets/social-preview.jpg" alt="AirPC Banner" width="760" style="border-radius: 14px;" />
  <h1>AirPC</h1>
  <p><strong>Human-friendly PC X-ray &amp; safe cache cleaner built with Rust + Tauri v2 + Svelte</strong></p>
  <p>
    <a href="https://github.com/pirotehnikng-cloud/AirPC/releases">
      <img src="https://img.shields.io/github/downloads/pirotehnikng-cloud/AirPC/total?style=flat-square&color=10b981&label=Downloads" alt="Total Downloads" />
    </a>
    <a href="https://github.com/pirotehnikng-cloud/AirPC/releases/latest">
      <img src="https://img.shields.io/github/v/release/pirotehnikng-cloud/AirPC?style=flat-square&color=0ea5e9&label=Release" alt="Latest Release" />
    </a>
  </p>
  <p>
    English | <a href="./README.ru.md">Русский</a> · <a href="https://github.com/pirotehnikng-cloud/AirPC/releases">Download</a> · <a href="./SPEC.md">Specification</a>
  </p>
</div>

---

## Why AirPC?

Most PC cleaners are either bloated, full of ads/subscriptions, or dangerously vague about what they delete. **AirPC** translates your disk usage, processes, and hardware into plain language so you can free tens of gigabytes and spot what slows down your PC — **without risking important files**.

### Safety First
- **OS Trash only:** AirPC moves files to the **Recycle Bin / Trash** (`trash` crate), never permanently wiping them behind your back.
- **Exclusions, reveal in folder, dates & confirmation:** Ignore files permanently via the **Exclusions whitelist**, inspect any item in Explorer/Finder, check modification dates, and confirm before moving anything to Trash.
- **Verified releases:** Windows releases include `SHA256SUMS-windows.txt` for integrity checks.
- **Bilingual UI (EN / RU), Light/Dark theme & update checker:** Instant language and theme toggles plus built-in GitHub release update check.

---

## Features (v0.8.0)

### 1. Safe Cache Cleaner & One-Click PC Health Verdict
- **One-Click PC Health Verdict:** Instant health score (`0-100`) summarizing safe cache, OS Trash, active startup apps, and RAM/CPU load.
- **Messengers** — Media caches from Telegram Desktop (`user_data`), Discord, and WhatsApp.
- **Browsers** — Temporary web caches from Chrome, Edge, Yandex Browser, Brave, and Firefox.
- **Forgotten Installers** — `.exe`, `.msi`, `.dmg`, `.pkg`, `.iso`, `.zip`, `.rar`, `.7z` in `Downloads` with selectable age threshold (**7 / 30 / 90 / 365 days**).
- **Games & Shader Cache** — Steam (`shadercache`, `depotcache`, `htmlcache`), Epic Games, NVIDIA (`DXCache`/`GLCache`), AMD, and DirectX shader caches.
- **System & Temp** — Application temporary folders and logs *(in-use files skipped automatically)*.
- **Developer Caches (optional toggle)** — `npm`, `pip`, `Cargo` caches, `node_modules`, and Rust `target/` folders.
- **Extras:** Search & sort (size/date), **Exclusions whitelist**, **Reveal in folder**, **Cleanup history & lifetime freed counter**, and **OS Recycle Bin / Trash** inspection & emptying (Windows & macOS, with confirmation).

### 2. Disk Analyzer & Top-50 Large Files (*"Where did the disk space go?"*)
- Pick any drive or quick folder to see the **Top 20 heaviest folders & files** with visual bars and drill-down navigation.
- Switch to **Large Files (Top 50)** (`50 / 100 / 500 MB / 1 GB` threshold) to hunt down single huge files and reveal or trash them.

### 3. Duplicate File Finder (SHA-256)
- Finds byte-identical files in any selected folder. Keeps the oldest copy unchecked by default and moves selected extra copies to OS Trash.

### 4. What's Slow? (*"Who is slowing down my PC & network?"*)
- Grouped **Top 5 apps by RAM** and **Top 5 apps by CPU** in plain language + live network throughput.
- **End app** button with confirmation dialog and a hard blocklist protecting critical OS services.

### 5. Startup Auditor
- Lists user-level startup entries (Windows `HKCU\Run` & Startup folder, macOS `LaunchAgents`, Linux `~/.config/autostart`) with **one-click reversible disable/enable**.

### 6. Installed Programs & AppData Leftovers (Windows)
- Lists installed software with publisher, version, install date, estimated size, search, and one-click OS uninstaller launch.
- **Scan AppData Leftovers:** Finds large folders (`≥ 10 MB`) in `AppData\Local` and `AppData\Roaming` not matching installed apps.

### 7. PC Passport
- OS, kernel, uptime, CPU model & cores, RAM usage, drives (`SSD`/`HDD`, free space bar), **SSD/HDD Health status** (Windows), and **laptop battery charge + health / wear %** (Windows & macOS).
- **Expandable Detailed Hardware Specs:** GPUs with true **64-bit VRAM detection** (`> 4 GB` supported), driver, resolution/Hz; individual **RAM sticks** (slot, type, MHz, manufacturer, part number); **Motherboard & BIOS**; detailed CPU (socket, clock, L2/L3 cache); network adapters (MAC/IP); audio devices; plus **Copy**, **Save .TXT**, and **Save .JSON** export.

---

## Download

Grab the latest build from [**GitHub Releases**](https://github.com/pirotehnikng-cloud/AirPC/releases):
- **Windows Portable (no installation):** `AirPC-*-windows-x64-portable.exe` or `.zip` (+ `SHA256SUMS-windows.txt`)
- **Windows Installer:** `*-setup.exe` / `.msi`
- **macOS:** `.dmg`

---

## Tech Stack

- **Desktop & Backend:** [Tauri v2](https://v2.tauri.app/) + **Rust** (`jwalk`, `rayon`, `trash`, `sysinfo`, `sha2`, `dirs`, `winreg`)
- **Frontend:** **Svelte 5** + **TypeScript** + **Tailwind CSS v4** + **Lucide Icons**
- **CI / Releases:** GitHub Actions (`.github/workflows/ci.yml` & `.github/workflows/release.yml`)

---

## Building from Source

```bash
npm install
npm run tauri dev
npm run tauri build
```

---

## License

[MIT](./LICENSE)
