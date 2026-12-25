
mod ui;
mod win;

use std::process::Command;

use ui::Ui;

const API_URL: &str = "https://api.github.com/repos/RackRunner1/ToolsBoXApp/releases/latest";

fn finish_error(ui: &Ui, outro: &str, message: &str) -> i32 {
    ui.error(message);
    ui.outro(outro);
    1
}

fn require_sudo(ui: &Ui) -> Result<(), String> {
    if is_root() {
        return Ok(());
    }
    ui.password("Sudo Password", sudo_auth)
}

fn main() {
    let prog = prog_name();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_version = matches!(
        args.first().map(String::as_str),
        Some("-v") | Some("-V") | Some("--version")
    );
    let mut unknown_command = false;
    let code = match args.first().map(String::as_str) {
        Some("update") => cmd_update(&prog),
        Some("reinstall") => cmd_reinstall(&prog),
        Some("uninstall") => cmd_uninstall(&prog),
        Some("-h") | Some("--help") | None => {
            print_help(&prog);
            0
        }
        Some("-v") | Some("-V") | Some("--version") => cmd_version(&prog),
        Some(other) => {
            eprintln!("{prog}: unknown command '{other}'. See '{prog} --help'.");
            unknown_command = true;
            2
        }
    };
    if !is_version && !unknown_command {
        println!();
    }
    std::process::exit(code);
}

fn prog_name() -> String {
    let argv0 = std::env::args().next().unwrap_or_default();
    let base = argv0.rsplit(['/', '\\']).next().unwrap_or(&argv0);
    let base = base.strip_suffix(".exe").unwrap_or(base);
    if base == "tbxm" {
        "tbxm".to_string()
    } else {
        "tbxa".to_string()
    }
}

fn print_help(prog: &str) {
    println!("{prog} - terminal companion for ToolsBoXApp");
    println!();
    println!("Usage: {prog} <command>");
    println!();
    println!("Commands:");
    println!("  update         Download the latest .rpm/.deb/.pkg.tar.zst from GitHub releases");
    println!("                 and reinstall the app when it is newer");
    println!("  reinstall      Force-reinstall the latest release");
    println!("  uninstall      Remove the ToolsBoXApp package");
    println!("  -v, --version  Print the installed version");
    println!("  -h, --help     Print this help");
    println!();
    println!("Alias: tbxa and tbxm are interchangeable.");
}

fn run_capture(program: &str, args: &[&str]) -> Result<String, String> {
    run_capture_env(program, args, &[])
}

fn run_capture_env(program: &str, args: &[&str], envs: &[(&str, &str)]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .envs(envs.iter().copied())
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                format!("'{program}' not found. Is it installed?")
            }
            else {
                format!("cannot run '{program}': {error}")
            }
        })?;
    if !output.status.success() {
        let tail = String::from_utf8_lossy(&output.stderr);
        let tail = tail.lines().last().unwrap_or("unknown error");
        return Err(format!("'{program}' failed: {tail}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn is_root() -> bool {
    run_capture("id", &["-u"]).map(|out| out == "0").unwrap_or(false)
}

fn has_tool(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PkgKind {
    Rpm,
    Deb,
    Pacman,
}

impl PkgKind {
    fn extension(self) -> &'static str {
        match self {
            PkgKind::Rpm => ".rpm",
            PkgKind::Deb => ".deb",
            PkgKind::Pacman => ".pkg.tar.zst",
        }
    }
}

fn installed_package_name_rpm() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|error| format!("cannot locate executable: {error}"))?;
    let name = run_capture(
        "rpm",
        &[
            "-qf",
            "--queryformat",
            "%{NAME}",
            &exe.to_string_lossy(),
        ],
    )
    .map_err(|_| {
        "tbxa does not seem to be installed through an RPM package.".to_string()
    })?;
    if name.is_empty() {
        return Err("could not determine the installed package name.".to_string());
    }
    Ok(name)
}

fn parse_dpkg_search_owner(output: &str) -> Option<String> {
    let first = output.lines().next()?.trim();
    let colon = first.find(':')?;
    let name = first[..colon].trim();
    let name = name.split(',').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn installed_package_name_deb() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|error| format!("cannot locate executable: {error}"))?;
    let output = run_capture("dpkg-query", &["--search", &exe.to_string_lossy()]).map_err(|_| {
        "tbxa does not seem to be installed through a DEB package.".to_string()
    })?;
    parse_dpkg_search_owner(&output)
        .ok_or_else(|| "could not determine the installed package name.".to_string())
}

fn parse_pacman_query_owner(output: &str) -> Option<String> {
    let line = output.lines().next()?.trim();
    let marker = "is owned by";
    let pos = line.find(marker)?;
    let rest = line[pos + marker.len()..].trim();
    let name = rest.split_whitespace().next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn installed_package_name_pacman() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|error| format!("cannot locate executable: {error}"))?;
    let output = run_capture_env("pacman", &["-Qo", &exe.to_string_lossy()], &[("LC_ALL", "C")]).map_err(|_| {
        "tbxa does not seem to be installed through a pacman package.".to_string()
    })?;
    parse_pacman_query_owner(&output)
        .ok_or_else(|| "could not determine the installed package name.".to_string())
}

fn installed_package() -> Result<(String, PkgKind), String> {
    if let Ok(name) = installed_package_name_rpm() {
        return Ok((name, PkgKind::Rpm));
    }
    if let Ok(name) = installed_package_name_deb() {
        return Ok((name, PkgKind::Deb));
    }
    if let Ok(name) = installed_package_name_pacman() {
        return Ok((name, PkgKind::Pacman));
    }
    Err("tbxa does not seem to be installed through an RPM, DEB or pacman package.".to_string())
}

