<div align="center">

<img src="src-tauri/icons/icon.png" alt="WindowsPathManager Logo" width="96" height="96" />

<h1>WindowsPathManager (v0.1.2)</h1>

<p><strong>Portable Windows User <code>PATH</code> Manager (<code>HKCU\Environment\Path</code>) — No Administrator Rights Required</strong><br />
Built with <strong>Rust</strong> + <strong>Tauri v2</strong> + <strong>React</strong> + <strong>TypeScript</strong> &middot; Zed.dev One Dark &amp; One Light Themes &middot; IoskeleyMono</p>

<p>
  <a href="https://github.com/aozora-kenzu/Windows-Path-Manager/releases"><img src="https://badges.botsec.dev/github/v/release/aozora-kenzu/Windows-Path-Manager?logo=github&logoColor=white" alt="Release" /></a>
  <a href="https://github.com/aozora-kenzu/Windows-Path-Manager/commits/main"><img src="https://badges.botsec.dev/github/last-commit/aozora-kenzu/Windows-Path-Manager?logo=github&logoColor=white" alt="Last commit" /></a>
</p>

<p>
  <a href="LICENSE"><img src="https://badges.botsec.dev/github/license/aozora-kenzu/Windows-Path-Manager?logo=github&logoColor=white" alt="License" /></a>
  <a href="https://github.com/aozora-kenzu/Windows-Path-Manager/releases"><img src="https://badges.botsec.dev/github/downloads/aozora-kenzu/Windows-Path-Manager/total?logo=github&logoColor=white" alt="Total downloads" /></a>
  <img src="https://badges.botsec.dev/badge/Windows-10%2F11-0078D4" alt="Windows 10/11" />
  <a href="https://tauri.app/"><img src="https://badges.botsec.dev/badge/Tauri-v2%20%2B%20Rust-F59E0B?logo=tauri&logoColor=white" alt="Tauri v2 + Rust" /></a>
  <a href="https://react.dev/"><img src="https://badges.botsec.dev/badge/React-TypeScript-3178C6?logo=react&logoColor=white" alt="React + TypeScript" /></a>
</p>

<p>
  <a href="https://t.me/AozoraKZ"><img src="https://badges.botsec.dev/badge/Telegram-2CA5E0?logo=telegram&logoColor=white" alt="Telegram" /></a>
  <a href="mailto:aozora@botsec.dev"><img src="https://badges.botsec.dev/badge/Email-D14836?logo=gmail&logoColor=white" alt="Email" /></a>
  <a href="https://botsec.dev"><img src="https://badges.botsec.dev/badge/Website-58a6ff?logo=googlechrome&logoColor=white" alt="Website" /></a>
</p>

<br />

<img src="docs/screenshots/user-path.png" alt="WindowsPathManager User PATH Workspace" width="900" />

</div>

---

## Overview

**WindowsPathManager** is a lightweight, single-executable (~4.5 MB) portable desktop utility for safely inspecting, organizing, validating, and debugging your Windows **User `PATH`** (`HKEY_CURRENT_USER\Environment\Path`) as a **standard non-admin user** — with zero installer and zero UAC elevation prompts.

