use std::path::PathBuf;
use std::time::Duration;

use crate::inspector;
use crate::models::{
    AppInfo, AppSettings, ApplyRequest, ApplyResult, BackupRecord, DirectoryPeek, ImportPayload,
    NamedSnapshot, ParkedEntry, PathStateSnapshot, RegValueKind, UpdateCheckResult,
    ValidationResult, WhereMatch,
};
use crate::registry;
use crate::storage::StorageManager;
use crate::updater;
use crate::validator;

fn build_snapshot(storage: &StorageManager) -> Result<PathStateSnapshot, String> {
    let (user_raw, user_reg_type) = registry::read_user_path()?;
    let system_raw = registry::read_system_path().unwrap_or_default();

    let mut parked = storage.load_parked();
    storage.reconcile_parked(&mut parked, &user_raw);

    let settings = storage.load_settings();
    let (user_entries, parked_infos, system_entries, raw_char_length, conflicts) =
        validator::validate_entries(&user_raw, &parked, &system_raw);

    Ok(PathStateSnapshot {
        user_entries,
        parked_entries: parked,
        parked_infos,
        system_entries,
        conflicts,
        user_reg_type,
        raw_char_length,
        storage_dir: storage.base_dir.to_string_lossy().to_string(),
        storage_mode: storage.mode,
        settings,
    })
}

/// Commit Registry PATH and parked.json atomically; roll back Registry if saving parked.json fails.
fn commit_registry_and_parked<W, S, R>(
    backup_id: &str,
    write_registry: W,
    save_parked: S,
    restore_registry: R,
) -> Result<RegValueKind, String>
where
    W: FnOnce() -> Result<RegValueKind, String>,
    S: FnOnce() -> Result<(), String>,
    R: FnOnce() -> Result<(), String>,
{
    let reg_type_written = write_registry()?;
    if let Err(save_err) = save_parked() {
        return match restore_registry() {
            Ok(()) => Err(format!(
                "Failed to save parked entries ({}). User PATH in Registry was rolled back to its previous state.",
                save_err
            )),
            Err(rollback_err) => Err(format!(
                "Failed to save parked entries ({}) and Registry rollback also failed ({}). Auto-backup saved as {}.",
                save_err, rollback_err, backup_id
            )),
        };
    }
    Ok(reg_type_written)
}

#[tauri::command]
pub async fn load_state() -> Result<PathStateSnapshot, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let storage = StorageManager::resolve()?;
        build_snapshot(&storage)
    })
    .await
    .map_err(|e| format!("Background task error: {}", e))?
}

#[tauri::command]
pub async fn validate_draft(
    active_paths: Vec<String>,
    parked_entries: Vec<ParkedEntry>,
    system_paths: Vec<String>,
) -> Result<ValidationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (user_entries, parked_infos, system_entries, raw_char_length, conflicts) =
            validator::validate_entries(&active_paths, &parked_entries, &system_paths);
        ValidationResult {
            user_entries,
            parked_infos,
            system_entries,
            conflicts,
            raw_char_length,
        }
    })
    .await
    .map_err(|e| format!("Background task error: {}", e))
}

#[tauri::command]
pub async fn apply_changes(request: ApplyRequest) -> Result<ApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let storage = StorageManager::resolve()?;
        let (current_user_raw, current_reg_type) = registry::read_user_path()?;
        let current_parked = storage.load_parked();
        let settings = storage.load_settings();

        let reason = request
            .reason
            .unwrap_or_else(|| "Before Apply changes".to_string());
        let backup = storage.create_auto_backup(
            &reason,
            current_reg_type,
            &current_user_raw,
            &current_parked,
        )?;

        let reg_type_written = commit_registry_and_parked(
            &backup.id,
            || registry::write_user_path(&request.active_paths, settings.prefer_expand_sz),
            || storage.save_parked(&request.parked_entries),
            || registry::restore_user_path(&current_user_raw, current_reg_type),
        )?;

        let broadcast_ok = registry::broadcast_env_change();
        let snapshot = build_snapshot(&storage)?;

        Ok(ApplyResult {
            backup_id: backup.id,
            broadcast_ok,
            reg_type_written,
            snapshot,
        })
    })
    .await
    .map_err(|e| format!("Background task error: {}", e))?
}

#[tauri::command]
pub fn inspect_where(
    command: String,
    draft_active_user: Vec<String>,
    system_paths: Vec<String>,
) -> Vec<WhereMatch> {
    inspector::inspect_where(&command, &draft_active_user, &system_paths)
}

#[tauri::command]
pub fn peek_directory(path: String) -> DirectoryPeek {
    inspector::peek_directory(&path)
}

#[tauri::command]
pub fn open_in_explorer(path: String) -> Result<(), String> {
    inspector::open_in_explorer(&path)
}

#[tauri::command]
pub fn open_storage_folder() -> Result<(), String> {
    let storage = StorageManager::resolve()?;
    inspector::open_in_explorer(&storage.base_dir.to_string_lossy())
}

#[tauri::command]
pub fn list_backups() -> Result<Vec<BackupRecord>, String> {
    let storage = StorageManager::resolve()?;
    storage.list_backups()
}

