use std::{io::Write, path::Path};
use tauri::Manager;
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().ok_or("missing parent directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(bytes).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
fn check_key(key: &str) -> Result<(), String> {
    if key.is_empty()
        || key.len() > 64
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err("storage key must use 1..64 ASCII letters, digits, _ or -".into());
    }
    Ok(())
}
#[tauri::command]
pub async fn renju_workspace_storage(
    app: tauri::AppHandle,
    operation: String,
    key: String,
    text: Option<String>,
    previous: bool,
) -> Result<Option<String>, String> {
    check_key(&key)?;
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("sdk-workspaces");
    tauri::async_runtime::spawn_blocking(move || {
        storage(&dir, &operation, &key, text.as_deref(), previous)
    })
    .await
    .map_err(|e| e.to_string())?
}
fn storage(
    dir: &Path,
    operation: &str,
    key: &str,
    text: Option<&str>,
    previous: bool,
) -> Result<Option<String>, String> {
    check_key(key)?;
    let current = dir.join(format!("{key}.json"));
    let backup = dir.join(format!("{key}.previous.json"));
    match operation {
        "read" => {
            let path = if previous { backup } else { current };
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > 64 * 1024 * 1024) {
                return Err("workspace too large".into());
            }
            match std::fs::read_to_string(path) {
                Ok(s) if s.len() <= 64 * 1024 * 1024 => Ok(Some(s)),
                Ok(_) => Err("workspace too large".into()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        }
        "write" => {
            let text = text.ok_or("text required")?;
            if text.len() > 64 * 1024 * 1024 {
                return Err("workspace too large".into());
            }
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            if current.exists() {
                if std::fs::metadata(&current)
                    .map_err(|e| e.to_string())?
                    .len()
                    > 64 * 1024 * 1024
                {
                    return Err("previous workspace too large".into());
                }
                let old = std::fs::read(&current).map_err(|e| e.to_string())?;
                atomic_write(&backup, &old)?;
            }
            atomic_write(&current, text.as_bytes())?;
            Ok(None)
        }
        "remove" => {
            for path in [current, backup] {
                if let Err(e) = std::fs::remove_file(path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(e.to_string());
                }
            }
            Ok(None)
        }
        _ => Err("unknown storage operation".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_backup_and_failure() {
        let dir = tempfile::tempdir().unwrap();
        storage(dir.path(), "write", "test", Some("one"), false).unwrap();
        storage(dir.path(), "write", "test", Some("two"), false).unwrap();
        assert_eq!(
            storage(dir.path(), "read", "test", None, true)
                .unwrap()
                .as_deref(),
            Some("one")
        );
        assert_eq!(
            storage(dir.path(), "read", "test", None, false)
                .unwrap()
                .as_deref(),
            Some("two")
        );
        assert!(storage(dir.path(), "write", "../bad", Some("x"), false).is_err());
        assert!(atomic_write(&dir.path().join("missing/data"), b"bad").is_err());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("test.json")).unwrap(),
            "two"
        );
        storage(dir.path(), "remove", "test", None, false).unwrap();
    }
}
