fn main() {
    tauri::Builder::default()
        .plugin(renju_tauri::dialog::init())
        .plugin(renju_tauri::clipboard::init())
        .manage(renju_tauri::SessionStore::default())
        .invoke_handler(tauri::generate_handler![
            renju_tauri::renju_command,
            renju_tauri::renju_close_session,
            renju_tauri::renju_analyze,
            renju_tauri::renju_cancel_analysis,
            renju_tauri::renju_save_board_image,
            renju_tauri::renju_copy_board_image,
            renju_tauri::renju_vct_available,
            renju_tauri::renju_find_vct,
            renju_tauri::renju_workspace_storage
        ])
        .run(tauri::generate_context!())
        .expect("Tauri demo failed");
}
