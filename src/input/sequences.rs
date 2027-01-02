//! Multi-key shortcuts within one input mode. Single chords belong to `command`.

/// Why a key sequence could not be bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SequenceError {
    /// The sequence has no keys.
    Empty,
    /// One sequence is a prefix of the other.
    Ambiguous,
}
impl std::fmt::Display for SequenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "empty key sequence",
            Self::Ambiguous => "ambiguous key sequence",
        })
    }
}
impl std::error::Error for SequenceError {}

/// Result of one shortcut stroke. Never feed paste payloads to this matcher.
#[derive(Debug, PartialEq, Eq)]
pub enum SequenceMatch<'a, T> {
    /// No binding consumed this key.
    Unbound,
    /// Prefix recognized. Wait for another key or cancel on timeout.
    Prefix,
    /// A complete command to review or dispatch in the host.
    Command(&'a T),
}
/// A small prefix-free table of key sequences, scoped to the active input mode.
pub struct KeySequences<K, T> {
    items: Vec<(Vec<K>, T)>,
    pending: Vec<K>,
}
impl<K, T> Default for KeySequences<K, T> {
    fn default() -> Self {
        Self {
            items: vec![],
            pending: vec![],
        }
    }
}
impl<K: Eq, T> KeySequences<K, T> {
    /// Reject ambiguous prefixes in both directions and empty bindings.
    pub fn bind(&mut self, keys: Vec<K>, command: T) -> Result<(), SequenceError> {
        if keys.is_empty() {
            return Err(SequenceError::Empty);
        }
        if self
            .items
            .iter()
            .any(|(k, _)| k.starts_with(&keys) || keys.starts_with(k))
        {
            return Err(SequenceError::Ambiguous);
        }
        self.items.push((keys, command));
        Ok(())
    }
    /// Abandon a pending prefix after focus loss or a host deadline.
    pub fn cancel(&mut self) {
        self.pending.clear()
    }
    /// Consume a stroke. A mismatch resets the prefix and leaves the last key unbound.
    pub fn press(&mut self, key: K) -> SequenceMatch<'_, T> {
        self.pending.push(key);
        for (keys, command) in &self.items {
            if keys == &self.pending {
                self.pending.clear();
                return SequenceMatch::Command(command);
            }
            if keys.starts_with(&self.pending) {
                return SequenceMatch::Prefix;
            }
        }
        self.pending.clear();
        SequenceMatch::Unbound
    }
}
