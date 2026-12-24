//! Spatial navigation and pointer capture using the same cells that were painted.
use crate::{Position, Rect};

/// Row-major, equal-weight cells with shared gaps. Remainders go to the last tracks.
/// Empty tracks are omitted. Invalid or oversized track counts return an empty grid.
pub fn grid(area: Rect, cols: u16, rows: u16, gap: u16) -> Vec<Rect> {
    if cols == 0 || rows == 0 || u32::from(cols) * u32::from(rows) > 65536 {
        return vec![];
    }
    let axis = |origin: u16, total: u16, n: u16, i: u16| {
        let gap = gap.min(total / n);
        let free = total - gap * (n - 1);
        let at = |k: u16| (u32::from(free) * u32::from(k) / u32::from(n)) as u16;
        (origin.saturating_add(at(i) + gap * i), at(i + 1) - at(i))
    };
    let mut result = Vec::new();
    for row in 0..rows {
        let (y, h) = axis(area.y, area.height, rows, row);
        for col in 0..cols {
            let (x, w) = axis(area.x, area.width, cols, col);
            if w > 0 && h > 0 {
                result.push(Rect::new(x, y, w, h));
            }
        }
    }
    result
}

/// A visible, enabled control. Later entries paint on top.
#[derive(Clone, Copy, Debug)]
pub struct Target<K> {
    /// Stable application identity.
    pub id: K,
    /// Absolute terminal cells.
    pub bounds: Rect,
    /// Optional parent for unhandled keys.
    pub parent: Option<K>,
}
impl<K> Target<K> {
    /// Root control in a focus scope.
    pub fn new(id: K, bounds: Rect) -> Self {
        Self {
            id,
            bounds,
            parent: None,
        }
    }
    /// Supply the parent in this scope.
    pub fn inside(mut self, parent: K) -> Self {
        self.parent = Some(parent);
        self
    }
}
/// Direction from the focused control.
#[derive(Clone, Copy)]
pub enum Arrow {
    /// Smaller columns.
    Left,
    /// Larger columns.
    Right,
    /// Smaller rows.
    Up,
    /// Larger rows.
    Down,
}
/// Single primary pointer. Wheel uses the hovered control without changing focus.
#[derive(Clone, Copy)]
pub enum PointEvent {
    /// Acquire focus and begin capture.
    Down,
    /// Continue even outside the original bounds.
    Drag,
    /// End capture.
    Up,
    /// Inspect the topmost control.
    Hover,
}

