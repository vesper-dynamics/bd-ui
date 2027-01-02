//! Terminal adapter for shared, renderer-neutral command metadata.
use crate::{Canvas, FilterError, Query, Rect, Role, State, Viewport};

/// A command menu derived from the renderer-neutral registry. The menu borrows
/// the current registry, ranks visible labels and never returns disabled intents.
pub struct CommandMenu<'a, A> {
    registry: &'a crate::command::Registry<A>,
    indices: Vec<usize>,
    cursor: usize,
}
impl<'a, A: Copy + Eq> CommandMenu<'a, A> {
    /// Filter commands by label. Disabled entries remain visible.
    pub fn try_new(
        registry: &'a crate::command::Registry<A>,
        filter: &str,
    ) -> Result<Self, FilterError> {
        let query = Query::parse(filter).map_err(FilterError::Invalid)?;
        let mut ranked: Vec<_> = registry
            .entries()
            .iter()
            .enumerate()
            .filter_map(|(i, c)| query.find(c.label).map(|h| (h.cost, i)))
            .collect();
        ranked.sort_unstable();
        let indices: Vec<_> = ranked.into_iter().map(|(_, i)| i).collect();
        let cursor = indices
            .iter()
            .position(|&i| registry.entries()[i].availability.can_activate())
            .unwrap_or(0);
        Ok(Self {
            registry,
            indices,
            cursor,
        })
    }
    /// Move over enabled items only.
    pub fn cycle(&mut self, back: bool) {
        let n = self.indices.len();
        for _ in 0..n {
            self.cursor = (self.cursor + if back { n - 1 } else { 1 }) % n;
            if self.registry.entries()[self.indices[self.cursor]]
                .availability
                .can_activate()
            {
                break;
            }
        }
    }
    /// Resolve the selected intent through the same registry as shortcuts.
    pub fn selected(&self) -> Option<A> {
        self.registry.activate(
            self.registry
                .entries()
                .get(*self.indices.get(self.cursor)?)?
                .action,
        )
    }
    /// Paint visible rows only; display shortcut conflicts or disabled states in the host.
    pub fn paint(&self, canvas: &mut Canvas, area: Rect) {
        let view = Viewport {
            offset: self.cursor.saturating_sub(usize::from(area.height) / 2),
        };
        canvas.rows(area, view, self.indices.len(), |c, i, r| {
            let cmd = &self.registry.entries()[self.indices[i]];
            let ready = cmd.availability.can_activate();
            let mark = if i == self.cursor && ready { ">" } else { " " };
            let key = cmd
                .shortcut
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default();
            c.label(
                r,
                &format!("{mark} {key:8} {}", cmd.label),
                State {
                    focused: i == self.cursor && ready,
                    disabled: !ready,
                    ..Default::default()
                }
                .role(Role::Body),
            );
        });
    }
}
