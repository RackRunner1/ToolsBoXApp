use std::io::{IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const SPINNER_FRAMES: [&str; 4] = ["◐", "◓", "◑", "◒"];
const SPINNER_INTERVAL: Duration = Duration::from_millis(80);

fn spinner_frame(index: usize) -> &'static str {
    SPINNER_FRAMES[index % SPINNER_FRAMES.len()]
}

/// Small terminal UI that mimics the clack prompt style:
///
/// ```text
/// ┌  Upgrade
/// │
/// ●  Using method: GitHub Direct Download
/// │
/// ◇  Upgrade complete
/// │
/// └  Done
/// ```
pub struct Ui {
    tty: bool,
}

impl Ui {
    pub fn new(title: &str) -> Self {
        let ui = Self {
            tty: std::io::stdout().is_terminal(),
        };
        println!("┌  {title}");
        ui
    }

    fn separator(&self) {
        println!("│");
    }

    pub fn step(&self, message: &str) {
        self.separator();
        println!("●  {message}");
    }

    pub fn warn(&self, message: &str) {
        self.separator();
        println!("▲  {message}");
    }

    pub fn success(&self, message: &str) {
        self.separator();
        println!("◇  {message}");
    }

    pub fn error(&self, message: &str) {
        self.separator();
        println!("■  {message}");
    }

    pub fn outro(&self, message: &str) {
        self.separator();
        println!("└  {message}");
    }

    /// Runs `action` while a spinner is displayed, then leaves a completed
    /// `●  label` step behind.
    pub fn spinner<T>(&self, label: &str, action: impl FnOnce() -> T) -> T {
        if !self.tty {
            self.separator();
            println!("●  {label}");
            return action();
        }

        self.separator();

        let done = Arc::new(AtomicBool::new(false));
        let worker_done = Arc::clone(&done);
        let worker_label = label.to_string();
        let line_width = 3 + worker_label.chars().count();
        let worker = std::thread::spawn(move || {
            let mut index = 0usize;
            while !worker_done.load(Ordering::Relaxed) {
                print!("{}  {}", spinner_frame(index), worker_label);
                let _ = std::io::stdout().flush();
                std::thread::sleep(SPINNER_INTERVAL);
                print!("\r{:width$}\r", "", width = line_width);
                let _ = std::io::stdout().flush();
                index = index.wrapping_add(1);
            }
        });

        let result = action();

        done.store(true, Ordering::Relaxed);
        let _ = worker.join();

        print!("\r{:width$}\r", "", width = line_width);
        println!("●  {label}");
        let _ = std::io::stdout().flush();

        result
    }

    /// Displays `└  label: ` while `action` runs, then replaces the prompt
    /// with `●  label: OK` once it succeeds.
    pub fn password<T>(
        &self,
        label: &str,
        action: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        if !self.tty {
            self.separator();
            print!("●  {label}: ");
            let _ = std::io::stdout().flush();
            let result = action();
            println!("{}", if result.is_ok() { "OK" } else { "failed" });
            return result;
        }

        // Save the cursor at the start of the prompt line, then draw the
        // separator and the prompt. `sudo` may echo its own prompt and move
        // the cursor down a line (first run) or return immediately (cached
        // credentials). Restoring the saved position makes the cleanup
        // identical in both cases, so the separator is never erased.
        print!("│\n\x1b[s└  {label}: ");
        let _ = std::io::stdout().flush();

        let result = action();

        // Go back to the prompt line and clear it (plus anything `sudo` left
        // below it).
        print!("\x1b[u\x1b[0J");
        let _ = std::io::stdout().flush();

        if result.is_ok() {
            println!("●  {label}: OK");
        }
        else {
            // Drop the separator too; `error` prints its own.
            print!("\x1b[1A\r\x1b[2K");
            let _ = std::io::stdout().flush();
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_spinner_frames() {
        assert_eq!(spinner_frame(0), "◐");
        assert_eq!(spinner_frame(1), "◓");
        assert_eq!(spinner_frame(3), "◒");
        assert_eq!(spinner_frame(4), "◐");
        assert_eq!(spinner_frame(usize::MAX), spinner_frame(usize::MAX % 4));
    }
}
