# Kata 02 — Solution walkthrough

## The shape of the fix

```rust
use std::num::{NonZeroU16, NonZeroU32};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(NonZeroU16);          // cannot be 0, cannot exceed 65535

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host(String);              // constructor rejects empty; field private

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tls {
    Disabled,
    Enabled { cert: PathBuf, key: PathBuf },
}

#[derive(Debug, Clone)]
pub struct Config {
    pub host: Host,
    pub port: Port,
    pub tls: Tls,
    pub max_connections: NonZeroU32,
}
```

Count the impossible states this deletes:
- port 0 / port 70000 / port "eight thousand" — unrepresentable
- empty host — unrepresentable
- TLS on without cert or key — unrepresentable (`Enabled` owns both)
- TLS off with dangling cert paths — unrepresentable (`Disabled` owns nothing)
- max_connections ≤ 0 — unrepresentable

## The choke point

```rust
impl TryFrom<RawConfig> for Config {
    type Error = ConfigErrors; // wraps Vec<ConfigError>

    fn try_from(raw: RawConfig) -> Result<Self, Self::Error> {
        let mut errors = Vec::new();

        let host = match Host::parse(&raw.host) { Ok(h) => Some(h), Err(e) => { errors.push(e); None } };
        let port = match Port::parse(&raw.port) { Ok(p) => Some(p), Err(e) => { errors.push(e); None } };
        // ... tls, max_connections likewise ...

        match (host, port, tls, max) {
            (Some(host), Some(port), Some(tls), Some(max)) if errors.is_empty() =>
                Ok(Config { host, port, tls, max_connections: max }),
            _ => Err(ConfigErrors(errors)),
        }
    }
}
```

An error *enum* (`ConfigError::EmptyHost`, `ConfigError::BadPort(String)`,
…) beats `Vec<String>`: callers can match on it, tests can assert on
variants instead of grepping messages, and Display formatting lives in one
place. Model your errors with the same care as your data — they're data.

## Downstream functions collapse

```rust
pub fn bind_address(config: &Config) -> String {
    format!("{}:{}", config.host, config.port)   // impl Display for both
}

pub fn tls_summary(config: &Config) -> String {
    match &config.tls {
        Tls::Disabled => "tls off".into(),
        Tls::Enabled { cert, key } => format!("tls on (cert: {}, key: {})", cert.display(), key.display()),
    }
}
```

No parsing. No `expect`. No "safe because validated earlier". The function
signature *is* the proof of validation: if you hold a `Config`, it parsed.
The trap test can't be written anymore — `bind_address` won't take a
`RawConfig`, and you can't forge a `Config` because the newtype fields
went through constructors.

## Where this idea lives in your world

- Your interpreter: the lexer/parser is exactly this boundary. Tokens and
  AST nodes are "proof-carrying" types; nothing past the parser should
  ever re-check "is this identifier empty".
- CLI tools: `clap` hands you strings; parse them into real types in one
  place at the top of `main`, and the rest of the program breathes typed air.
- The general law: **richness at the boundary, trust in the core.** Parse
  hard once at the edge; everything inside operates on types that cannot
  lie. This same boundary shows up again in Kata 05/06, where the "core"
  representation changes for performance but keeps the guarantees.
