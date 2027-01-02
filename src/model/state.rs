//! Small renderer-neutral state models for virtual controls, streams and settings drafts.
use std::{collections::VecDeque, ops::Range};

/// A virtualized view over an externally owned source. Never allocates per row.
#[derive(Debug, Clone, Copy, Default)]
pub struct VirtualRows {
    count: usize,
    visible: usize,
    offset: usize,
    selected: Option<usize>,
}
impl VirtualRows {
    /// Update source size and available viewport height, clamping old positions.
    pub fn layout(&mut self, count: usize, visible: usize) {
        self.count = count;
        self.visible = visible;
        self.selected = self.selected.filter(|&i| i < count);
        self.offset = self.offset.min(count.saturating_sub(visible));
    }
    /// Range of rows to measure or paint; independent of source size.
    pub fn range(&self) -> Range<usize> {
        self.offset..self.offset.saturating_add(self.visible).min(self.count)
    }
    /// Scroll without changing selection.
    pub fn scroll(&mut self, delta: isize) {
        self.offset = self
            .offset
            .saturating_add_signed(delta)
            .min(self.count.saturating_sub(self.visible));
    }
    /// Deliberately select a row, revealing it if necessary.
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.count {
            return false;
        }
        self.selected = Some(index);
        if index < self.offset {
            self.offset = index;
        } else if self.visible > 0 && index >= self.offset.saturating_add(self.visible) {
            self.offset = index + 1 - self.visible;
        }
        true
    }
    /// Selected row in the current source revision.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    /// Clear selection when the source order changes. Caller resolves stable domain identity.
    pub fn clear_selection(&mut self) {
        self.selected = None;
    }
    /// Step selection with clamping.
    pub fn step(&mut self, delta: isize) {
        if self.count > 0 {
            self.select(
                self.selected
                    .unwrap_or(0)
                    .saturating_add_signed(delta)
                    .min(self.count - 1),
            );
        }
    }
}

/// A bounded stream of caller-provided rows. Old rows are evicted and loss is visible.
pub struct Stream<T> {
    rows: VecDeque<T>,
    capacity: usize,
    dropped: u64,
}
impl<T> Stream<T> {
    /// Keep at most this many rows; source must separately bound each row's content.
    pub fn new(capacity: usize) -> Self {
        Self {
            rows: VecDeque::new(),
            capacity,
            dropped: 0,
        }
    }
    /// Append a row without silently growing memory. No logging or I/O occurs.
    pub fn push(&mut self, row: T) {
        if self.capacity == 0 {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        if self.rows.len() == self.capacity {
            self.rows.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.rows.push_back(row);
    }
    /// Current rows in input order.
    pub fn rows(&self) -> &VecDeque<T> {
        &self.rows
    }
    /// Count of rows displaced by the bound.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
}

/// Local settings edit transaction. Changes do not persist, and must be explicitly accepted.
pub struct Draft<T> {
    original: T,
    working: T,
}
impl<T: Clone + PartialEq> Draft<T> {
    /// Start from the caller's current snapshot.
    pub fn new(value: T) -> Self {
        Self {
            original: value.clone(),
            working: value,
        }
    }
    /// Borrow the pending value.
    pub fn value(&self) -> &T {
        &self.working
    }
    /// Update the pending value only.
    pub fn edit(&mut self, value: T) {
        self.working = value;
    }
    /// Whether the draft differs from its source.
    pub fn is_dirty(&self) -> bool {
        self.working != self.original
    }
    /// Cancel all pending changes.
    pub fn cancel(&mut self) {
        self.working = self.original.clone();
    }
    /// Return the pending value only if the source still matches the baseline.
    /// The host validates and persists it, then starts a new draft from the confirmed result.
    pub fn proposed(&self, current: &T) -> Option<&T> {
        (current == &self.original && self.is_dirty()).then_some(&self.working)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn million_rows_stay_virtual_and_stream_loss_is_visible() {
        let mut view = VirtualRows::default();
        view.layout(1_000_000, 30);
        assert!(view.select(999_999));
        assert_eq!(view.range(), 999_970..1_000_000);
        view.layout(2, 30);
        assert_eq!(view.selected(), None);
        assert_eq!(view.range(), 0..2);
        let mut stream = Stream::new(3);
        for i in 0..20 {
            stream.push(i);
        }
        assert_eq!(
            stream.rows().iter().copied().collect::<Vec<_>>(),
            [17, 18, 19]
        );
        assert_eq!(stream.dropped(), 17);
    }
    #[test]
    fn draft_conflicts_cannot_overwrite_newer_settings() {
        let mut draft = Draft::new(false);
        draft.edit(true);
        assert_eq!(draft.proposed(&true), None);
        assert_eq!(draft.proposed(&false), Some(&true));
        draft.cancel();
        assert!(!draft.is_dirty());
    }
}

/// Local drag payload: stable source identity and the view revision it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drag<K> {
    /// Host-provided identity, not a path or execution authority.
    pub source: K,
    /// Host revision; changes invalidate outstanding drags.
    pub revision: u64,
}
/// An explicit destination proposal for the host to validate and apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropIntent<K> {
    /// Source identity.
    pub source: K,
    /// Destination identity.
    pub target: K,
}
impl<K: Eq + Clone> Drag<K> {
    /// Reject stale or self-targeting drops. After applying, the host advances
    /// its revision so a replay cannot operate on the new order.
    pub fn drop_on(&self, target: K, current_revision: u64) -> Option<DropIntent<K>> {
        (self.revision == current_revision && self.source != target).then(|| DropIntent {
            source: self.source.clone(),
            target,
        })
    }
}

#[test]
fn drag_proposals_reject_self_and_stale_revisions() {
    let drag = Drag {
        source: 1,
        revision: 4,
    };
    assert_eq!(drag.drop_on(1, 4), None);
    assert_eq!(drag.drop_on(2, 5), None);
    assert_eq!(
        drag.drop_on(2, 4),
        Some(DropIntent {
            source: 1,
            target: 2
        })
    );
}
