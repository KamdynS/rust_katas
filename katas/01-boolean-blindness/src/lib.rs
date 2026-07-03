//! Kata 01 — Boolean Blindness & Primitive Obsession
//!
//! This module WORKS. All tests pass. It is also a minefield.
//!
//! Your mission (see README.md): refactor the types so the minefield
//! becomes impossible to step on — without changing behavior.

/// A user account. Every field is a primitive. Nothing stops nonsense.
pub struct User {
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub email_verified: bool,
    pub active: bool,
    pub banned: bool,
    /// Empty string means "not banned". Sure hope everyone remembers that.
    pub ban_reason: String,
}

/// Two Strings, two bools. Call sites are unreadable and unswappable-proof.
/// Quick: does `register(a, b, true, false)` verify the email or grant admin?
pub fn register(name: String, email: String, is_admin: bool, email_verified: bool) -> User {
    User {
        name,
        email,
        is_admin,
        email_verified,
        active: true,
        banned: false,
        ban_reason: String::new(),
    }
}

/// `active` and `banned` are independent bools, so `active && banned`
/// is representable — and this function will happily produce it.
pub fn set_status(user: &mut User, active: bool, banned: bool, ban_reason: &str) {
    user.active = active;
    user.banned = banned;
    user.ban_reason = ban_reason.to_string();
}

pub fn can_post(user: &User) -> bool {
    user.active && !user.banned && (user.email_verified || user.is_admin)
}

pub fn describe(user: &User) -> String {
    let role = if user.is_admin { "admin" } else { "member" };
    let status = if user.banned {
        format!("banned ({})", user.ban_reason)
    } else if user.active {
        "active".to_string()
    } else {
        "deactivated".to_string()
    };
    format!("{} <{}> — {} — {}", user.name, user.email, role, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_without_verified_email_can_post() {
        let user = register("Ada".into(), "ada@example.com".into(), true, false);
        assert!(can_post(&user));
    }

    #[test]
    fn banned_user_cannot_post() {
        let mut user = register("Bob".into(), "bob@example.com".into(), false, true);
        set_status(&mut user, false, true, "spam");
        assert!(!can_post(&user));
        assert!(describe(&user).contains("banned (spam)"));
    }

    /// THE TRAP. The arguments are swapped — name and email, admin and
    /// verified — and it compiles without a whisper of complaint.
    /// After your refactor, this test should FAIL TO COMPILE.
    /// (When it does: congratulations, delete it.)
    #[test]
    fn the_swap_trap_compiles_and_is_wrong() {
        let user = register("ada@example.com".into(), "Ada".into(), false, true);
        // We just registered a user named "ada@example.com" with the email
        // "Ada", verified, non-admin. The compiler was fine with all of it.
        assert_eq!(user.name, "ada@example.com"); // "passes" 🙃
    }

    /// THE OTHER TRAP: an impossible state, constructed with total ease.
    /// After your refactor, this state should be UNREPRESENTABLE.
    #[test]
    fn active_and_banned_at_the_same_time() {
        let mut user = register("Eve".into(), "eve@example.com".into(), false, true);
        set_status(&mut user, true, true, "");
        // Active AND banned, with an empty ban reason. What does this mean?
        // Nobody knows. But the type system allowed it, so prod will find out.
        assert!(user.active && user.banned);
    }
}
