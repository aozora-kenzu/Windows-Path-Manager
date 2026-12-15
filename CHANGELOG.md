# Changelog

All notable changes to **WindowsPathManager** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] - 2026-12-15

Transactional PATH apply, fresh draft clean guard, and hardened self-updater.

### Fixed
- Made `apply_changes` transactional by rolling back `HKCU\Environment\Path` (including original Registry type or missing-value deletion) whenever saving `parked.json` fails, and writing `parked.json` atomically via temp file + rename.
- Bound debounced draft validation results to the exact draft snapshot key (`isValidationFresh`) and disabled the **Clean** button until fresh validation arrives, preventing stale index-based deletions after edits or insertions.
- Hardened the portable self-updater with full Windows PE structure validation (`PE\0\0`, target architecture, executable flags, Optional Header, section bounds), binary identity markers, repository-scoped HTTPS download and redirect allowlisting, optional `.sha256` checksum verification, and automatic `.old` rollback when relaunch fails or exits immediately.

### Changed
- Separated `Developer` (`Aozora Kenzu`) and `Organization` (`AKZ Team`) fields in the About modal and backend `AppInfo` metadata.
- Added automated build/publish scripts (`build.bat`, `scripts/publish.ps1`) and GitHub Actions CI & Release workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml`).

## [0.1.1] - 2026-12-14

Portable Windows User PATH manager with conflict detection and self-updater.

### Added
- Full User `PATH` (`HKCU\Environment\Path`) CRUD with Draft & Apply diff review, Undo/Redo, `%VAR%` (`REG_EXPAND_SZ`) preservation, and `WM_SETTINGCHANGE` broadcast.
- Read-only System `PATH` viewer, cross-directory `PATHEXT` conflict detector, `where` precedence inspector, temporary parking, named snapshots, auto-backups, and JSON/TXT import/export.
- Portable-first `./data` storage with `%LOCALAPPDATA%` fallback and built-in GitHub Releases self-updater.
