use std::path::Path;
use std::process::Command;

use super::ui::Ui;
use super::{
    download_file, fetch_url, finish_error, is_newer, parse_latest_release_for,
    release_version_or_tag, run_capture, verify_download, API_URL,
};

const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\ToolsBoXApp";
const INSTALLER_EXTENSION: &str = ".exe";
const SILENT_FLAG: &str = "/S";

fn parse_reg_value(output: &str, name: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let rest = line.trim().strip_prefix(name)?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let (kind, value) = rest.trim_start().split_once(char::is_whitespace)?;
        if !kind.starts_with("REG_") {
            return None;
        }
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_string())
    })
}

fn registry_value(name: &str) -> Result<String, String> {
    let output = Command::new("reg")
        .args(["query", UNINSTALL_KEY, "/v", name])
        .output()
        .map_err(|error| format!("cannot run reg: {error}"))?;
    if !output.status.success() {
        return Err("ToolsBoXApp does not seem to be installed for this user.".to_string());
    }
    parse_reg_value(&String::from_utf8_lossy(&output.stdout), name)
        .ok_or_else(|| format!("cannot read {name} from the uninstall entry."))
}

fn installed_version() -> Result<String, String> {
    registry_value("DisplayVersion")
}

fn uninstaller() -> Result<String, String> {
    let raw = registry_value("UninstallString")?;
    Ok(raw.trim().trim_matches('"').to_string())
}

fn sha256_of(path: &Path) -> Result<String, String> {
    let arg = path.to_string_lossy().to_string();
    let output = run_capture("certutil", &["-hashfile", &arg, "SHA256"])?;
    output
        .lines()
        .map(|line| line.replace(' ', ""))
        .find(|line| line.len() == 64 && line.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| "could not read the SHA-256 digest of the download.".to_string())
}

fn run_after_exit(program: &Path, args: &str) -> Result<(), String> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let line = format!("/C ping -n 3 127.0.0.1 >NUL & \"{}\" {args}", program.display());
    let mut command = Command::new("cmd");
    #[cfg(windows)]
    command.raw_arg(line);
    #[cfg(not(windows))]
    command.arg(line);
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("cannot start the installer: {error}"))
}

fn fetch_latest(prog: &str, op: &str) -> Result<(String, String, String), String> {
    let doc = fetch_url(API_URL).map_err(|error| format!("{prog} {op}: {error}"))?;
    let (tag, url) = parse_latest_release_for(&doc, INSTALLER_EXTENSION)
        .map_err(|error| format!("{prog} {op}: {error}"))?;
    Ok((doc, tag, url))
}

fn install(ui: &Ui, op: &str, doc: &str, tag: &str, url: &str) -> Result<(), String> {
    let file_name = url.rsplit('/').next().unwrap_or("toolsboxapp-setup.exe");
    let dest = std::env::temp_dir().join(format!("tbxa-{op}-{}-{file_name}", std::process::id()));

    let downloaded = ui.spinner(&format!("Downloading {file_name}"), || {
        download_file(url, &dest)
    });
    if let Err(error) = downloaded {
        let _ = std::fs::remove_file(&dest);
        return Err(error);
    }

    let verified = ui.spinner("Verifying SHA-256 checksum", || {
        verify_download(doc, &dest, file_name, tag, op, sha256_of)
    });
    if let Err(error) = verified {
        let _ = std::fs::remove_file(&dest);
        return Err(error);
    }

    // The installer runs once this process exits, so the downloaded file must
    // stay in place until then.
    ui.spinner("Installing with the Windows installer", || {
        run_after_exit(&dest, SILENT_FLAG)
    })
}

pub fn version(prog: &str) -> i32 {
    match installed_version() {
        Ok(version) => {
            println!("{prog} (ToolsBoXApp {version})");
            0
        }
        Err(error) => {
            eprintln!("{prog}: {error}");
            1
        }
    }
}

pub fn update(prog: &str) -> i32 {
    let ui = Ui::new("Upgrade");
    ui.step("Using method: GitHub Direct Download");

    let current = match installed_version() {
        Ok(version) => version,
        Err(error) => {
            return finish_error(&ui, "Upgrade failed", &format!("{prog} update: {error}"));
        }
    };

    let (doc, tag, url) = match fetch_latest(prog, "update") {
        Ok(triple) => triple,
        Err(error) => return finish_error(&ui, "Upgrade failed", &error),
    };

    let latest = release_version_or_tag(&tag, &url);
    if !is_newer(&latest, &current) {
        ui.warn(&format!(
            "ToolsBoXApp upgrade skipped: {current} is already installed"
        ));
        ui.outro("Done");
        return 0;
    }
    ui.step(&format!("From {current} → {latest}"));

    if let Err(error) = install(&ui, "update", &doc, &tag, &url) {
        return finish_error(&ui, "Upgrade failed", &format!("{prog} update: {error}"));
    }

    ui.success("Upgrade complete");
    ui.outro("Done");
    0
}

pub fn reinstall(prog: &str) -> i32 {
    let ui = Ui::new("Reinstall");
    ui.step("Using method: GitHub Direct Download");

    if let Err(error) = installed_version() {
        return finish_error(
            &ui,
            "Reinstall failed",
            &format!("{prog} reinstall: {error}"),
        );
    }

    let (doc, tag, url) = match fetch_latest(prog, "reinstall") {
        Ok(triple) => triple,
        Err(error) => return finish_error(&ui, "Reinstall failed", &error),
    };

    let latest = release_version_or_tag(&tag, &url);
    ui.step(&format!("Reinstalling version {latest}"));

    if let Err(error) = install(&ui, "reinstall", &doc, &tag, &url) {
        return finish_error(&ui, "Reinstall failed", &format!("{prog} reinstall: {error}"));
    }

    ui.success("Reinstall complete");
    ui.outro("Done");
    0
}

pub fn uninstall(prog: &str) -> i32 {
    let ui = Ui::new("Uninstall");

    let command = match uninstaller() {
        Ok(command) => command,
        Err(error) => {
            return finish_error(
                &ui,
                "Uninstall failed",
                &format!("{prog} uninstall: {error}"),
            );
        }
    };

    ui.step("Using method: Windows uninstaller");

    let removed = ui.spinner("Running the uninstaller", || {
        run_after_exit(Path::new(&command), SILENT_FLAG)
    });
    if let Err(error) = removed {
        return finish_error(&ui, "Uninstall failed", &format!("{prog} uninstall: {error}"));
    }

    ui.success("Uninstall complete");
    ui.outro("Done");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_registry_values() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\toolsboxapp\r\n    DisplayVersion    REG_SZ    2026.11.14\r\n\r\n";
        assert_eq!(parse_reg_value(output, "DisplayVersion").as_deref(), Some("2026.11.14"));
        assert_eq!(parse_reg_value(output, "UninstallString"), None);
        assert_eq!(parse_reg_value(output, "DisplayVers"), None);
    }

    #[test]
    fn keeps_spaces_in_registry_paths() {
        let output = "    UninstallString    REG_EXPAND_SZ    \"C:\\Users\\Jo Doe\\AppData\\Local\\toolsboxapp\\uninstall.exe\"\n";
        assert_eq!(
            parse_reg_value(output, "UninstallString").as_deref(),
            Some("\"C:\\Users\\Jo Doe\\AppData\\Local\\toolsboxapp\\uninstall.exe\"")
        );
    }
}
