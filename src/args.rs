//! Builds the xmrig (Monero / RandomX) command line from the configuration.

use crate::config::Config;

/// Monero's RandomX is the only algorithm this project configures.
pub const ALGO: &str = "randomx";

/// Build the xmrig command line (argument preview) from the config.
pub fn build_command(cfg: &Config) -> String {
    let mut parts: Vec<String> = Vec::new();

    // Algorithm is fixed to randomx (Monero).
    parts.push(format!("--algo={}", ALGO));

    // Advanced parameters (already in xmrig CLI format).
    let adv = cfg.advanced_params.trim();
    if !adv.is_empty() {
        parts.push(adv.to_string());
    }

    if !cfg.pool_url.trim().is_empty() {
        parts.push(format!("--url={}", cfg.pool_url));
    }
    if !cfg.username.trim().is_empty() {
        parts.push(format!("--user={}", cfg.username));
    }
    if !cfg.password.trim().is_empty() {
        parts.push(format!("--pass={}", cfg.password));
    }

    // CPU thread count hint (only when set and numeric).
    let hint = cfg.cpu_max_threads_hint.trim();
    if !hint.is_empty() && hint.chars().all(|c| c.is_ascii_digit()) {
        parts.push(format!("--cpu-max-threads-hint={}", hint));
    }

    if cfg.nicehash {
        parts.push("--nicehash".to_string());
    }
    if cfg.no_cpu {
        parts.push("--no-cpu".to_string());
    }
    if cfg.tls {
        parts.push("--tls".to_string());
    }

    // Developer donation: percent of hashrate (xmrig --donate-level).
    let pct = (cfg.donate_percent * 100.0).round() as i64;
    if (0..=100).contains(&pct) {
        parts.push(format!("--donate-level={}", pct));
    }

    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn test_build_command_basic() {
        let cfg = Config::default();
        let cmd = build_command(&cfg);
        assert!(cmd.contains("--algo=randomx"));
        assert!(cmd.contains("--url=stratum+tcp://auto.c3pool.org:19999"));
        assert!(cmd.contains("--donate-level=1"));
    }
}
