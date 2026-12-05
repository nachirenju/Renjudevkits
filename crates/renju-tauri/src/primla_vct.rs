use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use tauri::Manager;

fn engine_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .resource_dir()
        .map(|dir| dir.join("primla-vct.exe"))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn renju_vct_available(app: tauri::AppHandle) -> bool {
    engine_path(&app).is_ok_and(|path| path.is_file())
}

#[tauri::command]
pub async fn renju_find_vct(
    app: tauri::AppHandle,
    cells: Vec<u8>,
    side: String,
    time_ms: u32,
) -> Result<String, String> {
    if cells.len() != 225 || cells.iter().any(|&cell| cell > 2) {
        return Err("盤面データが不正です".into());
    }
    if !matches!(side.as_str(), "Black" | "White") || !(100..=30_000).contains(&time_ms) {
        return Err("手番または探索時間が不正です".into());
    }
    let path = engine_path(&app)?;
    if !path.is_file() {
        return Err("Primla探索エンジンが見つかりません".into());
    }
    tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let mut command = Command::new(path);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        // 盤面は数値配列、side は上で列挙値を確認済み。
        let request = format!(r#"{{"cells":{cells:?},"side":"{side}","timeMs":{time_ms}}}"#);
        let written = child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(request.as_bytes());
        let output = child
            .wait_with_output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(format!(
                "Primla探索エラー ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        written.map_err(|error| error.to_string())?;
        String::from_utf8(output.stdout).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}
