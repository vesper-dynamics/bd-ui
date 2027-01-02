//! Renderer-independent command metadata and shortcut dispatch. No command executes here.
use std::collections::BTreeMap;

/// Whether a deliberate user activation can produce an intent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Availability {
    /// Action is currently permitted by the caller.
    Ready,
    /// Action cannot be invoked now.
    Disabled,
    /// An invocation is already in flight.
    Busy,
}
impl Availability {
    /// Whether an intent may be returned.
    pub const fn can_activate(self) -> bool {
        matches!(self, Self::Ready)
    }
}

/// Explicit shortcut modifiers. Hosts must not convert paste or composition to shortcuts.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Modifiers {
    /// Control.
    pub ctrl: bool,
    /// Alt.
    pub alt: bool,
    /// Shift.
    pub shift: bool,
    /// Platform Super/Command.
    pub super_key: bool,
}

/// One normalized key and its modifiers.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Chord {
    /// Lowercase key name, e.g. "s", "enter", "f2".
    pub key: String,
    /// Modifier combination.
    pub modifiers: Modifiers,
}
impl Chord {
    /// Construct a bounded, normalized key. Whitespace is represented as "space".
    pub fn new(key: &str, modifiers: Modifiers) -> Option<Self> {
        if key.is_empty()
            || key.len() > 32
            || key.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return None;
        }
        Some(Self {
            key: key.to_lowercase(),
            modifiers,
        })
    }
}

impl std::fmt::Display for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (enabled, label) in [
            (self.modifiers.ctrl, "Ctrl"),
            (self.modifiers.alt, "Alt"),
            (self.modifiers.shift, "Shift"),
            (self.modifiers.super_key, "Super"),
        ] {
            if enabled {
                write!(f, "{label}+")?;
            }
        }
        if self.key == "space" {
            write!(f, "Space")
        } else {
            write!(f, "{}", self.key.to_uppercase())
        }
    }
}

/// Reusable action metadata. IDs are typed messages, not executable strings.
#[derive(Clone, Debug)]
pub struct Command<A> {
    /// Stable action identity.
    pub action: A,
    /// Label for menus and accessibility.
    pub label: &'static str,
    /// Explanatory help.
    pub description: &'static str,
    /// Present availability; callers must recheck at actual execution.
    pub availability: Availability,
    /// Optional default or user-selected shortcut.
    pub shortcut: Option<Chord>,
}

/// Binding collisions are rejected atomically.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryError {
    /// A typed action was registered twice.
    DuplicateAction,
    /// A shortcut is already assigned to another action.
    DuplicateShortcut,
    /// No action with that identity is registered.
    UnknownAction,
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DuplicateAction => "action is already registered",
            Self::DuplicateShortcut => "shortcut is already assigned",
            Self::UnknownAction => "action is not registered",
        })
    }
}
impl std::error::Error for RegistryError {}

/// One registry per interaction scope. Modal scopes use separate registries.
pub struct Registry<A> {
    entries: Vec<Command<A>>,
    shortcuts: BTreeMap<Chord, A>,
}
impl<A> Default for Registry<A> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            shortcuts: BTreeMap::new(),
        }
    }
}
impl<A: Copy + Eq> Registry<A> {
    /// Validate all bindings before exposing a registry.
    pub fn try_new(entries: Vec<Command<A>>) -> Result<Self, RegistryError> {
        let mut result = Self {
            entries: Vec::new(),
            shortcuts: BTreeMap::new(),
        };
        for entry in entries {
            if result.entries.iter().any(|e| e.action == entry.action) {
                return Err(RegistryError::DuplicateAction);
            }
            if let Some(key) = &entry.shortcut
                && result.shortcuts.insert(key.clone(), entry.action).is_some()
            {
                return Err(RegistryError::DuplicateShortcut);
            }
            result.entries.push(entry);
        }
        Ok(result)
    }
    /// Declaration order for menus, command palettes and settings.
    pub fn entries(&self) -> &[Command<A>] {
        &self.entries
    }
    /// Change availability without rebuilding shortcuts.
    pub fn set_availability(
        &mut self,
        action: A,
        value: Availability,
    ) -> Result<(), RegistryError> {
        self.entries
            .iter_mut()
            .find(|e| e.action == action)
            .ok_or(RegistryError::UnknownAction)?
            .availability = value;
        Ok(())
    }
    /// Rebind atomically; passing None removes a shortcut. Invalid conflicts leave the old binding intact.
    pub fn bind(&mut self, action: A, key: Option<Chord>) -> Result<(), RegistryError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.action == action)
            .ok_or(RegistryError::UnknownAction)?;
        if key
            .as_ref()
            .and_then(|k| self.shortcuts.get(k))
            .is_some_and(|&other| other != action)
        {
            return Err(RegistryError::DuplicateShortcut);
        }
        if let Some(old) = entry.shortcut.take() {
            self.shortcuts.remove(&old);
        }
        if let Some(key) = &key {
            self.shortcuts.insert(key.clone(), action);
        }
        entry.shortcut = key;
        Ok(())
    }
    /// Resolve a direct menu/button selection against *current* availability.
    pub fn activate(&self, action: A) -> Option<A> {
        self.entries
            .iter()
            .find(|e| e.action == action && e.availability.can_activate())
            .map(|e| e.action)
    }
    /// Resolve a deliberate shortcut. Repeated, paste and composed input must be rejected by host adapters.
    pub fn shortcut(&self, key: &Chord) -> Option<A> {
        self.activate(*self.shortcuts.get(key)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(c: &str) -> Chord {
        Chord::new(
            c,
            Modifiers {
                ctrl: true,
                ..Default::default()
            },
        )
        .unwrap()
    }
    fn entry(action: u8, k: &str) -> Command<u8> {
        Command {
            action,
            label: "Synthetic",
            description: "No effect",
            availability: Availability::Ready,
            shortcut: Some(key(k)),
        }
    }
    #[test]
    fn rebinding_conflicts_and_disabled_intents_are_safe() {
        assert!(matches!(
            Registry::try_new(vec![entry(1, "a"), entry(2, "a")]),
            Err(RegistryError::DuplicateShortcut)
        ));
        let mut r = Registry::try_new(vec![entry(1, "a"), entry(2, "b")]).unwrap();
        assert_eq!(
            r.bind(1, Some(key("b"))),
            Err(RegistryError::DuplicateShortcut)
        );
        assert_eq!(r.shortcut(&key("a")), Some(1));
        r.bind(1, Some(key("c"))).unwrap();
        assert_eq!(r.shortcut(&key("a")), None);
        r.set_availability(1, Availability::Busy).unwrap();
        assert_eq!(r.shortcut(&key("c")), None);
        assert_eq!(r.activate(1), None);
        r.set_availability(1, Availability::Ready).unwrap();
        assert_eq!(r.shortcut(&key("C")), Some(1));
    }
}
