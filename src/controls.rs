//! Typed interaction state. The host dispatches events and authorizes actions.
use std::collections::{BTreeMap, BTreeSet};

/// A stack of focus rings. Each modal traps traversal until dismissed.
pub struct Focus<T> {
    rings: Vec<(Vec<T>, usize)>,
}

impl<T: Eq> Focus<T> {
    /// Supply only enabled controls, in traversal order.
    pub fn new(items: Vec<T>) -> Self {
        Self {
            rings: vec![(items, 0)],
        }
    }
    /// Focused control, if this layer permits interaction.
    pub fn current(&self) -> Option<&T> {
        let (items, index) = self.rings.last()?;
        items.get(*index)
    }
    /// Select a control in the current scope only.
    pub fn select(&mut self, key: &T) -> bool {
        if let Some((items, index)) = self.rings.last_mut()
            && let Some(at) = items.iter().position(|v| v == key)
        {
            *index = at;
            true
        } else {
            false
        }
    }
    /// Cycle forward or backward with wraparound.
    pub fn cycle(&mut self, backwards: bool) {
        if let Some((items, index)) = self.rings.last_mut()
            && !items.is_empty()
        {
            *index = if backwards {
                (*index + items.len() - 1) % items.len()
            } else {
                (*index + 1) % items.len()
            };
        }
    }
    /// Begin a modal scope.
    pub fn push(&mut self, items: Vec<T>) {
        self.rings.push((items, 0));
    }
    /// Dismiss the top modal without losing the previous focus.
    pub fn pop(&mut self) -> bool {
        if self.rings.len() > 1 {
            self.rings.pop();
            true
        } else {
            false
        }
    }
}

/// Host-defined shortcuts mapping typed keys to messages, with no execution path.
pub type Bindings<K, A> = BTreeMap<K, A>;

/// A single-selection control shared by tabs, menus, radio groups and dropdowns.
pub struct Choice<T> {
    entries: Vec<(T, bool)>,
    index: Option<usize>,
}
impl<T> Choice<T> {
    /// Each tuple contains the value and its enabled flag.
    pub fn new(entries: Vec<(T, bool)>) -> Self {
        let index = entries.iter().position(|v| v.1);
        Self { entries, index }
    }
    /// Selected value. Disabled entries cannot activate.
    pub fn selected(&self) -> Option<&T> {
        Some(&self.entries.get(self.index?)?.0)
    }
    /// Focused index.
    pub fn index(&self) -> Option<usize> {
        self.index
    }
    /// Move once, skipping disabled entries.
    pub fn cycle(&mut self, backwards: bool) {
        let n = self.entries.len();
        if let Some(mut i) = self.index {
            for _ in 0..n {
                i = if backwards {
                    (i + n - 1) % n
                } else {
                    (i + 1) % n
                };
                if self.entries[i].1 {
                    self.index = Some(i);
                    break;
                }
            }
        }
    }
}

/// Expansion state for preorder trees. The application retains the nodes.
pub struct Tree<K> {
    collapsed: BTreeSet<K>,
}
impl<K: Ord> Default for Tree<K> {
    fn default() -> Self {
        Self {
            collapsed: BTreeSet::new(),
        }
    }
}
impl<K: Ord> Tree<K> {
    /// Toggle one persistent key.
    pub fn toggle(&mut self, key: K) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
    }
    /// Skip descendants of a folded node without copying node content.
    pub fn visible<'a, T: 'a>(
        &'a self,
        items: impl Iterator<Item = (usize, &'a K, T)> + 'a,
    ) -> impl Iterator<Item = (usize, bool, T)> + 'a {
        let mut hidden = None;
        items.filter_map(move |(depth, key, item)| {
            if hidden.is_some_and(|n| depth > n) {
                return None;
            }
            let collapsed = self.collapsed.contains(key);
            hidden = collapsed.then_some(depth);
            Some((depth, collapsed, item))
        })
    }
}