#[tauri::command]
pub fn delete_backup(id: String) -> Result<(), String> {
    let storage = StorageManager::resolve()?;
    storage.delete_backup(&id)
}

#[tauri::command]
pub fn list_snapshots() -> Result<Vec<NamedSnapshot>, String> {
    let storage = StorageManager::resolve()?;
    storage.list_snapshots()
}

#[tauri::command]
pub fn save_snapshot(
    name: String,
    description: String,
    active_paths: Vec<String>,
    parked_entries: Vec<ParkedEntry>,
) -> Result<NamedSnapshot, String> {
    let storage = StorageManager::resolve()?;
    storage.save_snapshot(&name, &description, &active_paths, &parked_entries)
}

#[tauri::command]
pub fn rename_snapshot(
    id: String,
    name: String,
    description: String,
) -> Result<NamedSnapshot, String> {
    let storage = StorageManager::resolve()?;
    storage.rename_snapshot(&id, &name, &description)
}

#[tauri::command]
pub fn delete_snapshot(id: String) -> Result<(), String> {
    let storage = StorageManager::resolve()?;
    storage.delete_snapshot(&id)
}

#[tauri::command]
pub fn export_paths(
    file_path: String,
    format: String,
    active_paths: Vec<String>,
    parked_entries: Vec<ParkedEntry>,
) -> Result<(), String> {
    StorageManager::export_to_file(
        &PathBuf::from(file_path),
        &format,
        &active_paths,
        &parked_entries,
    )
}

#[tauri::command]
pub fn import_paths(file_path: String) -> Result<ImportPayload, String> {
    StorageManager::import_from_file(&PathBuf::from(file_path))
}

#[tauri::command]
pub fn save_settings(settings: AppSettings) -> Result<(), String> {
    let storage = StorageManager::resolve()?;
    storage.save_settings(&settings)
}

#[tauri::command]
pub fn get_app_info() -> Result<AppInfo, String> {
    let storage = StorageManager::resolve()?;
    Ok(updater::build_app_info(&storage))
}

#[tauri::command]
pub async fn check_app_update() -> Result<UpdateCheckResult, String> {
    updater::check_app_update().await
}

#[tauri::command]
pub async fn download_and_apply_update(
    app: tauri::AppHandle,
    download_url: String,
    sha256_url: Option<String>,
    expected_size: Option<u64>,
) -> Result<(), String> {
    let exe_path =
        updater::download_and_replace_exe(&download_url, sha256_url.as_deref(), expected_size)
            .await?;

    let launch_exe = exe_path.clone();
    let launch_check = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let mut child = match std::process::Command::new(&launch_exe).spawn() {
            Ok(child) => child,
            Err(spawn_err) => {
                return match updater::rollback_portable_binary(&launch_exe) {
                    Ok(()) => Err(format!(
                        "Failed to relaunch updated binary ({}). Rolled back to previous executable.",
                        spawn_err
                    )),
                    Err(rb_err) => Err(format!(
                        "Failed to relaunch updated binary ({}) and rollback failed ({}).",
                        spawn_err, rb_err
                    )),
                };
            }
        };

        // Brief health check: if the replacement binary exits immediately with an error, roll back.
        std::thread::sleep(Duration::from_millis(500));
        if let Ok(Some(status)) = child.try_wait() {
            if !status.success() {
                return match updater::rollback_portable_binary(&launch_exe) {
                    Ok(()) => Err(format!(
                        "Updated binary exited immediately with status {}. Rolled back to previous executable.",
                        status
                    )),
                    Err(rb_err) => Err(format!(
                        "Updated binary exited immediately with status {} and rollback failed ({}).",
                        status, rb_err
                    )),
                };
            }
        }

        Ok(())
    })
    .await
    .map_err(|e| format!("Background launch check error: {}", e))?;

    launch_check?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    updater::open_external_url(&url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn commit_rolls_back_registry_when_save_parked_fails() {
        let rolled_back = Cell::new(false);
        let result = commit_registry_and_parked(
            "backup_test",
            || Ok(RegValueKind::ExpandSz),
            || Err("disk full".to_string()),
            || {
                rolled_back.set(true);
                Ok(())
            },
        );
        assert!(result.is_err());
        assert!(rolled_back.get());
        assert!(result.unwrap_err().contains("rolled back"));
    }

    #[test]
    fn commit_reports_backup_id_when_both_save_and_rollback_fail() {
        let result = commit_registry_and_parked(
            "backup_999",
            || Ok(RegValueKind::ExpandSz),
            || Err("disk full".to_string()),
            || Err("access denied".to_string()),
        );
        let err = result.unwrap_err();
        assert!(err.contains("disk full"));
        assert!(err.contains("access denied"));
        assert!(err.contains("backup_999"));
    }

    #[test]
    fn commit_succeeds_without_rollback_when_both_steps_pass() {
        let rolled_back = Cell::new(false);
        let result = commit_registry_and_parked(
            "backup_ok",
            || Ok(RegValueKind::Sz),
            || Ok(()),
            || {
                rolled_back.set(true);
                Ok(())
            },
        );
        assert_eq!(result.unwrap(), RegValueKind::Sz);
        assert!(!rolled_back.get());
    }
}
