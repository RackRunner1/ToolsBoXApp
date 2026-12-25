#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod download;
mod shim;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(download::SavedPaths::default())
        .invoke_handler(tauri::generate_handler![
            download::save_download,
            download::reveal_file,
            download::open_external
        ])
        .setup(|app| {
            #[cfg_attr(not(target_os = "windows"), allow(unused_mut))]
            let mut window_config = app
                .handle()
                .config()
                .app
                .windows
                .first()
                .cloned()
                .ok_or("no window declared in app.windows (tauri.conf.json)")?;

            // On Windows the app always opens maximized.
            #[cfg(target_os = "windows")]
            {
                window_config.maximized = true;
            }

            let mut builder = tauri::WebviewWindowBuilder::from_config(app.handle(), &window_config)?
                .initialization_script(shim::SHIM_JS);

            if is_appimage() {
                builder = builder.initialization_script(shim::APPIMAGE_FIX_JS);
            }

            builder.build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running ToolsBoXApp");
}

fn is_appimage() -> bool {
    cfg!(target_os = "linux")
        && (std::env::var_os("APPIMAGE").is_some() || std::env::var_os("APPDIR").is_some())
}