fn strip_release_suffix(version: &str) -> &str {
    match version.find('-') {
        Some(index) => &version[..index],
        None => version,
    }
}

fn release_version(url: &str) -> Option<String> {
    let file_name = url.rsplit('/').next()?;
    let part = file_name
        .split(|c: char| c == '-' || c == '_')
        .find(|part| part.starts_with(|c: char| c.is_ascii_digit()))?;
    let version = part
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect::<String>();
    let version = version.trim_end_matches('.');
    (!version.is_empty()).then(|| version.to_string())
}

fn version_tuple(version: &str) -> Vec<u64> {
    let s = version.trim().trim_start_matches(['v', 'V']);

    if s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()) {
        let compact: u64 = s.parse().unwrap_or(0);
        return vec![compact / 10_000, (compact / 100) % 100, compact % 100];
    }

    s.split(|c: char| c == '.' || c == '-' || c == '_' || c == '+' || c.is_whitespace())
        .filter(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let candidate = version_tuple(candidate);
    let current = version_tuple(current);

    for index in 0..candidate.len().max(current.len()) {
        let left = candidate.get(index).copied().unwrap_or(0);
        let right = current.get(index).copied().unwrap_or(0);
        match left.cmp(&right) {
            std::cmp::Ordering::Greater => return true,
            std::cmp::Ordering::Less => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    false
}

fn installed_version(package: &str, kind: PkgKind) -> Result<String, String> {
    match kind {
        PkgKind::Rpm => run_capture("rpm", &["-q", "--queryformat", "%{VERSION}", package]),
        PkgKind::Deb => {
            let full =
                run_capture("dpkg-query", &["--show", "--showformat=${Version}", package])?;
            let upstream = strip_release_suffix(full.trim()).to_string();
            if upstream.is_empty() {
                return Err("could not determine the installed package version.".to_string());
            }
            Ok(upstream)
        }
        PkgKind::Pacman => {
            let out = run_capture("pacman", &["-Q", package])?;
            let full = out.split_whitespace().nth(1).unwrap_or("").trim();
            let upstream = strip_release_suffix(full).to_string();
            if upstream.is_empty() {
                return Err("could not determine the installed package version.".to_string());
            }
            Ok(upstream)
        }
    }
}

fn decode_json_string(chars: &[u8], mut index: usize) -> Option<(String, usize)> {
    let mut out = String::new();
    while index < chars.len() {
        match chars[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                if index >= chars.len() {
                    return None;
                }
                match chars[index] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if index + 4 >= chars.len() {
                            return None;
                        }
                        let hex = std::str::from_utf8(&chars[index + 1..index + 5]).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 4;
                    }
                    _ => return None,
                }
                index += 1;
            }
            _ => {
                let start = index;
                index += 1;
                while index < chars.len() && (chars[index] & 0xC0) == 0x80 {
                    index += 1;
                }
                out.push_str(std::str::from_utf8(&chars[start..index]).ok()?);
            }
        }
    }
    None
}

fn json_string_value(doc: &str, key: &str) -> Option<String> {
    let bytes = doc.as_bytes();
    let needle = format!("\"{key}\"");
    let mut search_from = 0;
    while let Some(found) = find_bytes(&bytes[search_from..], needle.as_bytes()) {
        let mut index = search_from + found + needle.len();
        index = skip_json_whitespace(bytes, index);
        if bytes.get(index) != Some(&b':') {
            search_from = index;
            continue;
        }
        index = skip_json_whitespace(bytes, index + 1);
        if bytes.get(index) != Some(&b'"') {
            search_from = index;
            continue;
        }
        if let Some((value, _)) = decode_json_string(bytes, index + 1) {
            return Some(value);
        }
        search_from = index + 1;
    }
    None
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn skip_json_whitespace(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t' | b'\n' | b'\r') {
        index += 1;
    }
    index
}

fn json_asset_objects(doc: &str) -> Vec<&str> {
    let bytes = doc.as_bytes();
    let mut objects = Vec::new();

    let key_pos = match find_bytes(bytes, b"\"assets\"") {
        Some(pos) => pos,
        None => return objects,
    };
    let mut index = skip_json_whitespace(bytes, key_pos + "\"assets\"".len());
    if bytes.get(index) != Some(&b':') {
        return objects;
    }
    index = skip_json_whitespace(bytes, index + 1);
    if bytes.get(index) != Some(&b'[') {
        return objects;
    }
    index += 1;

    loop {
        index = skip_json_whitespace(bytes, index);
        match bytes.get(index) {
            None | Some(b']') => break,
            Some(b',') => {
                index += 1;
                continue;
            }
            Some(b'{') => {
                let start = index;
                let mut depth = 0usize;
                let mut in_string = false;
                let mut escaped = false;
                while index < bytes.len() {
                    let byte = bytes[index];
                    if in_string {
                        if escaped {
                            escaped = false;
                        }
                        else if byte == b'\\' {
                            escaped = true;
                        }
                        else if byte == b'"' {
                            in_string = false;
                        }
                    }
                    else if byte == b'"' {
                        in_string = true;
                    }
                    else if byte == b'{' {
                        depth += 1;
                    }
                    else if byte == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            index += 1;
                            break;
                        }
                    }
                    index += 1;
                }
                if depth == 0 {
                    if let Ok(object) = std::str::from_utf8(&bytes[start..index]) {
                        objects.push(object);
                    }
                }
                else {
                    break;
                }
            }
            _ => {
                index += 1;
            }
        }
    }
    objects
}