struct Scope<K> {
    targets: Vec<Target<K>>,
    focus: Option<K>,
}
/// Tab order follows layout registration. Modals suspend the entire previous scope.
pub struct Router<K> {
    active: Scope<K>,
    stack: Vec<Scope<K>>,
    capture: Option<K>,
}
impl<K> Default for Router<K> {
    fn default() -> Self {
        Self {
            active: Scope {
                targets: vec![],
                focus: None,
            },
            stack: vec![],
            capture: None,
        }
    }
}
impl<K: Copy + Eq> Router<K> {
    /// Reconcile stable keys after layout or resize. Supply each enabled ID once.
    pub fn layout(&mut self, targets: impl IntoIterator<Item = Target<K>>) {
        let items = &mut self.active.targets;
        items.clear();
        items.extend(targets.into_iter().filter(|t| !t.bounds.is_empty()));
        self.active.focus = self
            .active
            .focus
            .filter(|k| items.iter().any(|t| t.id == *k))
            .or_else(|| items.first().map(|t| t.id));
        self.capture = self.capture.filter(|k| items.iter().any(|t| t.id == *k));
    }
    /// Enter a modal, cancelling any drag.
    pub fn open(&mut self, targets: impl IntoIterator<Item = Target<K>>) {
        self.capture = None;
        self.stack.push(std::mem::replace(
            &mut self.active,
            Scope {
                targets: vec![],
                focus: None,
            },
        ));
        self.layout(targets);
    }
    /// Restore the previous focus if a modal was active.
    pub fn close(&mut self) -> bool {
        let Some(previous) = self.stack.pop() else {
            return false;
        };
        self.active = previous;
        self.cancel();
        true
    }
    /// Currently focused identity.
    pub fn focus(&self) -> Option<K> {
        self.active.focus
    }
    /// Select only visible controls.
    pub fn select(&mut self, id: K) -> bool {
        if !self.active.targets.iter().any(|t| t.id == id) {
            return false;
        }
        self.active.focus = Some(id);
        true
    }
    /// Handle traversal in either direction with wraparound.
    pub fn cycle(&mut self, reverse: bool) {
        let v = &self.active.targets;
        if let Some(i) = v.iter().position(|t| Some(t.id) == self.focus()) {
            self.active.focus = Some(v[(i + if reverse { v.len() - 1 } else { 1 }) % v.len()].id);
        }
    }
    /// Prefer the nearest aligned control in physical cells.
    pub fn navigate(&mut self, arrow: Arrow) {
        let center = |r: Rect| {
            (
                2 * i64::from(r.x) + i64::from(r.width),
                2 * i64::from(r.y) + i64::from(r.height),
            )
        };
        let items = &self.active.targets;
        let Some(start) = items.iter().find(|t| Some(t.id) == self.focus()) else {
            return;
        };
        let (x, y) = center(start.bounds);
        if let Some((_, id)) = items
            .iter()
            .filter_map(|t| {
                let (a, b) = center(t.bounds);
                let (along, across) = match arrow {
                    Arrow::Left => (x - a, b - y),
                    Arrow::Right => (a - x, b - y),
                    Arrow::Up => (y - b, a - x),
                    Arrow::Down => (b - y, a - x),
                };
                (along > 0).then_some((along * along + 4 * across * across, t.id))
            })
            .min_by_key(|pair| pair.0)
        {
            self.active.focus = Some(id);
        }
    }
    /// Bubble a shortcut until consumed. Modal scopes always block application shortcuts.
    /// Deliver paste directly to focus instead, never as a series of shortcuts.
    pub fn dispatch(&self, mut handle: impl FnMut(K) -> bool) -> bool {
        let mut id = self.focus();
        let mut visited = Vec::new();
        for _ in 0..self.active.targets.len() {
            let Some(t) = self.active.targets.iter().find(|t| Some(t.id) == id) else {
                break;
            };
            if visited.contains(&t.id) {
                break;
            }
            visited.push(t.id);
            if handle(t.id) {
                return true;
            }
            id = t.parent;
        }
        !self.stack.is_empty()
    }
    /// Cancel captured motion on focus loss, resize or host handoff.
    pub fn cancel(&mut self) {
        self.capture = None;
    }
    /// Resolve pointer routing. Stray drags and releases have no target.
    pub fn pointer(&mut self, event: PointEvent, p: Position) -> Option<K> {
        match event {
            PointEvent::Up => return self.capture.take(),
            PointEvent::Drag => return self.capture,
            _ => {}
        }
        let hit = self
            .active
            .targets
            .iter()
            .rev()
            .find(|t| t.bounds.contains(p))
            .map(|t| t.id);
        if matches!(event, PointEvent::Down) {
            self.capture = hit;
            if hit.is_some() {
                self.active.focus = hit
            }
        }
        hit
    }
}

/// Result of one shortcut stroke. Never feed paste payloads to this matcher.
#[derive(Debug, PartialEq, Eq)]
pub enum Stroke<'a, T> {
    /// No binding consumed this key.
    Unbound,
    /// Prefix recognized. Wait for another key or cancel on timeout.
    Prefix,
    /// A complete command to review or dispatch in the host.
    Command(&'a T),
}
/// A small prefix-free chord table, scoped to the active input mode.
pub struct Chords<K, T> {
    items: Vec<(Vec<K>, T)>,
    pending: Vec<K>,
}
impl<K, T> Default for Chords<K, T> {
    fn default() -> Self {
        Self {
            items: vec![],
            pending: vec![],
        }
    }
}
impl<K: Eq, T> Chords<K, T> {
    /// Reject ambiguous prefixes in both directions and empty bindings.
    pub fn bind(&mut self, keys: Vec<K>, command: T) -> Result<(), &'static str> {
        if keys.is_empty()
            || self
                .items
                .iter()
                .any(|(k, _)| k.starts_with(&keys) || keys.starts_with(k))
        {
            return Err("empty or ambiguous chord");
        }
        self.items.push((keys, command));
        Ok(())
    }
    /// Abandon a pending prefix after focus loss or a host deadline.
    pub fn cancel(&mut self) {
        self.pending.clear()
    }
    /// Consume a stroke. A mismatch resets the prefix and leaves the last key unbound.
    pub fn press(&mut self, key: K) -> Stroke<'_, T> {
        self.pending.push(key);
        for (keys, command) in &self.items {
            if keys == &self.pending {
                self.pending.clear();
                return Stroke::Command(command);
            }
            if keys.starts_with(&self.pending) {
                return Stroke::Prefix;
            }
        }
        self.pending.clear();
        Stroke::Unbound
    }
}
