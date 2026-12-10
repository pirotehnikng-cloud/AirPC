<div align="center">
  <img src="./assets/logo.jpg" alt="AirPC Logo" width="110" style="border-radius: 20px;" />
  <h1>AirPC</h1>
  <p><strong>Human-friendly PC X-ray &amp; safe cache cleaner built with Rust + Tauri v2 + Svelte</strong></p>
  <p>
    English | <a href="./README.ru.md">Русский</a> · <a href="./SPEC.md">Specification</a>
  </p>
</div>

---

## Why AirPC?

Most PC cleaners are either bloated, full of ads/subscriptions, or dangerously vague about what they delete. **AirPC** translates your disk usage into plain language so you can free tens of gigabytes in seconds — **without risking important files**.

### Safety First
- **OS Trash only:** By default, AirPC moves files to the **Recycle Bin / Trash** (`trash` crate), never permanently wiping them behind your back.
- **Full transparency:** Expand any category to inspect exact file/folder paths and uncheck anything you want to keep.
- **Zero-risk defaults:** Passwords, browser history, open tabs, and messenger logins/chats are never touched.
- **Bilingual UI (EN / RU):** Instant language toggle in the header with automatic system language detection.

---

## What It Scans (MVP v0.1)

1. **Messengers** — Media caches from Telegram Desktop (`user_data`), Discord, and WhatsApp *(chats and logins stay intact; media can re-download from the cloud)*.
2. **Browsers** — Temporary web caches from Chrome, Edge, Yandex Browser, Brave, and Firefox *(passwords, bookmarks, history, and tabs are untouched)*.
3. **Forgotten Installers** — `.exe`, `.msi`, `.dmg`, `.pkg`, `.iso`, `.zip`, `.rar`, `.7z` files in `Downloads` older than 30 days.
4. **System & Temp** — Application temporary folders and logs *(in-use files are skipped automatically)*.
5. **Developer Caches (optional toggle)** — `npm`, `pip`, `Cargo` caches, plus `node_modules` and Rust `target/` folders in your project directories.

### Roadmap (v1.1+)
- **Who is slowing down my PC & network?** — Top 5 apps by RAM/CPU and background traffic in plain language.
- **Startup Auditor** — User startup apps with one-click disable.
- **PC Passport** — Hardware summary, SSD health, and laptop battery wear on one screen.

---

## Tech Stack

- **Desktop & Backend:** [Tauri v2](https://v2.tauri.app/) + **Rust** (`jwalk`, `rayon`, `trash`, `dirs`)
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

### Automated GitHub Builds
- Every push/PR runs `.github/workflows/ci.yml` (`svelte-check`, `vite build`, and `cargo check` on Windows, macOS, and Linux).
- Pushing a version tag (e.g. `git tag v0.1.0 && git push origin v0.1.0`) or running **Release** manually in the **Actions** tab builds native installers for **Windows** and **macOS** via `.github/workflows/release.yml`.

---

## License

[MIT](./LICENSE)