fn arch_markers_for(arch: &str) -> Vec<String> {
    match arch {
        "x86_64" => vec![
            "x86_64".to_string(),
            "amd64".to_string(),
            "x86-64".to_string(),
            "x64".to_string(),
        ],
        "aarch64" => vec!["aarch64".to_string(), "arm64".to_string()],
        _ => vec![arch.to_string()],
    }
}

fn parse_latest_release_for_arch(
    doc: &str,
    extension: &str,
    arch: &str,
) -> Result<(String, String), String> {
    let tag = json_string_value(doc, "tag_name")
        .filter(|tag| !tag.is_empty())
        .ok_or_else(|| "could not read tag_name from the GitHub response".to_string())?;

    let markers = arch_markers_for(arch);
    let mut candidates: Vec<String> = Vec::new();
    for object in json_asset_objects(doc) {
        let name = json_string_value(object, "name").unwrap_or_default();
        if !name.ends_with(extension) {
            continue;
        }
        let url = json_string_value(object, "browser_download_url").unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        candidates.push(name.clone());
        let lower = name.to_lowercase();
        if markers.iter().any(|marker| lower.contains(marker.as_str())) {
            return Ok((tag, url));
        }
    }

    if candidates.is_empty() {
        return Err(format!("no {extension} asset found in the latest release"));
    }
    Err(format!(
        "no {extension} asset matches this machine ({arch}) in the latest release ({}); refusing a foreign-arch package",
        candidates.join(", ")
    ))
}

fn parse_latest_release_for(doc: &str, extension: &str) -> Result<(String, String), String> {
    parse_latest_release_for_arch(doc, extension, std::env::consts::ARCH)
}

#[cfg(test)]
fn parse_latest_release(doc: &str) -> Result<(String, String), String> {
    parse_latest_release_for(doc, ".rpm")
}

const DOWNLOAD_URL_PREFIX: &str = "https://github.com/RackRunner1/ToolsBoXApp/releases/";

fn is_allowed_download_url(url: &str) -> bool {
    url.starts_with(DOWNLOAD_URL_PREFIX)
        && !url.contains("..")
        && url.chars().all(|c| c.is_ascii_graphic())
}

fn release_file_name(url: &str, fallback: &str) -> Result<String, String> {
    let candidate = url
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(fallback);
    let safe = !candidate.is_empty()
        && candidate != "."
        && candidate != ".."
        && !candidate.contains("..")
        && candidate
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    if !safe {
        return Err(format!("refusing unsafe release asset name: {candidate:?}"));
    }
    Ok(candidate.to_string())
}

#[cfg(unix)]
fn random_bytes(bytes: &mut [u8]) -> Result<(), String> {
    use std::io::Read;
    let mut file = std::fs::File::open("/dev/urandom")
        .map_err(|error| format!("cannot open /dev/urandom: {error}"))?;
    file.read_exact(bytes)
        .map_err(|error| format!("cannot read /dev/urandom: {error}"))
}

#[cfg(windows)]
fn random_bytes(bytes: &mut [u8]) -> Result<(), String> {
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(
            algorithm: *mut std::ffi::c_void,
            buffer: *mut u8,
            length: u32,
            flags: u32,
        ) -> i32;
    }
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
    if bytes.len() > u32::MAX as usize {
        return Err("random buffer is too large".to_string());
    }
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status == 0 {
        Ok(())
    }
    else {
        Err(format!("BCryptGenRandom failed with status {status:#x}"))
    }
}

#[cfg(not(any(unix, windows)))]
fn random_bytes(_bytes: &mut [u8]) -> Result<(), String> {
    Err("no OS random number generator is available on this platform".to_string())
}

fn random_token() -> Result<String, String> {
    use std::fmt::Write as _;
    let mut bytes = [0u8; 16];
    random_bytes(&mut bytes)?;
    let mut token = String::with_capacity(32);
    for byte in bytes {
        let _ = write!(token, "{byte:02x}");
    }
    Ok(token)
}

#[cfg(unix)]
fn create_private_dir(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(path)
}

#[cfg(not(unix))]
fn create_private_dir(path: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir(path)
}

struct TempWorkspace {
    path: std::path::PathBuf,
    keep: bool,
}

