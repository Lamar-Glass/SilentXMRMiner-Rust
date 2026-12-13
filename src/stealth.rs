//! Windows-only helper: kill processes by name (taskkill).

use anyhow::{anyhow, Result};

/// Kill the given process names on Windows (taskkill /F /IM <name>).
/// On other platforms this returns an error.
pub fn kill_processes(names: &[String]) -> Result<Vec<String>> {
    #[cfg(target_os = "windows")]
    {
        let mut killed = Vec::new();
        for name in names {
            let status = std::process::Command::new("taskkill")
                .args(["/F", "/IM"])
                .arg(name)
                .status()
                .map_err(|e| anyhow!("failed to run taskkill: {e}"))?;
            if status.success() {
                killed.push(name.clone());
            }
        }
        Ok(killed)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = names;
        Err(anyhow!("process killing is only supported on Windows"))
    }
}
