//! Bounded, styled log with a stable scrolled position.
use crate::{Canvas, Rect, Role, Viewport};
use std::collections::VecDeque;

/// Bounded streaming log. Scrolled views track existing records during eviction.
pub struct Log {
    records: VecDeque<(String, Role)>,
    capacity: usize,
    limit: usize,
    behind: usize,
}
impl Log {
    /// Bound both record count and individual UTF-8 byte lengths.
    pub fn new(capacity: usize, limit: usize) -> Self {
        Self {
            records: VecDeque::new(),
            capacity,
            limit,
            behind: 0,
        }
    }
    /// Append a sanitized record. Oversize records are rejected without eviction.
    pub fn push(&mut self, line: &str, role: Role) -> bool {
        if self.capacity == 0 || line.len() > self.limit {
            return false;
        }
        if self.records.len() == self.capacity {
            self.records.pop_front();
        }
        self.records.push_back((crate::plain(line), role));
        if self.behind != 0 {
            self.behind = self.behind.saturating_add(1).min(self.records.len() - 1)
        }
        true
    }
    /// Negative scroll moves into the past. Return to the end to resume following.
    pub fn scroll(&mut self, delta: isize, height: usize) {
        self.behind = self
            .behind
            .saturating_add_signed(delta.saturating_neg())
            .min(self.records.len().saturating_sub(height.max(1)))
    }
    /// Draw only the visible window, preserving the newest visible record on resize.
    pub fn paint(&self, c: &mut Canvas, a: Rect) {
        let offset = self
            .records
            .len()
            .saturating_sub(self.behind)
            .saturating_sub(a.height.into());
        c.rows(a, Viewport { offset }, self.records.len(), |c, i, r| {
            let (s, role) = &self.records[i];
            c.label(r, s, *role)
        })
    }
}