impl TempWorkspace {
    fn new(op: &str) -> Result<Self, String> {
        let base = std::env::temp_dir();
        let pid = std::process::id();
        for _attempt in 0..32u32 {
            let path = base.join(format!("tbxa-{op}-{pid}-{}", random_token()?));
            match create_private_dir(&path) {
                Ok(()) => {
                    return Ok(Self {
                        path,
                        keep: false,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(format!("cannot create temporary directory: {error}"));
                }
            }
        }
        Err("cannot create a unique temporary directory".to_string())
    }

    fn path(&self) -> &std::path::Path {
        &self.path
    }

    fn keep(mut self) {
        self.keep = true;
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

fn create_private_file(path: &std::path::Path) -> Result<(), String> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(path)
        .map(|_| ())
        .map_err(|error| format!("cannot create temporary file {}: {error}", path.display()))
}

fn fetch_url(url: &str) -> Result<String, String> {
    if !url.starts_with("https://") {
        return Err("refusing non-HTTPS API URL".to_string());
    }
    if !has_tool("curl") {
        return Err(
            "curl is required but not installed (sudo dnf install curl / sudo apt install curl / sudo pacman -S curl)."
                .to_string(),
        );
    }
    run_capture(
        "curl",
        &[
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "60",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: tbxa",
            url,
        ],
    )
    .map_err(|error| format!("GitHub API request failed (network or rate limit?): {error}"))
}

fn download_file(url: &str, dest: &std::path::Path) -> Result<(), String> {
    if !is_allowed_download_url(url) {
        return Err("refusing to download from an untrusted URL".to_string());
    }
    if !has_tool("curl") {
        return Err(
            "curl is required but not installed (sudo dnf install curl / sudo apt install curl / sudo pacman -S curl)."
                .to_string(),
        );
    }
    create_private_file(dest)?;
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "600",
            "-o",
            &dest.to_string_lossy(),
            url,
        ])
        .status()
        .map_err(|error| {
            let _ = std::fs::remove_file(dest);
            if error.kind() == std::io::ErrorKind::NotFound {
                "curl is required but not installed (sudo dnf install curl / sudo apt install curl)."
                    .to_string()
            }
            else {
                format!("cannot run curl: {error}")
            }
        })?;
    if !status.success() {
        let _ = std::fs::remove_file(dest);
        return Err("download failed (network issue?)".to_string());
    }
    Ok(())
}

fn find_checksums_url(doc: &str) -> Option<String> {
    for object in json_asset_objects(doc) {
        let name = json_string_value(object, "name").unwrap_or_default();
        if name != "checksums.txt" {
            continue;
        }
        let url = json_string_value(object, "browser_download_url").unwrap_or_default();
        if !url.is_empty() {
            return Some(url);
        }
    }
    None
}

fn is_safe_release_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 128
        && !tag.contains("..")
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

/// Ensure the download URL points at an asset of the exact expected release
/// tag, not at another release or an arbitrary path of the repository.
fn ensure_release_asset_url(url: &str, tag: &str, expected_name: &str) -> Result<(), String> {
    if !is_safe_release_tag(tag) {
        return Err(format!("refusing unsafe release tag: {tag:?}"));
    }
    let prefix = format!("{DOWNLOAD_URL_PREFIX}download/{tag}/{expected_name}");
    if url != prefix {
        return Err(format!(
            "refusing release asset URL {url}: expected {prefix}"
        ));
    }
    Ok(())
}

fn sha256_of(path: &std::path::Path) -> Result<String, String> {
    let arg = path.to_string_lossy().to_string();
    let output = if has_tool("sha256sum") {
        run_capture("sha256sum", &[arg.as_str()])?
    }
    else if has_tool("shasum") {
        run_capture("shasum", &["-a", "256", arg.as_str()])?
    }
    else {
        return Err(
            "neither sha256sum nor shasum was found; cannot verify the download.".to_string(),
        );
    };
    output
        .split_whitespace()
        .next()
        .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_string)
        .ok_or_else(|| "could not read the SHA-256 digest of the download.".to_string())
}

fn check_sha256(checksums: &str, asset_name: &str, actual_hash: &str) -> Result<(), String> {
    let mut matched: Vec<&str> = Vec::new();
    for line in checksums.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 2 {
            continue;
        }
        let hash = fields[0];
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let named = fields[1..].iter().any(|field| {
            let base = field.trim_start_matches('*');
            base == asset_name || base.rsplit('/').next().unwrap_or(base) == asset_name
        });
        if named {
            matched.push(hash);
        }
    }
    if matched.is_empty() {
        return Err(format!("no SHA-256 entry for {asset_name} in checksums.txt"));
    }
    for hash in matched {
        if !hash.eq_ignore_ascii_case(actual_hash) {
            return Err(format!(
                "SHA-256 mismatch for {asset_name} (release lists {hash}, download hashes to {actual_hash}). Aborting."
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Manager {
    Dnf,
    Yum,
    AptGet,
    Pacman,
}

impl Manager {
    fn program(self) -> &'static str {
        match self {
            Manager::Dnf => "dnf",
            Manager::Yum => "yum",
            Manager::AptGet => "apt-get",
            Manager::Pacman => "pacman",
        }
    }
}

fn package_manager(kind: PkgKind) -> Result<Manager, String> {
    match kind {
        PkgKind::Rpm => {
            if has_tool("dnf") {
                Ok(Manager::Dnf)
            }
            else if has_tool("yum") {
                Ok(Manager::Yum)
            }
            else {
                Err("neither dnf nor yum was found. This tool targets RPM-based distributions."
                    .to_string())
            }
        }
        PkgKind::Deb => {
            if has_tool("apt-get") {
                Ok(Manager::AptGet)
            }
            else {
                Err("apt-get was not found. This tool targets Debian-based distributions for .deb packages."
                    .to_string())
            }
        }
        PkgKind::Pacman => {
            if has_tool("pacman") {
                Ok(Manager::Pacman)
            }
            else {
                Err("pacman was not found. This tool targets Arch Linux for .pkg.tar.zst packages."
                    .to_string())
            }
        }
    }
}

fn sudo_auth() -> Result<(), String> {
    if is_root() {
        return Ok(());
    }
    if !has_tool("sudo") {
        return Err("root privileges are required: run as root or install sudo.".to_string());
    }
    let output = Command::new("sudo")
        .arg("-v")
        // Keep sudo's own prompt (e.g. "[sudo] password for user:") off the
        // terminal: the UI already displays "Sudo Password:".
        .arg("-p")
        .arg("")
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "sudo is required but not installed.".to_string()
            }
            else {
                format!("cannot run sudo: {error}")
            }
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .last()
            .unwrap_or("authentication failed");
        return Err(format!("Sudo Password: {reason}"));
    }
    Ok(())
}

fn run_package_manager(manager: Manager, operation: &str, target: &str) -> Result<(), String> {
    let program = manager.program();
    let mut command = if is_root() {
        Command::new(program)
    }
    else {
        if !has_tool("sudo") {
            return Err("root privileges are required: run as root or install sudo.".to_string());
        }
        let mut sudo = Command::new("sudo");
        // Hide sudo's prompt; authentication already happened in require_sudo.
        sudo.arg("-p").arg("");
        sudo.arg(program);
        sudo
    };
    if manager == Manager::Pacman {
        let flag = match operation {
            "install" => "-U",
            "remove" => "-R",
            _ => operation,
        };
        command.arg(flag).arg("--noconfirm").arg(target);
    }
    else {
        command.arg(operation).arg("-y").arg(target);
    }
    let output = command.output().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            "package manager tool not found.".to_string()
        }
        else {
            format!("cannot run package manager: {error}")
        }
    })?;
    if !output.status.success() {
        let mut log = String::from_utf8_lossy(&output.stdout).into_owned();
        log.push_str(&String::from_utf8_lossy(&output.stderr));
        let lines: Vec<&str> = log.lines().collect();
        let start = lines.len().saturating_sub(20);
        return Err(format!(
            "'{} {operation}' failed:\n{}",
            manager.program(),
            lines[start..].join("\n")
        ));
    }
    Ok(())
}

