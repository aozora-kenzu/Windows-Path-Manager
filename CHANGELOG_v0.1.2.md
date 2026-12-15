# WindowsPathManager v0.1.2 (2026-12-15)

Transactional PATH apply, fresh draft clean guard, and hardened self-updater.

## Fixed
- Made `apply_changes` transactional by rolling back `HKCU\Environment\Path` (including original Registry type or missing-value deletion) whenever saving `parked.json` fails, and writing `parked.json` atomically via temp file + rename.
- Bound debounced draft validation results to the exact draft snapshot key (`isValidationFresh`) and disabled the **Clean** button until fresh validation arrives, preventing stale index-based deletions after edits or insertions.
- Hardened the portable self-updater with full Windows PE structure validation (`PE\0\0`, target architecture, executable flags, Optional Header, section bounds), binary identity markers, repository-scoped HTTPS download and redirect allowlisting, optional `.sha256` checksum verification, and automatic `.old` rollback when relaunch fails or exits immediately.

## Changed
- Separated `Developer` (`Aozora Kenzu`) and `Organization` (`AKZ Team`) fields in the About modal and backend `AppInfo` metadata.
- Added automated build/publish scripts (`build.bat`, `scripts/publish.ps1`) and GitHub Actions CI & Release workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml`).
