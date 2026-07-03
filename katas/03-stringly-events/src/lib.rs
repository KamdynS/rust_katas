//! Kata 03 — Stringly-Typed Events
//!
//! A game event system (you've written Bevy — you've seen the real
//! version of this). Events have a `kind` string and a grab-bag of
//! string fields. Typos are silently ignored. Missing fields become
//! defaults. Adding a new event kind updates nothing anywhere.
//!
//! This is dynamic typing, hand-rolled, without the ergonomics.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Event {
    pub kind: String,
    pub data: HashMap<String, String>,
}

impl Event {
    pub fn new(kind: &str) -> Self {
        Event { kind: kind.to_string(), data: HashMap::new() }
    }
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.data.insert(key.to_string(), value.to_string());
        self
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct GameState {
    pub players: Vec<String>,
    pub health: HashMap<String, i64>,
    pub chat_log: Vec<String>,
}

/// The dispatcher. Every problem in this file lives here.
pub fn process(state: &mut GameState, event: &Event) {
    match event.kind.as_str() {
        "player_joined" => {
            let name = event.data.get("name").cloned().unwrap_or_default();
            state.players.push(name.clone());
            state.health.insert(name, 100);
        }
        "damage" => {
            let target = event.data.get("target").cloned().unwrap_or_default();
            let amount: i64 = event
                .data
                .get("amount")
                .and_then(|a| a.parse().ok())
                .unwrap_or(0); // typo'd or missing amount = 0 damage, silently
            if let Some(hp) = state.health.get_mut(&target) {
                *hp -= amount;
            }
            // unknown target: silently ignored
        }
        "chat" => {
            let from = event.data.get("from").cloned().unwrap_or_default();
            let text = event.data.get("text").cloned().unwrap_or_default();
            state.chat_log.push(format!("{}: {}", from, text));
        }
        // Unknown kind: silently ignored. "playerjoined", "Damage",
        // "player_join" — all vanish without a trace.
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_then_damage() {
        let mut state = GameState::default();
        process(&mut state, &Event::new("player_joined").with("name", "ada"));
        process(
            &mut state,
            &Event::new("damage").with("target", "ada").with("amount", "30"),
        );
        assert_eq!(state.health["ada"], 70);
    }

    #[test]
    fn chat_is_logged() {
        let mut state = GameState::default();
        process(
            &mut state,
            &Event::new("chat").with("from", "ada").with("text", "hi"),
        );
        assert_eq!(state.chat_log, vec!["ada: hi"]);
    }

    /// THE TRAP: three separate bugs, zero errors.
    /// After your refactor, none of these should be constructible.
    #[test]
    fn typos_are_silently_swallowed() {
        let mut state = GameState::default();
        process(&mut state, &Event::new("player_joined").with("name", "ada"));

        // Bug 1: misspelled event kind — event vanishes.
        process(
            &mut state,
            &Event::new("damage!").with("target", "ada").with("amount", "30"),
        );
        // Bug 2: misspelled field key — damage becomes 0.
        process(
            &mut state,
            &Event::new("damage").with("target", "ada").with("amount ", "30"),
        );
        // Bug 3: amount isn't a number — damage becomes 0.
        process(
            &mut state,
            &Event::new("damage").with("target", "ada").with("amount", "thirty"),
        );

        // Ada took three hits and has full health. Ship it.
        assert_eq!(state.health["ada"], 100);
    }
}
