use std::collections::HashMap;

/// Custom error for pattern matching
#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Pattern error: {}", self.0)
    }
}

impl std::error::Error for Error {}

/// State in the DFA
#[derive(Clone)]
enum State {
    Literal(char),
    Whitespace, // for \s*, can loop back
    Match,
}

/// Compiled pattern DFA
#[derive(Clone)]
pub struct Regex {
    states: Vec<State>,
    current_state: usize,
}

impl Regex {
    /// Create a new regex from pattern
    pub fn new(pattern: &str) -> Result<Self, Error> {
        let mut states = Vec::new();
        let chars: Vec<char> = pattern.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '\\' {
                i += 1;
                if i >= chars.len() {
                    return Err(Error("Incomplete escape".to_string()));
                }
                match chars[i] {
                    's' => {
                        // \s, but since followed by *, handle as \s*
                        if i + 1 < chars.len() && chars[i + 1] == '*' {
                            states.push(State::Whitespace);
                            i += 1;
                        } else {
                            return Err(Error("Unsupported escape".to_string()));
                        }
                    }
                    '(' => states.push(State::Literal('(')),
                    ')' => states.push(State::Literal(')')),
                    _ => return Err(Error(format!("Unsupported escape: \\{}", chars[i]))),
                }
            } else {
                states.push(State::Literal(chars[i]));
            }
            i += 1;
        }
        states.push(State::Match);

        Ok(Regex {
            states,
            current_state: 0,
        })
    }

    /// Check if the pattern matches anywhere in the text
    pub fn is_match(&self, text: &str) -> bool {
        let bytes = text.as_bytes();
        let mut pos = 0;

        while pos < bytes.len() {
            if self.match_at(bytes, pos) {
                return true;
            }
            pos += 1;
        }
        false
    }

    /// Check if matches starting at position
    fn match_at(&self, bytes: &[u8], mut pos: usize) -> bool {
        let mut state_idx = 0;

        while state_idx < self.states.len() && pos < bytes.len() {
            match &self.states[state_idx] {
                State::Literal(c) => {
                    if bytes[pos] as char == *c {
                        pos += 1;
                        state_idx += 1;
                    } else {
                        return false;
                    }
                }
                State::Whitespace => {
                    // Skip whitespace
                    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                    state_idx += 1;
                }
                State::Match => return true,
            }
        }
        matches!(self.states.get(state_idx), Some(State::Match))
    }
}