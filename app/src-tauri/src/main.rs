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
                .initialization_script(shim::SHIM_JS)
                .on_navigation(is_allowed_navigation)
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);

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

/// Only allow navigations inside the bundled application. External links go
/// through the `open_external` command and downloads through `save_download`.
fn is_allowed_navigation(url: &tauri::Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "http" | "https" => url.host_str() == Some("tauri.localhost"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> tauri::Url {
        tauri::Url::parse(value).unwrap()
    }

    #[test]
    fn allows_only_bundled_app_navigation() {
        assert!(is_allowed_navigation(&url("tauri://localhost/index.html")));
        assert!(is_allowed_navigation(&url("http://tauri.localhost/tools/note/note.html")));
        assert!(is_allowed_navigation(&url("https://tauri.localhost/tools/blur/blur.html")));
        assert!(!is_allowed_navigation(&url("https://example.com/")));
        assert!(!is_allowed_navigation(&url("http://example.com/")));
        assert!(!is_allowed_navigation(&url("file:///etc/passwd")));
        assert!(!is_allowed_navigation(&url("javascript:alert(1)")));
        assert!(!is_allowed_navigation(&url("https://tauri.localhost.evil.example/")));
        assert!(!is_allowed_navigation(&url("tauri://evil.example/index.html")));
    }
}
