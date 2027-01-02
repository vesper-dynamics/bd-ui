//! Persistent split geometry. Keep one tree across redraws and resolve it for the
//! current screen. Collapsing or maximizing never changes the underlying ratios.
use crate::{Direction, Position, Rect, Split, Target};

/// A pane or a divider with its two children. Use unique IDs for both kinds.
pub enum Panes<K> {
    /// Application-owned content.
    Leaf(K),
    /// A one-cell resize handle.
    Branch {
        /// Divider identity.
        id: K,
        /// Orientation, preferred ratio and minimum extent.
        split: Split,
        /// Left or upper subtree.
        first: Box<Self>,
        /// Right or lower subtree.
        second: Box<Self>,
    },
}
/// Resolved geometry of visible panes and dividers.
pub struct PanePlan<K> {
    /// Focusable panes in traversal order.
    pub panes: Vec<Target<K>>,
    /// Dividers with the parent rectangle used during dragging.
    pub handles: Vec<(Target<K>, Rect)>,
}
impl<K: Eq + Copy> Panes<K> {
    /// Pair subtrees under a divider.
    pub fn with_split(self, id: K, split: Split, other: Self) -> Self {
        Self::Branch {
            id,
            split,
            first: Box::new(self),
            second: Box::new(other),
        }
    }
    fn visible(&self, hidden: &[K], zoom: Option<K>) -> bool {
        match self {
            Self::Leaf(id) => zoom.map_or_else(|| !hidden.contains(id), |z| z == *id),
            Self::Branch { first, second, .. } => {
                first.visible(hidden, zoom) || second.visible(hidden, zoom)
            }
        }
    }
    /// Lay out the visible leaves. A zoomed leaf overrides collapsed state.
    pub fn resolve(&self, a: Rect, hidden: &[K], zoom: Option<K>) -> PanePlan<K> {
        let mut plan = PanePlan {
            panes: vec![],
            handles: vec![],
        };
        self.visit(a, hidden, zoom, &mut plan);
        plan
    }
    fn visit(&self, a: Rect, hidden: &[K], zoom: Option<K>, plan: &mut PanePlan<K>) {
        if a.is_empty() {
            return;
        }
        match self {
            Self::Leaf(id) => {
                if self.visible(hidden, zoom) {
                    plan.panes.push(Target::new(*id, a))
                }
            }
            Self::Branch {
                id,
                split,
                first,
                second,
            } => match (first.visible(hidden, zoom), second.visible(hidden, zoom)) {
                (true, true) => {
                    let [l, h, r] = split.areas(a);
                    plan.handles.push((Target::new(*id, h), a));
                    first.visit(l, hidden, zoom, plan);
                    second.visit(r, hidden, zoom, plan);
                }
                (true, false) => first.visit(a, hidden, zoom, plan),
                (false, true) => second.visit(a, hidden, zoom, plan),
                _ => {}
            },
        }
    }
    /// Adjust a captured handle relative to its resolved parent, even outside the pane.
    pub fn drag(&mut self, key: K, plan: &PanePlan<K>, pos: Position) -> bool {
        let Self::Branch {
            id,
            split,
            first,
            second,
        } = self
        else {
            return false;
        };
        if *id != key {
            return first.drag(key, plan, pos) || second.drag(key, plan, pos);
        }
        let Some((_, a)) = plan.handles.iter().find(|(h, _)| h.id == key) else {
            return false;
        };
        match split.direction {
            Direction::Horizontal => split.drag(pos.x.saturating_sub(a.x), a.width),
            Direction::Vertical => split.drag(pos.y.saturating_sub(a.y), a.height),
        }
        true
    }
}
