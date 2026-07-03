//! Kata 02 — Parse, Don't Validate
//!
//! A server config module. It "validates" — meaning it checks strings,
//! returns a list of complaints, and then every downstream function
//! re-parses the same strings and prays.
//!
//! Count how many times `port` gets parsed in this file. Count the
//! `unwrap()`s that are "fine because we validated earlier". Each one is
//! a promise held together by discipline instead of types.

use std::collections::HashMap;

/// Raw config, exactly as it came out of a file / env vars / CLI args.
/// Everything is a String because that's what the outside world speaks.
#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: String,
    pub use_tls: bool,
    /// Required when `use_tls` is true. Otherwise ignored. Allegedly.
    pub cert_path: Option<String>,
    /// Same deal.
    pub key_path: Option<String>,
    pub max_connections: String,
}

pub fn config_from_map(map: &HashMap<String, String>) -> Config {
    Config {
        host: map.get("host").cloned().unwrap_or_default(),
        port: map.get("port").cloned().unwrap_or_default(),
        use_tls: map.get("use_tls").map(|v| v == "true").unwrap_or(false),
        cert_path: map.get("cert_path").cloned(),
        key_path: map.get("key_path").cloned(),
        max_connections: map.get("max_connections").cloned().unwrap_or_default(),
    }
}

/// Checks the config and returns a list of problems. Returning an empty
/// Vec means "probably fine". Note what this function does NOT do:
/// it does not produce any evidence. The caller gets back the same
/// untrusted `Config` it started with.
pub fn validate(config: &Config) -> Vec<String> {
    let mut errors = Vec::new();

    if config.host.trim().is_empty() {
        errors.push("host must not be empty".to_string());
    }
    match config.port.parse::<u32>() {
        Ok(0) => errors.push("port must not be zero".to_string()),
        Ok(p) if p > 65535 => errors.push(format!("port {} out of range", p)),
        Ok(_) => {}
        Err(_) => errors.push(format!("port '{}' is not a number", config.port)),
    }
    if config.use_tls {
        if config.cert_path.as_deref().map_or(true, |p| p.is_empty()) {
            errors.push("tls enabled but cert_path missing".to_string());
        }
        if config.key_path.as_deref().map_or(true, |p| p.is_empty()) {
            errors.push("tls enabled but key_path missing".to_string());
        }
    }
    match config.max_connections.parse::<i64>() {
        Ok(n) if n <= 0 => errors.push("max_connections must be positive".to_string()),
        Ok(_) => {}
        Err(_) => errors.push("max_connections is not a number".to_string()),
    }

    errors
}

/// Builds the bind address. Re-parses the port, because a `String` carries
/// no proof of anything. The `expect` is "safe" only if every caller
/// remembered to call `validate` first. Nothing enforces that.
pub fn bind_address(config: &Config) -> String {
    let port: u32 = config.port.parse().expect("validated earlier, surely");
    format!("{}:{}", config.host, port)
}

/// Decides the TLS setup. Note the sneaky fourth state: use_tls=false but
/// cert paths present. Is that a mistake? Leftover config? This function
/// shrugs and ignores them — silently.
pub fn tls_summary(config: &Config) -> String {
    if config.use_tls {
        format!(
            "tls on (cert: {}, key: {})",
            config.cert_path.clone().expect("validated"),
            config.key_path.clone().expect("validated"),
        )
    } else {
        "tls off".to_string()
    }
}

/// Every function that touches the pool size parses it again. Forever.
pub fn connection_pool_size(config: &Config) -> usize {
    let max: i64 = config.max_connections.parse().expect("validated");
    (max as usize).min(1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good_map() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("host".into(), "example.com".into());
        m.insert("port".into(), "8443".into());
        m.insert("use_tls".into(), "true".into());
        m.insert("cert_path".into(), "/etc/tls/cert.pem".into());
        m.insert("key_path".into(), "/etc/tls/key.pem".into());
        m.insert("max_connections".into(), "500".into());
        m
    }

    #[test]
    fn good_config_validates_clean() {
        let config = config_from_map(&good_map());
        assert!(validate(&config).is_empty());
        assert_eq!(bind_address(&config), "example.com:8443");
        assert_eq!(connection_pool_size(&config), 500);
        assert!(tls_summary(&config).contains("cert.pem"));
    }

    #[test]
    fn bad_config_lists_all_errors() {
        let mut m = good_map();
        m.insert("port".into(), "eight thousand".into());
        m.remove("cert_path");
        let config = config_from_map(&m);
        let errors = validate(&config);
        assert_eq!(errors.len(), 2);
    }

    /// THE TRAP: nothing forces you to validate. This test skips
    /// `validate` entirely and detonates inside an innocent-looking
    /// function. After your refactor, an unvalidated config should not
    /// even have a type that `bind_address` accepts.
    #[test]
    #[should_panic(expected = "validated earlier")]
    fn forgot_to_validate_panics_at_a_distance() {
        let mut m = good_map();
        m.insert("port".into(), "not a port".into());
        let config = config_from_map(&m);
        // validate(&config) — oops, someone deleted this line in a refactor
        let _ = bind_address(&config);
    }
}
