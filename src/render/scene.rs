//! Retained modal stack. Dispatch each physical event once to the active state.
use crate::{Canvas, Panel, Position, Rect, render::MAX_SURFACE_CELLS};

/// Why a layer was refused. The scene is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneError {
    /// The panel is empty, oversized or not anchored at its origin.
    Layer,
    /// All layers together exceed four surface budgets.
    Budget,
    /// 32 modals are already open.
    Depth,
    /// No layer has the requested index.
    Missing,
}
impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Layer => "invalid layer",
            Self::Budget => "scene budget exceeded",
            Self::Depth => "modal depth exceeded",
            Self::Missing => "missing layer",
        })
    }
}
impl std::error::Error for SceneError {}

/// Cached image and host-owned focus, selection or model.
pub struct Layer<T> {
    /// Local interaction state.
    pub state: T,
    panel: Panel,
    /// Absolute top left cell.
    pub origin: Position,
    /// Leave underlying cells visible through spaces.
    pub transparent: bool,
    /// Local cursor cell, hidden by default.
    pub cursor: Option<Position>,
}
impl<T> Layer<T> {
    /// Opaque, anchored image. Panel offsets are ignored.
    pub fn new(state: T, panel: Panel, origin: Position) -> Self {
        Self {
            state,
            panel,
            origin,
            transparent: false,
            cursor: None,
        }
    }
    /// Show a cursor relative to this image.
    pub fn with_cursor(mut self, p: Position) -> Self {
        self.cursor = Some(p);
        self
    }
    fn bounds(&self) -> Rect {
        let a = self.panel.buffer.area;
        Rect::new(self.origin.x, self.origin.y, a.width, a.height)
    }
}
/// The base survives every dismissal. Only the last layer accepts input.
pub struct Scene<T> {
    base: Layer<T>,
    stack: Vec<Layer<T>>,
}
impl<T> Scene<T> {
    /// Allocate a scene with an aggregate limit of four surface budgets.
    pub fn try_new(base: Layer<T>) -> Result<Self, SceneError> {
        let scene = Self {
            base,
            stack: vec![],
        };
        scene.check(&scene.base, None)?;
        Ok(scene)
    }
    fn check(&self, l: &Layer<T>, skip: Option<usize>) -> Result<(), SceneError> {
        let b = &l.panel.buffer;
        let n = usize::from(b.area.width) * usize::from(b.area.height);
        if n == 0 || n > MAX_SURFACE_CELLS || n != b.content.len() || b.area.x != 0 || b.area.y != 0
        {
            return Err(SceneError::Layer);
        }
        if let Some(index) = skip {
            let total = self
                .layers()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, v)| v.panel.buffer.content.len())
                .sum::<usize>();
            if total + n > 4 * MAX_SURFACE_CELLS {
                return Err(SceneError::Budget);
            }
        }
        Ok(())
    }
    fn layers(&self) -> impl Iterator<Item = &Layer<T>> {
        std::iter::once(&self.base).chain(&self.stack)
    }
    /// Open a modal. At most 32 simultaneous modals.
    pub fn push(&mut self, l: Layer<T>) -> Result<(), SceneError> {
        if self.stack.len() >= 32 {
            return Err(SceneError::Depth);
        }
        self.check(&l, Some(self.stack.len() + 1))?;
        self.stack.push(l);
        Ok(())
    }
    /// Refresh any layer including the background at index zero.
    pub fn replace(&mut self, index: usize, l: Layer<T>) -> Result<(), SceneError> {
        if index > self.stack.len() {
            return Err(SceneError::Missing);
        }
        self.check(&l, Some(index))?;
        if index == 0 {
            self.base = l
        } else {
            self.stack[index - 1] = l
        }
        Ok(())
    }
    /// Consume one dismissal and return the removed state.
    pub fn pop(&mut self) -> Option<T> {
        self.stack.pop().map(|l| l.state)
    }
    /// Exclusive input recipient.
    pub fn active(&mut self) -> &mut T {
        &mut self.stack.last_mut().unwrap_or(&mut self.base).state
    }
    /// Map a pointer into the top layer. Outside clicks never reach lower layers.
    pub fn hit(&self, p: Position) -> Option<Position> {
        let b = self.stack.last().unwrap_or(&self.base).bounds();
        b.contains(p).then(|| Position::new(p.x - b.x, p.y - b.y))
    }
    /// Resolve only the active caret, clipping to the current viewport.
    pub fn cursor(&self, area: Rect) -> Option<Position> {
        let l = self.stack.last().unwrap_or(&self.base);
        let p = l.cursor?;
        let at = Position::new(l.origin.x.checked_add(p.x)?, l.origin.y.checked_add(p.y)?);
        (area.contains(at) && l.bounds().contains(at)).then_some(at)
    }
    /// Paint into a freshly cleared surface. Reflow with replace on resize.
    pub fn paint(&self, c: &mut Canvas) {
        for l in self.layers() {
            if l.transparent {
                c.overlay(l.bounds(), &l.panel)
            } else {
                c.blit(l.bounds(), &l.panel)
            }
        }
    }
}
