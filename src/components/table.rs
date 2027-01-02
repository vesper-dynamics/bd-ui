//! Keyed, refreshable search results. No terminal or sampling policy.
use crate::FilterError;
use bd_search::Query;
use unicode_segmentation::UnicodeSegmentation;

/// A display identity keeps focus across refreshes. It grants no authority.
pub trait Row {
    /// Unique within one snapshot.
    type Key: Eq;
    /// A cheap, owned focus hint.
    fn key(&self) -> Self::Key;
    /// Compare with a focus hint. Override to avoid allocating keys during a refresh.
    fn has_key(&self, key: &Self::Key) -> bool {
        &self.key() == key
    }

    /// Search only the visible field that the host wants to highlight.
    fn text(&self) -> &str;
}

/// Ranked projection of a host-bounded snapshot, with stable input-order ties.
pub struct Table<T> {
    rows: Vec<T>,
    order: Vec<usize>,
    cursor: usize,
    query: String,
    filter: Result<Query, FilterError>,
}

impl<T: Row> Table<T> {
    /// Start with an unfiltered snapshot in host order.
    pub fn new(rows: Vec<T>) -> Self {
        Self {
            order: (0..rows.len()).collect(),
            rows,
            cursor: 0,
            query: String::new(),
            filter: Query::parse("").map_err(FilterError::Invalid),
        }
    }

    /// Replace the snapshot and retain focus by key if possible.
    pub fn replace(&mut self, rows: Vec<T>) {
        let key = self.selected().map(Row::key);
        self.rows = rows;
        self.rank(key);
    }

    /// Reorder the snapshot without resampling. For nonempty queries,
    /// relevance comes first and this order resolves ties.
    pub fn sort_by(&mut self, cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
        let key = self.selected().map(Row::key);
        self.rows.sort_by(cmp);
        self.rank(key);
    }

    fn rank(&mut self, key: Option<T::Key>) {
        self.order.clear();
        if let Ok(q) = &self.filter {
            if self.query.is_empty() {
                self.order.extend(0..self.rows.len());
            } else {
                let mut hits: Vec<_> = self
                    .rows
                    .iter()
                    .enumerate()
                    .filter_map(|(i, r)| q.find(r.text()).map(|hit| (hit.cost, i)))
                    .collect();
                hits.sort_unstable();
                self.order.extend(hits.into_iter().map(|(_, i)| i));
            }
        }
        self.cursor = 0;
        if let Some(key) = key {
            self.focus(&key);
        }
    }

    /// Return to a visible row by key without changing the query.
    /// A missing key leaves the current focus untouched.
    pub fn focus(&mut self, key: &T::Key) -> bool {
        if let Some(pos) = self.order.iter().position(|&i| self.rows[i].has_key(key)) {
            self.cursor = pos;
            true
        } else {
            false
        }
    }

    /// Invalid expressions and rejected pastes cannot silently broaden results.
    pub fn set_query(&mut self, text: &str) {
        self.filter = if text.len() > 1024 || crate::plain(text) != text {
            Err(FilterError::Rejected)
        } else {
            self.query = text.to_owned();
            Query::parse(text).map_err(FilterError::Invalid)
        };
        self.rank(None);
    }

    /// Append one printable key or a complete paste.
    pub fn insert(&mut self, text: &str) {
        if text.len() > 1024 {
            self.set_query(text);
        } else {
            self.set_query(&format!("{}{text}", self.query));
        }
    }

    /// Remove the last grapheme and recompute matches.
    pub fn backspace(&mut self) {
        let end = self
            .query
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i);
        self.query.truncate(end);
        self.filter = Query::parse(&self.query).map_err(FilterError::Invalid);
        self.rank(None);
    }

    /// Current editable expression.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Compiled query for rendering highlights, or why the expression is unusable.
    pub fn filter(&self) -> Result<&Query, FilterError> {
        self.filter.as_ref().map_err(|e| *e)
    }

    /// Number of matches in this snapshot.
    pub fn count(&self) -> usize {
        self.order.len()
    }

    /// All rows in host order, before ranking.
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    /// Move by a signed count, clamped at either end.
    pub fn move_by(&mut self, delta: isize) {
        self.cursor = self
            .cursor
            .saturating_add_signed(delta)
            .min(self.count().saturating_sub(1));
    }

    /// One-based position within the matches, or zero when empty.
    pub fn position(&self) -> usize {
        if self.order.is_empty() {
            0
        } else {
            self.cursor + 1
        }
    }

    /// The focused record, if any.
    pub fn selected(&self) -> Option<&T> {
        self.order.get(self.cursor).map(|&i| &self.rows[i])
    }

    /// A centered window of rows with focus flags.
    pub fn visible(&self, height: usize) -> impl Iterator<Item = (&T, bool)> {
        let first = self
            .cursor
            .saturating_sub(height / 2)
            .min(self.count().saturating_sub(height));
        self.order
            .iter()
            .enumerate()
            .skip(first)
            .take(height)
            .map(|(n, &i)| (&self.rows[i], n == self.cursor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    impl Row for &'static str {
        type Key = Self;
        fn key(&self) -> Self {
            self
        }
        fn text(&self) -> &str {
            self
        }
    }
    #[test]
    fn rank_then_restore_by_key() {
        let mut table = Table::new(vec!["somebody", "sb", "other"]);
        table.set_query("sb");
        assert_eq!(table.selected(), Some(&"sb"));
        table.move_by(100);
        table.replace(vec!["somebody", "sb", "sub"]);
        assert_eq!(table.visible(1).next(), Some((&"somebody", true)));
        table.replace(vec!["other"]);
        assert_eq!(table.position(), 0);
    }
    #[test]
    fn edits_do_not_activate_a_hidden_result() {
        let mut table = Table::new(vec!["abc"]);
        table.insert("a👩‍💻");
        table.backspace();
        assert_eq!(table.query(), "a");
        for bad in ["\nq", "re:[", &"a".repeat(1025)] {
            table.set_query(bad);
            assert!(table.filter().is_err() && table.selected().is_none());
        }
    }
}
