//! OS-specific output only; rendering remains in the shared React board.
use tauri::Manager;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

fn validate_png(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > 8 * 1024 * 1024
        || bytes.len() < 24
        || &bytes[..8] != b"\x89PNG\r\n\x1a\n"
        || &bytes[12..16] != b"IHDR"
    {
        return Err("invalid/oversized PNG".into());
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err("image dimensions must be 1..4096".into());
    }
    Ok(())
}
fn validate_image(bytes: &[u8], format: &str) -> Result<(), String> {
    if format == "png" {
        validate_png(bytes)?;
        tauri::image::Image::from_bytes(bytes).map_err(|e| e.to_string())?;
    } else if format == "svg" {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        if bytes.len() > 8 * 1024 * 1024 || !text.trim_start().starts_with("<svg") {
            return Err("invalid/oversized SVG".into());
        }
    } else {
        return Err("unsupported image format".into());
    }
    Ok(())
}
fn validate_name(name: &str, format: &str) -> Result<(), String> {
    if name.len() > 128
        || name.contains(['/', '\\', ':'])
        || name.chars().any(char::is_control)
        || !name.ends_with(&format!(".{format}"))
    {
        return Err("invalid image filename".into());
    }
    Ok(())
}
/// The OS dialog owns path selection and overwrite confirmation. No arbitrary path IPC.
#[tauri::command]
pub async fn renju_save_board_image(
    app: tauri::AppHandle,
    bytes: Vec<u8>,
    format: String,
    filename: String,
) -> Result<String, String> {
    validate_name(&filename, &format)?;
    validate_image(&bytes, &format)?;
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app
            .dialog()
            .file()
            .set_file_name(&filename)
            .add_filter("Board image", &[&format]);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let dialog = if let Some(window) = app.get_webview_window("main") {
            dialog.set_parent(&window)
        } else {
            dialog
        };
        let Some(file) = dialog.blocking_save_file() else {
            return Ok("cancelled".into());
        };
        let mut path = file.into_path().map_err(|e| e.to_string())?;
        if path.extension().is_none() {
            path.set_extension(&format);
        }
        if path.extension().and_then(|s| s.to_str()) != Some(&format) {
            return Err("filename extension does not match image format".into());
        }
        crate::documents::atomic_write(&path, &bytes)?;
        Ok("saved".into())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn renju_copy_board_image(app: tauri::AppHandle, bytes: Vec<u8>) -> Result<(), String> {
    validate_png(&bytes)?;
    let image = tauri::image::Image::from_bytes(&bytes).map_err(|e| e.to_string())?;
    app.clipboard()
        .write_image(&image)
        .map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_validation() {
        assert!(validate_name("../a.png", "png").is_err());
        assert!(validate_name("board.png", "png").is_ok());
        assert!(validate_png(b"not PNG").is_err());
        assert!(validate_image(b"<svg/>", "svg").is_ok());
        assert!(validate_image(b"<svg/>", "jpeg").is_err());
    }
}