Styled after **[Zed.dev](https://zed.dev)** (One Dark & One Light themes) using the bundled **IoskeleyMono** font, it replaces Windows' cramped legacy Environment Variables dialog with a fast, diff-reviewed, IDE-grade workflow.

---

## Screenshots

| Cross-Directory Conflict Detector | `where` Precedence Inspector |
| :---: | :---: |
| <img src="docs/screenshots/conflicts.png" alt="Cross-Directory Conflict Detection" /> | <img src="docs/screenshots/where-inspector.png" alt="where Precedence Inspector" /> |
| **Named Snapshots & Auto-Backups** | **About & Portable Self-Updater** |
| <img src="docs/screenshots/snapshots.png" alt="Snapshots and Auto-Backups" /> | <img src="docs/screenshots/about-modal.png" alt="About Modal and GitHub Self-Updater" /> |

---

## Highlights

- **Full User `PATH` CRUD (No Admin Required)** — Add (via text or native Folder Picker), inline edit, delete, drag-and-drop reorder, or move entries up/down to control resolution precedence.
- **Read-Only System `PATH` Reference** — View `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment\Path` safely to spot overlaps and understand Windows evaluation order.
- **Draft & Apply Mode + Undo/Redo** — Stage edits, bulk changes, and cleanups safely in memory (`Ctrl+Z` / `Ctrl+Y`), review the exact diff (`Added` / `Removed` / `Reordered` / `Parked`) and character length (`> 2,048` / `> 4,096` warnings), then commit with `Ctrl+S`.
- **Automatic `WM_SETTINGCHANGE` Broadcast** — Notifies Windows on Apply so newly opened terminals and apps immediately pick up the updated `PATH` without logging out or restarting.
- **`%VAR%` (`REG_EXPAND_SZ`) Preservation** — Keeps tokens like `%USERPROFILE%\bin` intact in the registry (never downgrading to `REG_SZ`) while showing a live `ExpandEnvironmentStringsW` preview beneath each entry.
- **Validation & 1-Click Clean-up** — Flags missing folders, file-instead-of-directory targets, unresolved `%VAR%` tokens, extra quotes/spaces, exact User/System duplicates, and symlink/junction same-target duplicates, with a 1-click **Clean** button for broken & exact-duplicate entries.
- **Cross-Directory Conflict Detection** — Automatically scans `PATHEXT` executables across System and Draft User `PATH` to detect when two *different* directories ship the same command (e.g. `ffmpeg`, `go`, `python`), supports **Group by Dir** / **By Command** views, filters out Windows built-in aliases (`notepad`) and installer binaries (`unins000`) as toggleable **Noise**, and offers 1-click **Move to Top** / **Park**.
- **`where` Precedence Inspector** — Simulates Windows command resolution (**System `PATH` evaluated before User `PATH`**) using `PATHEXT` to show exact `#1 WINNER` vs `SHADOWED` / `SHADOWED BY SYSTEM` paths, sizes, and timestamps.
- **Temporary Entry Parking** — Toggle any User `PATH` entry off temporarily without deleting it (stored locally in `parked.json` with its preferred index).
- **Bulk Raw Editor & Import/Export** — Edit all paths 1-per-line in a monospace editor, or export/import configurations as **JSON** (Active + Parked) or **TXT** (Merge or Replace Draft).
- **Auto-Backups & Named Snapshots** — Every Apply automatically saves a timestamped backup (retaining the latest 50), alongside Named Snapshots (e.g., *Work*, *Node 26*) with live diffing and 1-click **Restore to Draft**.
- **Portable-First Storage** — Stores `settings.json`, `parked.json`, `backups/`, and `snapshots/` in `./data` beside `WindowsPathManager.exe`, automatically falling back to `%LOCALAPPDATA%\WindowsPathManager\data` if the executable folder is read-only.
- **Built-In GitHub Self-Updater** — Check for new GitHub Releases inside **About** and run **Update & Restart** to atomically swap the portable `.exe` in-place (with PE header validation and rollback safety).

---

## Windows Precedence & Safety Notes

- **How Windows Evaluates `PATH`:** Windows always prepends **System `PATH`** (`HKLM`) before **User `PATH`** (`HKCU`). If a binary exists in System `PATH`, a User `PATH` entry with the same command will be marked **`SHADOWED BY SYSTEM`** in **Conflicts** and **where Inspector**.
- **Atomic Self-Update:** When updating via **About -> Update & Restart**, the app validates the GitHub repository release URL, verifies the `.sha256` checksum (when published), checks the Windows PE structure (`PE\0\0`, target architecture, sections) and application identity markers, swaps the running binary to `.old`, launches the updated executable, rolls back automatically if launch fails, and deletes `.old` on startup.

---

## Portable Setup & Directory Layout

1. Download **`WindowsPathManager.exe`** (standalone) or **`WindowsPathManager-v0.1.2-win-x64-portable.zip`** from [GitHub Releases](https://github.com/aozora-kenzu/Windows-Path-Manager/releases/latest).
2. Extract (if using `.zip`) and place `WindowsPathManager.exe` anywhere (USB drive, `C:\AppPath`, Desktop, etc.) and run it — no installation or Administrator privileges required.
3. Make edits in **User PATH**, inspect changes via **Review & Apply**, and confirm to write `HKCU\Environment\Path` and broadcast `WM_SETTINGCHANGE`.

> **System Requirements:** Windows 10 or Windows 11 (x64) with Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and modern Windows 10).

On first launch, portable data is stored in `./data` beside `WindowsPathManager.exe` (falling back to `%LOCALAPPDATA%\WindowsPathManager\data` if the executable folder is read-only):

```text
WindowsPathManager/
├── WindowsPathManager.exe
└── data/
    ├── settings.json          # App settings
    ├── parked.json            # Temporarily parked PATH entries
    ├── backups/               # Automatic timestamped backups (latest 50)
    └── snapshots/             # Named snapshots (e.g. Work, Node 26)
```

---

## Build, Test & Publish from Source

### Prerequisites
- [Rust](https://rustup.rs/) (MSVC toolchain on Windows)
- [Node.js](https://nodejs.org/) (v20+)

### Quick Build (`build.bat`)
Runs Rust unit tests, frontend type-checks, builds the portable executable, and publishes `dist/win-x64/WindowsPathManager.exe` with its `.sha256` checksum:
```powershell
.\build.bat --no-pause
```

### Manual Commands
```powershell
# Install frontend dependencies
npm install

# Run Rust unit tests (registry encoding, validation, storage, conflict detection, updater)
cargo test --manifest-path src-tauri/Cargo.toml

# Type-check frontend
npx tsc --noEmit

# Run in Tauri dev mode
npm run tauri dev
```

### CI & Automated Releases
This repository uses GitHub Actions (`.github/workflows/ci.yml` and `.github/workflows/release.yml`) to run CI checks on `main` and automatically publish signed-checksum portable releases (`.exe`, `.exe.sha256`, `-win-x64-portable.zip`, `-win-x64-portable.zip.sha256`) on `v*.*.*` tags using notes extracted from [`CHANGELOG.md`](CHANGELOG.md).

---

## Solution Architecture

```text
Windows-PATH-Manager/
├── public/fonts/               # Bundled IoskeleyMono WOFF2 font family
├── docs/screenshots/           # Application screenshots
├── src/                        # React + TypeScript Zed-themed frontend
│   ├── components/             # TitleBar, UserPathView, SystemPathView, ConflictsView,
│   │                           # WhereInspectorView, SnapshotsBackupsView, AboutModal, Modals, StatusBar
│   ├── hooks/usePathDraft.ts   # Draft state, Undo/Redo stack, diffing & debounced validation
│   ├── styles/                 # IoskeleyMono @font-face, Zed One Dark/Light themes, responsive CSS
│   ├── api.ts                  # Typed Tauri IPC & native dialog wrappers
│   └── types.ts                # Shared TypeScript interfaces
└── src-tauri/                  # Rust + Tauri v2 backend
    └── src/
        ├── main.rs             # Tauri builder, command registration & startup cleanup
        ├── commands.rs         # Async/blocking Tauri IPC command handlers
        ├── registry.rs         # HKCU/HKLM registry R/W, UTF-16LE, ExpandEnvironmentStringsW, WM_SETTINGCHANGE
        ├── validator.rs        # Normalization, duplicate/broken checks, canonical target checks
        ├── inspector.rs        # PATHEXT where lookup, directory peek, cross-dir conflict & noise scanner
        ├── storage.rs          # Portable-first ./data storage, parked.json, backups, snapshots, import/export
        ├── updater.rs          # GitHub Releases API check & atomic PE portable self-updater
        └── models.rs           # Serde IPC data structures
```

---

## Support & Links

- **Developer:** Aozora Kenzu
- **Organization:** AKZ Team
- **Email:** [aozora@botsec.dev](mailto:aozora@botsec.dev)
- **Website:** [https://botsec.dev](https://botsec.dev)
- **Telegram:** [@AozoraKZ](https://t.me/AozoraKZ)
- **Repository:** [aozora-kenzu/Windows-Path-Manager](https://github.com/aozora-kenzu/Windows-Path-Manager)

---

## License

Licensed under the [MIT License](LICENSE) — Copyright © 2026 Aozora Kenzu / AKZ Team.