fn cmd_version(prog: &str) -> i32 {
    if cfg!(windows) {
        return win::version(prog);
    }
    match installed_package().and_then(|(package, kind)| installed_version(&package, kind)) {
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

fn release_version_or_tag(tag: &str, url: &str) -> String {
    release_version(url).unwrap_or_else(|| tag.trim_start_matches(['v', 'V']).to_string())
}

fn cmd_update(prog: &str) -> i32 {
    if cfg!(windows) {
        return win::update(prog);
    }

    let ui = Ui::new("Upgrade");
    ui.step("Using method: GitHub Direct Download");

    let (package, kind) = match installed_package() {
        Ok(pair) => pair,
        Err(error) => {
            return finish_error(&ui, "Upgrade failed", &format!("{prog} update: {error}"));
        }
    };

    let (doc, tag, url) = match fetch_latest(prog, "update", kind) {
        Ok(triple) => triple,
        Err(error) => return finish_error(&ui, "Upgrade failed", &error),
    };

    let latest = release_version_or_tag(&tag, &url);
    match installed_version(&package, kind) {
        Ok(current) => {
            if !is_newer(&latest, &current) {
                ui.warn(&format!(
                    "ToolsBoXApp upgrade skipped: {current} is already installed"
                ));
                ui.outro("Done");
                return 0;
            }
            ui.step(&format!("From {current} → {latest}"));
        }
        Err(_) => {
            ui.step(&format!("Installing version {latest}"));
        }
    }

    if let Err(error) = require_sudo(&ui) {
        return finish_error(&ui, "Upgrade failed", &error);
    }

    if let Err(error) = install_release(&ui, "update", &doc, kind, &tag, &url) {
        return finish_error(&ui, "Upgrade failed", &format!("{prog} update: {error}"));
    }

    ui.success("Upgrade complete");
    ui.outro("Done");
    0
}

fn fetch_latest(prog: &str, op: &str, kind: PkgKind) -> Result<(String, String, String), String> {
    let doc = fetch_url(API_URL).map_err(|error| format!("{prog} {op}: {error}"))?;
    let (tag, url) = parse_latest_release_for(&doc, kind.extension())
        .map_err(|error| format!("{prog} {op}: {error}"))?;
    Ok((doc, tag, url))
}

fn cmd_reinstall(prog: &str) -> i32 {
    if cfg!(windows) {
        return win::reinstall(prog);
    }

    let ui = Ui::new("Reinstall");
    ui.step("Using method: GitHub Direct Download");

    let kind = match installed_package() {
        Ok((_, kind)) => kind,
        Err(error) => {
            return finish_error(
                &ui,
                "Reinstall failed",
                &format!("{prog} reinstall: {error}"),
            );
        }
    };

    let (doc, tag, url) = match fetch_latest(prog, "reinstall", kind) {
        Ok(triple) => triple,
        Err(error) => return finish_error(&ui, "Reinstall failed", &error),
    };

    let latest = release_version_or_tag(&tag, &url);
    ui.step(&format!("Reinstalling version {latest}"));

    if let Err(error) = require_sudo(&ui) {
        return finish_error(&ui, "Reinstall failed", &error);
    }

    if let Err(error) = install_release(&ui, "reinstall", &doc, kind, &tag, &url) {
        return finish_error(&ui, "Reinstall failed", &format!("{prog} reinstall: {error}"));
    }

    ui.success("Reinstall complete");
    ui.outro("Done");
    0
}

fn verify_download(
    doc: &str,
    dest: &std::path::Path,
    file_name: &str,
    tag: &str,
    op: &str,
    hash: impl FnOnce(&std::path::Path) -> Result<String, String>,
) -> Result<(), String> {
    let sums_url = find_checksums_url(doc).ok_or_else(|| {
        format!("no checksums.txt asset in release {tag}; refusing an unverifiable download.")
    })?;
    ensure_release_asset_url(&sums_url, tag, "checksums.txt")?;
    let workspace = TempWorkspace::new(op)?;
    let sums_dest = workspace.path().join("checksums.txt");
    download_file(&sums_url, &sums_dest)?;
    let metadata = std::fs::metadata(&sums_dest)
        .map_err(|error| format!("cannot inspect checksums.txt: {error}"))?;
    if metadata.len() > 1024 * 1024 {
        return Err("checksums.txt is unexpectedly large".to_string());
    }
    let sums = std::fs::read_to_string(&sums_dest)
        .map_err(|error| format!("cannot read checksums.txt: {error}"))?;
    let actual = hash(dest)?;
    check_sha256(&sums, file_name, &actual)
}

fn install_release(
    ui: &Ui,
    op: &str,
    doc: &str,
    kind: PkgKind,
    tag: &str,
    url: &str,
) -> Result<(), String> {
    let manager = package_manager(kind)?;

    let default_name = match kind {
        PkgKind::Deb => format!("toolsboxapp-{op}.deb"),
        PkgKind::Rpm => format!("toolsboxapp-{op}.rpm"),
        PkgKind::Pacman => format!("toolsboxapp-{op}.pkg.tar.zst"),
    };
    let file_name = release_file_name(url, &default_name)?;
    ensure_release_asset_url(url, tag, &file_name)?;
    let workspace = TempWorkspace::new(op)?;
    let dest = workspace.path().join(&file_name);

    let downloaded = ui.spinner(&format!("Downloading {file_name}"), || {
        download_file(url, &dest)
    });
    if let Err(error) = downloaded {
        return Err(error);
    }

    let verified = ui.spinner("Verifying SHA-256 checksum", || {
        verify_download(doc, &dest, &file_name, tag, op, sha256_of)
    });
    if let Err(error) = verified {
        return Err(error);
    }

    ui.spinner(&format!("Installing with {}", manager.program()), || {
        run_package_manager(manager, "install", &dest.to_string_lossy())
    })
}

fn cmd_uninstall(prog: &str) -> i32 {
    if cfg!(windows) {
        return win::uninstall(prog);
    }

    let ui = Ui::new("Uninstall");

    let (package, kind) = match installed_package() {
        Ok(pair) => pair,
        Err(error) => {
            return finish_error(&ui, "Uninstall failed", &format!("{prog} uninstall: {error}"));
        }
    };
    let manager = match package_manager(kind) {
        Ok(manager) => manager,
        Err(error) => {
            return finish_error(&ui, "Uninstall failed", &format!("{prog} uninstall: {error}"));
        }
    };

    ui.step(&format!(
        "Using method: Package manager ({})",
        manager.program()
    ));
    ui.step(&format!("Package: {package}"));

    if let Err(error) = require_sudo(&ui) {
        return finish_error(&ui, "Uninstall failed", &error);
    }

    let removed = ui.spinner(&format!("Removing with {}", manager.program()), || {
        run_package_manager(manager, "remove", &package)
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
    fn extracts_json_string_values() {
        let doc = r#"{"tag_name": "20261011", "name": "x \"y\" \\ z", "n": 42, "u": "caf\u00e9 \u00e9"}"#;
        assert_eq!(json_string_value(doc, "tag_name").as_deref(), Some("20261011"));
        assert_eq!(json_string_value(doc, "name").as_deref(), Some("x \"y\" \\ z"));
        assert_eq!(json_string_value(doc, "missing"), None);
        assert_eq!(json_string_value(doc, "n"), None);
        assert_eq!(json_string_value(doc, "u").as_deref(), Some("café é"));
    }

    const RELEASE_FIXTURE: &str = r#"{
      "tag_name": "20261011",
      "assets": [
        {"name": "checksums.txt", "browser_download_url": "https://example.com/checksums.txt"},
        {"name": "ToolsBoXApp-2026.10.11-1.x86_64.rpm", "browser_download_url": "https://example.com/app.rpm"},
        {"name": "other-1.aarch64.rpm", "browser_download_url": "https://example.com/other.rpm"}
      ]
    }"#;

    #[test]
    fn reads_version_from_release_asset_names() {
        assert_eq!(
            release_version("https://example.com/toolsboxapp-2026.10.19-1.x86_64.rpm").as_deref(),
            Some("2026.10.19")
        );
        assert_eq!(
            release_version("https://example.com/toolsboxapp_2026.10.19_amd64.deb").as_deref(),
            Some("2026.10.19")
        );
        assert_eq!(
            release_version("https://example.com/toolsboxapp-2026.10.19-1-x86_64.pkg.tar.zst")
                .as_deref(),
            Some("2026.10.19")
        );
        assert_eq!(release_version("https://example.com/checksums.txt"), None);
    }

    #[test]
    fn compares_date_tags_and_package_versions() {
        assert!(is_newer("20261011", "2026.10.10"));
        assert!(!is_newer("20261010", "2026.10.10"));
        assert!(!is_newer("20260930", "2026.9.30"));
        assert!(is_newer("2026.10.9", "2026.9.30"));
        assert!(!is_newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn falls_back_to_the_release_tag_for_the_displayed_version() {
        assert_eq!(
            release_version_or_tag("20261210", "https://example.com/checksums.txt"),
            "20261210"
        );
        assert_eq!(
            release_version_or_tag("v20261210", "https://example.com/checksums.txt"),
            "20261210"
        );
        assert_eq!(
            release_version_or_tag("20261210", "https://example.com/app-2026.12.10.rpm"),
            "2026.12.10"
        );
    }

    #[test]
    fn parses_both_version_shapes() {
        assert_eq!(version_tuple("20261010"), vec![2026, 10, 10]);
        assert_eq!(version_tuple("v2026.10.10"), vec![2026, 10, 10]);
        assert_eq!(version_tuple("2026.1.1"), vec![2026, 1, 1]);
    }

    #[test]
    fn parses_latest_release_prefers_x86_64() {
        let (tag, url) = parse_latest_release(RELEASE_FIXTURE).unwrap();
        assert_eq!(tag, "20261011");
        assert_eq!(url, "https://example.com/app.rpm");
    }

    #[test]
    fn refuses_foreign_arch_asset() {
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "other-1.aarch64.rpm", "browser_download_url": "https://example.com/other.rpm"}
        ]}"#;
        assert!(parse_latest_release_for_arch(doc, ".rpm", "x86_64").is_err());
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "other-1.x86_64.rpm", "browser_download_url": "https://example.com/other.rpm"}
        ]}"#;
        assert!(parse_latest_release_for_arch(doc, ".rpm", "aarch64").is_err());
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "toolsboxapp_1_amd64.deb", "browser_download_url": "https://example.com/amd64.deb"},
          {"name": "toolsboxapp_1_arm64.deb", "browser_download_url": "https://example.com/arm64.deb"}
        ]}"#;
        let (_, url) = parse_latest_release_for_arch(doc, ".deb", "aarch64").unwrap();
        assert_eq!(url, "https://example.com/arm64.deb");
        let (_, url) = parse_latest_release_for_arch(doc, ".deb", "x86_64").unwrap();
        assert_eq!(url, "https://example.com/amd64.deb");
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "other-1.riscv64.rpm", "browser_download_url": "https://example.com/other.rpm"}
        ]}"#;
        assert!(parse_latest_release_for_arch(doc, ".rpm", "riscv64").is_ok());
        assert!(parse_latest_release_for_arch(doc, ".rpm", "x86_64").is_err());
    }

    #[test]
    fn finds_checksums_url() {
        assert_eq!(
            find_checksums_url(RELEASE_FIXTURE).as_deref(),
            Some("https://example.com/checksums.txt")
        );
        let doc = r#"{"assets": [
          {"name": "app.rpm", "browser_download_url": "https://example.com/app.rpm"}
        ]}"#;
        assert_eq!(find_checksums_url(doc), None);
        let fallback = r#"{"assets": [
          {"name": "sha256sums.txt", "browser_download_url": "https://example.com/sha256sums.txt"},
          {"name": "app.sha256", "browser_download_url": "https://example.com/app.sha256"}
        ]}"#;
        assert_eq!(find_checksums_url(fallback), None);
    }

    #[test]
    fn binds_assets_to_the_exact_release_tag() {
        let base = "https://github.com/RackRunner1/ToolsBoXApp/releases/download/20261225/";
        let checksums = format!("{base}checksums.txt");
        assert!(ensure_release_asset_url(&checksums, "20261225", "checksums.txt").is_ok());
        let other_tag = "https://github.com/RackRunner1/ToolsBoXApp/releases/download/20261224/checksums.txt";
        assert!(ensure_release_asset_url(other_tag, "20261225", "checksums.txt").is_err());
        assert!(ensure_release_asset_url("https://example.com/checksums.txt", "20261225", "checksums.txt").is_err());
        assert!(ensure_release_asset_url(&format!("{base}other.txt"), "20261225", "checksums.txt").is_err());
        assert!(ensure_release_asset_url(&checksums, "../20261225", "checksums.txt").is_err());
        assert!(ensure_release_asset_url(&checksums, "2026/20261225", "checksums.txt").is_err());
    }

    #[test]
    fn verifies_sha256_entries() {
        let sums = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  app.rpm\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  other.deb\n";
        assert!(check_sha256(sums, "app.rpm", &"a".repeat(64)).is_ok());
        assert!(check_sha256(sums, "other.deb", &"B".repeat(64)).is_ok());
        assert!(check_sha256(sums, "app.rpm", &"b".repeat(64)).is_err());
        assert!(check_sha256(sums, "missing.rpm", &"a".repeat(64)).is_err());
        let trap = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc  app.rpm.bak\n";
        assert!(check_sha256(trap, "app.rpm", &"c".repeat(64)).is_err());
        let conflicting = format!("{}  app.rpm\n{}  app.rpm\n", "a".repeat(64), "b".repeat(64));
        assert!(check_sha256(&conflicting, "app.rpm", &"a".repeat(64)).is_err());
        let duplicates = format!("{}  app.rpm\n{}  app.rpm\n", "a".repeat(64), "a".repeat(64));
        assert!(check_sha256(&duplicates, "app.rpm", &"a".repeat(64)).is_ok());
    }

    #[test]
    fn parses_latest_release_rejects_missing_rpm() {
        let doc = r#"{"tag_name": "20261011", "assets": []}"#;
        assert!(parse_latest_release(doc).is_err());
        let bad = r#"{"nope": true}"#;
        assert!(parse_latest_release(bad).is_err());
    }

    #[test]
    fn parses_latest_release_prefers_deb_on_debian() {
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "ToolsBoXApp-2026.10.11-1.x86_64.rpm", "browser_download_url": "https://example.com/app.rpm"},
          {"name": "toolsboxapp_2026.10.11_amd64.deb", "browser_download_url": "https://example.com/app.deb"}
        ]}"#;
        let (tag, url) = parse_latest_release_for(doc, ".deb").unwrap();
        assert_eq!(tag, "20261011");
        assert_eq!(url, "https://example.com/app.deb");
        let (tag, url) = parse_latest_release_for(doc, ".rpm").unwrap();
        assert_eq!(tag, "20261011");
        assert_eq!(url, "https://example.com/app.rpm");
    }

    #[test]
    fn parses_latest_release_ignores_other_extension() {
        let doc = r#"{"tag_name": "20261011", "assets": [
          {"name": "toolsboxapp_2026.10.11_amd64.deb", "browser_download_url": "https://example.com/app.deb"}
        ]}"#;
        assert!(parse_latest_release_for(doc, ".rpm").is_err());
    }

    #[test]
    fn parses_dpkg_search_output() {
        assert_eq!(
            parse_dpkg_search_owner("toolsboxapp: /usr/bin/tbxa").as_deref(),
            Some("toolsboxapp")
        );
        assert_eq!(
            parse_dpkg_search_owner("a, b: /usr/bin/tbxa").as_deref(),
            Some("a")
        );
        assert_eq!(parse_dpkg_search_owner(""), None);
        assert_eq!(parse_dpkg_search_owner("no-colon-here"), None);
    }

    #[test]
    fn strips_release_suffix() {
        assert_eq!(strip_release_suffix("2026.10.11-1"), "2026.10.11");
        assert_eq!(strip_release_suffix("2026.10.11"), "2026.10.11");
        assert_eq!(strip_release_suffix("2026.10.10-1"), "2026.10.10");
    }

    #[test]
    fn parses_pacman_query_owner_output() {
        assert_eq!(
            parse_pacman_query_owner("/usr/bin/tbxa is owned by toolsboxapp 2026.10.16-1")
                .as_deref(),
            Some("toolsboxapp")
        );
        assert_eq!(
            parse_pacman_query_owner("/usr/bin/tbxm is owned by toolsboxapp 2026.10.16-1").as_deref(),
            Some("toolsboxapp")
        );
        assert_eq!(parse_pacman_query_owner(""), None);
        assert_eq!(parse_pacman_query_owner("error: No package owns /usr/bin/tbxa"), None);
    }

    #[test]
    fn parses_pacman_version_output() {
        let out = "toolsboxapp 2026.10.16-1";
        let full = out.split_whitespace().nth(1).unwrap_or("").trim();
        assert_eq!(strip_release_suffix(full), "2026.10.16");
    }

    #[test]
    fn pacman_asset_extension() {
        assert_eq!(PkgKind::Pacman.extension(), ".pkg.tar.zst");
        let doc = r#"{"tag_name": "20261016", "assets": [
          {"name": "ToolsBoXApp-2026.10.16-1.x86_64.rpm", "browser_download_url": "https://example.com/app.rpm"},
          {"name": "toolsboxapp_2026.10.16_amd64.deb", "browser_download_url": "https://example.com/app.deb"},
          {"name": "toolsboxapp-2026.10.16-1-x86_64.pkg.tar.zst", "browser_download_url": "https://example.com/app.pkg.tar.zst"}
        ]}"#;
        let (tag, url) = parse_latest_release_for(doc, ".pkg.tar.zst").unwrap();
        assert_eq!(tag, "20261016");
        assert_eq!(url, "https://example.com/app.pkg.tar.zst");
        let (tag, url) = parse_latest_release_for(doc, ".rpm").unwrap();
        assert_eq!(url, "https://example.com/app.rpm");
        assert_eq!(tag, "20261016");
        let arch_only = r#"{"tag_name": "20261016", "assets": [
          {"name": "toolsboxapp-2026.10.16-1-x86_64.pkg.tar.zst", "browser_download_url": "https://example.com/app.pkg.tar.zst"}
        ]}"#;
        assert!(parse_latest_release_for(arch_only, ".rpm").is_err());
        assert!(parse_latest_release_for(arch_only, ".deb").is_err());
    }

    #[test]
    fn accepts_only_trusted_release_urls() {
        assert!(is_allowed_download_url(
            "https://github.com/RackRunner1/ToolsBoXApp/releases/download/20261224/app.rpm"
        ));
        assert!(!is_allowed_download_url(
            "http://github.com/RackRunner1/ToolsBoXApp/releases/download/20261224/app.rpm"
        ));
        assert!(!is_allowed_download_url(
            "https://github.com.evil.example/RackRunner1/ToolsBoXApp/releases/download/20261224/app.rpm"
        ));
        assert!(!is_allowed_download_url("https://example.com/app.rpm"));
        assert!(!is_allowed_download_url(
            "https://github.com/RackRunner1/ToolsBoXApp/releases/download/../../evil"
        ));
    }

    #[test]
    fn validates_release_asset_names() {
        let trusted_url =
            "https://github.com/RackRunner1/ToolsBoXApp/releases/download/20261224/toolsboxapp.rpm";
        assert_eq!(release_file_name(trusted_url, "fallback.rpm").unwrap(), "toolsboxapp.rpm");
        assert_eq!(
            release_file_name("https://example.com/", "fallback.rpm").unwrap(),
            "fallback.rpm"
        );
        assert!(release_file_name("https://example.com/..", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/a\\b.rpm", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/bad name.rpm", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/app&calc.exe", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/app;calc.exe", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/app%25calc.exe", "fallback.rpm").is_err());
        assert!(release_file_name("https://example.com/-app.rpm", "fallback.rpm").is_err());
    }

    #[test]
    fn generates_random_temporary_tokens() {
        let first = random_token().unwrap();
        let second = random_token().unwrap();
        assert_eq!(first.len(), 32);
        assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_eq!(second.len(), 32);
        assert_ne!(first, second);
    }

    #[test]
    fn creates_private_temp_workspace_and_file() {
        let workspace = TempWorkspace::new("test").unwrap();
        let dir = workspace.path().to_path_buf();
        assert!(dir.is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }

        let file = dir.join("asset.rpm");
        create_private_file(&file).unwrap();
        assert!(file.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        assert!(create_private_file(&file).is_err());

        drop(workspace);
        assert!(!dir.exists());
    }
}
