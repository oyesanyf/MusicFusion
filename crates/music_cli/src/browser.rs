use std::time::Duration;
use log::{info, warn};

/// Launches the default web browser to the specified URL without ever spawning a DOS/console window.
/// On Windows, calls native Win32 `ShellExecuteW` directly (zero `cmd.exe` or console host).
pub fn open_browser_raw(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: isize,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }

        const SW_SHOWNORMAL: i32 = 1;
        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();
        let target: Vec<u16> = OsStr::new(url).encode_wide().chain(std::iter::once(0)).collect();
        let rc = unsafe {
            ShellExecuteW(
                0,
                op.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if rc <= 32 {
            return Err(std::io::Error::other(format!(
                "ShellExecuteW failed to open URL '{}' (code {})",
                url, rc
            )));
        }
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()?;
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()?;
    }

    Ok(())
}

/// Determines if browser opening should be suppressed based on user flags (`no_browser`, `mcp`)
/// or headless / continuous integration environment variables:
/// `CI`, `GITHUB_ACTIONS`, `TF_BUILD`, and `AGENT_OS`.
pub fn should_suppress_browser(no_browser: bool, mcp: bool) -> bool {
    if no_browser || mcp {
        return true;
    }
    const CI_VARS: &[&str] = &["CI", "GITHUB_ACTIONS", "TF_BUILD", "AGENT_OS"];
    for var in CI_VARS {
        if std::env::var(var).map(|v| !v.trim().is_empty()).unwrap_or(false) {
            return true;
        }
    }
    false
}

/// Spawns a background delayed browser launch task.
/// Delay allows the HTTP listener to complete socket bind before browser connects.
/// Strictly suppressed if `suppressed` is true (e.g. `--no-browser`, `--mcp`, CI).
pub fn spawn_browser_delayed(url: String, delay_ms: u64, suppressed: bool) {
    if suppressed || should_suppress_browser(false, false) {
        info!("Browser launch suppressed by flag or headless/CI environment");
        return;
    }

    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        info!("Auto-launching browser to {}", url);
        if let Err(e) = open_browser_raw(&url) {
            warn!("Failed to launch browser: {}", e);
        }
    });
}
