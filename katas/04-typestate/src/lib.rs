//! Kata 04 — Typestate: Make Wrong Sequences Uncompilable
//!
//! A database session with a protocol: connect → authenticate → query.
//! The current design tracks the state in a *runtime* field and enforces
//! the protocol with panics. Misuse compiles beautifully and explodes
//! in production at 3am.
//!
//! (No real I/O here — connection and auth are simulated — because the
//! kata is about the protocol, not the plumbing.)

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum State {
    Disconnected,
    Connected,
    Authenticated,
}

pub struct Session {
    state: State,
    addr: String,
    user: Option<String>,
    queries_run: u32,
}

impl Session {
    pub fn new(addr: &str) -> Self {
        Session {
            state: State::Disconnected,
            addr: addr.to_string(),
            user: None,
            queries_run: 0,
        }
    }

    pub fn connect(&mut self) {
        assert!(
            self.state == State::Disconnected,
            "connect() called on a session that is already connected"
        );
        // pretend a TCP handshake happened
        self.state = State::Connected;
    }

    pub fn authenticate(&mut self, user: &str, password: &str) -> bool {
        assert!(
            self.state == State::Connected,
            "authenticate() called before connect()"
        );
        if password == "hunter2" {
            self.user = Some(user.to_string());
            self.state = State::Authenticated;
            true
        } else {
            false
        }
    }

    pub fn query(&mut self, sql: &str) -> String {
        assert!(
            self.state == State::Authenticated,
            "query() called before authenticate()"
        );
        self.queries_run += 1;
        format!(
            "[{} as {}] rows for: {}",
            self.addr,
            self.user.as_deref().unwrap_or("?"),
            sql
        )
    }

    pub fn disconnect(&mut self) {
        // callable from any state, resets everything
        self.state = State::Disconnected;
        self.user = None;
    }

    pub fn queries_run(&self) -> u32 {
        self.queries_run
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut s = Session::new("db.internal:5432");
        s.connect();
        assert!(s.authenticate("ada", "hunter2"));
        let rows = s.query("SELECT 1");
        assert!(rows.contains("as ada"));
        assert_eq!(s.queries_run(), 1);
    }

    #[test]
    fn bad_password_stays_unauthenticated() {
        let mut s = Session::new("db.internal:5432");
        s.connect();
        assert!(!s.authenticate("ada", "wrong"));
        // still connected, can retry
        assert!(s.authenticate("ada", "hunter2"));
    }

    /// THE TRAP: this compiles. The protocol lives in comments, asserts,
    /// and the caller's memory. After your refactor, `query` should not
    /// *exist* on a session that isn't authenticated — this test should
    /// be impossible to write.
    #[test]
    #[should_panic(expected = "before authenticate")]
    fn query_before_auth_compiles_then_explodes() {
        let mut s = Session::new("db.internal:5432");
        s.connect();
        let _ = s.query("DROP TABLE users"); // 3am pager incident
    }

    /// Same disease, different symptom.
    #[test]
    #[should_panic(expected = "already connected")]
    fn double_connect_compiles_then_explodes() {
        let mut s = Session::new("db.internal:5432");
        s.connect();
        s.connect();
    }
}
