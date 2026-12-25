use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const FILENAME_HEADER: &str = "x-tbx-filename";
const DEFAULT_FILE_NAME: &str = "download.bin";
const MAX_DOWNLOAD_BYTES: usize = 256 * 1024 * 1024;
const MAX_FILE_NAME_BYTES: usize = 255;
const MAX_URL_BYTES: usize = 4096;

/// Files saved through `save_download` during this session. `reveal_file` only
/// accepts those paths so compromised web content cannot browse the filesystem.
#[derive(Default)]
pub struct SavedPaths {
    paths: Mutex<HashSet<PathBuf>>,
}

impl SavedPaths {
    fn canonical(path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn record(&self, path: &Path) {
        let mut paths = self.paths.lock().unwrap_or_else(|error| error.into_inner());
        paths.insert(Self::canonical(path));
    }

    fn contains(&self, path: &Path) -> bool {
        let paths = self.paths.lock().unwrap_or_else(|error| error.into_inner());
        paths.contains(&Self::canonical(path))
    }
}

fn decode_component(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
            if let Some(byte) = hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }

    String::from_utf8(out).unwrap_or_else(|_| value.to_string())
}

fn file_extension(name: &str) -> Option<String> {
    let extension = Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())?;
    let extension = extension.trim().to_ascii_lowercase();
    if extension.is_empty() || extension.len() > 5 || !extension.chars().all(|c| c.is_ascii_alphanumeric()) {
        None
    }
    else {
        Some(extension)
    }
}

fn sanitize_file_name(raw: &str) -> Result<String, String> {
    let name = decode_component(raw).trim().to_string();
    if name.is_empty() {
        return Ok(DEFAULT_FILE_NAME.to_string());
    }
    let invalid = name.len() > MAX_FILE_NAME_BYTES
        || name == "."
        || name == ".."
        || name.ends_with('.')
        || name.ends_with(' ')
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'));
    if invalid {
        return Err("refusing unsafe download file name".to_string());
    }
    Ok(name)
}

fn validate_external_url(url: &str) -> Result<(), String> {
    if url.is_empty() || url.len() > MAX_URL_BYTES {
        return Err("invalid URL length".to_string());
    }
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL contains control or whitespace characters".to_string());
    }
    let allowed = if let Some(rest) = url.strip_prefix("https://") {
        !rest.is_empty() && !rest.starts_with('/')
    }
    else if let Some(rest) = url.strip_prefix("mailto:") {
        !rest.is_empty()
    }
    else {
        false
    };
    if !allowed {
        return Err(format!("scheme not allowed: {url}"));
    }
    Ok(())
}

#[tauri::command]
pub async fn save_download(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Option<String>, String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("expected raw body for save_download".to_string());
    };
    if data.len() > MAX_DOWNLOAD_BYTES {
        return Err("download is too large".to_string());
    }
    let data = data.clone();

    let file_name = match request.headers().get(FILENAME_HEADER) {
        Some(value) => {
            let header = value.to_str().map_err(|_| "invalid download file name".to_string())?;
            sanitize_file_name(header)?
        }
        None => DEFAULT_FILE_NAME.to_string(),
    };

    let dialog_app = app.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, String> {
        let mut builder = dialog_app
            .dialog()
            .file()
            .set_title("Save file")
            .set_file_name(file_name.clone());

        if let Some(extension) = file_extension(&file_name) {
            let label = format!("{} (*.{})", extension.to_uppercase(), extension);
            builder = builder.add_filter(label, &[extension.as_str()]);
        }
        let chosen = builder.add_filter("All files", &["*"]).blocking_save_file();

        let Some(chosen) = chosen else { return Ok(None) };
        let Some(path) = chosen.as_path().map(Path::to_path_buf) else {
            return Err("invalid location".to_string());
        };

        std::fs::write(&path, &data).map_err(|error| format!("cannot write file: {error}"))?;
        Ok(Some(path.to_string_lossy().to_string()))
    })
    .await
    .map_err(|error| format!("save interrupted: {error}"))??;

    if let Some(path) = saved.as_deref() {
        app.state::<SavedPaths>().record(Path::new(path));
    }

    Ok(saved)
}

#[tauri::command]
pub fn reveal_file(app: AppHandle, path: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    if !target.is_file() {
        return Err(format!("file not found: {path}"));
    }
    if !app.state::<SavedPaths>().contains(&target) {
        return Err("refusing to reveal a file that was not saved by ToolsBoXApp".to_string());
    }
    let folder = target
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("/"));

    open_folder(&folder)
}

#[cfg(target_os = "windows")]
fn open_folder(folder: &Path) -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("cannot open file manager: {error}"))
}

#[cfg(not(target_os = "windows"))]
fn open_folder(folder: &Path) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "xdg-open not found.".to_string()
            }
            else {
                format!("cannot open file manager: {error}")
            }
        })
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    validate_external_url(&url)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| format!("cannot open URL: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_encoded_names() {
        assert_eq!(decode_component("flout%C3%A9.png"), "flouté.png");
        assert_eq!(decode_component("qr%20code.png"), "qr code.png");
        assert_eq!(decode_component("simple.png"), "simple.png");
    }

    #[test]
    fn detects_simple_extensions() {
        assert_eq!(file_extension("image.PNG").as_deref(), Some("png"));
        assert_eq!(file_extension("archive.tar.gz").as_deref(), Some("gz"));
        assert_eq!(file_extension("no-extension"), None);
        assert_eq!(file_extension("too.longextension"), None);
    }

    #[test]
    fn sanitizes_download_file_names() {
        assert_eq!(sanitize_file_name("photo.png").unwrap(), "photo.png");
        assert_eq!(sanitize_file_name("flout%C3%A9.png").unwrap(), "flouté.png");
        assert_eq!(sanitize_file_name("   ").unwrap(), DEFAULT_FILE_NAME);
        assert!(sanitize_file_name("../secret.txt").is_err());
        assert!(sanitize_file_name("folder/file.txt").is_err());
        assert!(sanitize_file_name("folder\\file.txt").is_err());
        assert!(sanitize_file_name("bad\nname.txt").is_err());
        assert!(sanitize_file_name("name.").is_err());
        assert!(sanitize_file_name(&"a".repeat(MAX_FILE_NAME_BYTES + 1)).is_err());
    }

    #[test]
    fn validates_external_urls() {
        assert!(validate_external_url("https://example.com/page").is_ok());
        assert!(validate_external_url("mailto:security@tbxm.org").is_ok());
        assert!(validate_external_url("http://example.com").is_err());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("https://example.com/a b").is_err());
        assert!(validate_external_url("https://example.com/\nNext").is_err());
        assert!(validate_external_url("https://").is_err());
        assert!(validate_external_url("mailto:").is_err());
        assert!(validate_external_url(&format!("https://example.com/{}", "a".repeat(MAX_URL_BYTES))).is_err());
    }
}
