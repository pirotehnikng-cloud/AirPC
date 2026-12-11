<div align="center">
  <img src="./assets/logo.jpg" alt="AirPC Logo" width="110" style="border-radius: 20px;" />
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
- **Confirmation & file dates:** Every item shows its modification date and hover details, and AirPC asks for confirmation before moving anything to Trash.
- **Zero-risk defaults:** Passwords, browser history, open tabs, and messenger logins/chats are never touched.
- **Bilingual UI (EN / RU):** Instant language toggle in the header with automatic system language detection.

---

## Features (v0.3.0)

### 1. Safe Cache Cleaner (*"Where did my gigabytes go?"*)
- **Messengers** — Media caches from Telegram Desktop (`user_data`), Discord, and WhatsApp *(chats and logins stay intact; media can re-download from the cloud)*.
- **Browsers** — Temporary web caches from Chrome, Edge, Yandex Browser, Brave, and Firefox *(passwords, bookmarks, history, and tabs are untouched)*.
- **Forgotten Installers** — `.exe`, `.msi`, `.dmg`, `.pkg`, `.iso`, `.zip`, `.rar`, `.7z` files in `Downloads` older than 30 days.
- **System & Temp** — Application temporary folders and logs *(in-use files are skipped automatically)*.
- **Developer Caches (optional toggle)** — `npm`, `pip`, `Cargo` caches, plus `node_modules` and Rust `target/` folders in your project directories.

### 2. What's Slow? (*"Who is slowing down my PC & network?"*)
- Grouped **Top 5 apps by RAM** and **Top 5 apps by CPU** in plain language (e.g. combining dozens of `svchost.exe` or browser helper processes into one app).
- Live network interface throughput snapshot (`↓ RX` / `↑ TX`).

### 3. Startup Auditor
- Lists user-level startup entries (Windows `HKCU\Run` & Startup folder, macOS `LaunchAgents`, Linux `~/.config/autostart`).
- **One-click reversible disable/enable** without touching critical OS services.

### 4. PC Passport
- Single-screen summary of OS, kernel, uptime, CPU model & cores, RAM usage, drives (`SSD`/`HDD`, free space bar), and laptop battery status.

---

## Download

Grab the latest build from [**GitHub Releases**](https://github.com/pirotehnikng-cloud/AirPC/releases):
- **Windows Portable (no installation):** `AirPC-*-windows-x64-portable.exe` or `.zip`
- **Windows Installer:** `*-setup.exe` / `.msi`
- **macOS:** `.dmg`

---

## Tech Stack

- **Desktop & Backend:** [Tauri v2](https://v2.tauri.app/) + **Rust** (`jwalk`, `rayon`, `trash`, `sysinfo`, `dirs`, `winreg`)
- **Frontend:** **Svelte 5** + **TypeScript** + **Tailwind CSS v4** + **Lucide Icons**
- **CI / Releases:** GitHub Actions (`.github/workflows/ci.yml` & `.github/workflows/release.yml`)

---

## Building from Source

### Prerequisites
- [Node.js](https://nodejs.org/) (v20+)
- [Rust](https://rustup.rs/) (stable)
- Platform prerequisites for [Tauri v2](https://v2.tauri.app/start/prerequisites/)

### Commands
```bash
# Install frontend dependencies
npm install

# Run in development mode (Tauri desktop window)
npm run tauri dev

# Build production installer (.exe / .msi / .dmg)
npm run tauri build
```

---

## License

[MIT](./LICENSE)
