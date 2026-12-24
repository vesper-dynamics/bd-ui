//! Optional host-driven lifecycle. An event loop supplies messages, time and presentation.
//! No requirement to own a terminal, spawn tasks or implement a particular runtime.
use crate::{
    Canvas, Design,
    surface::{Output, Surface},
};

/// A state machine with an explicit return channel for host effects.
pub trait Application {
    /// Domain update or normalized input supplied by the host.
    type Message;
    /// Work the host may perform, such as saving a file or yielding the terminal.
    type Effect;
    /// Update persistent state. Return a redraw flag and an optional effect.
    fn update(&mut self, message: Self::Message) -> (bool, Option<Self::Effect>);
    /// Resolve the current appearance.
    fn design(&self) -> Design;
    /// Draw and retain hit regions. Do not read input or perform I/O.
    fn paint(&mut self, canvas: &mut Canvas);
}

/// Coalesces multiple updates into one frame. Suitable for headless tests and real hosts.
pub struct Session<A> {
    app: A,
    size: (usize, usize),
    surface: Surface,
    dirty: bool,
}
impl<A: Application> Session<A> {
    /// Start with one pending frame.
    pub fn new(app: A, surface: Surface) -> Self {
        Self {
            app,
            size: (0, 0),
            surface,
            dirty: true,
        }
    }
    /// Inspect state without requesting a frame.
    pub fn state(&self) -> &A {
        &self.app
    }
    /// Explicit host transition, including resuming after a lease change.
    pub fn change(&mut self) -> &mut A {
        self.dirty = true;
        &mut self.app
    }
    /// Deliver one message, preserving the order of host effects.
    pub fn send(&mut self, message: A::Message) -> Option<A::Effect> {
        let (draw, effect) = self.app.update(message);
        self.dirty |= draw;
        effect
    }
    /// Prepare one complete presentation only on resize or invalidation.
    pub fn frame(&mut self, size: (usize, usize)) -> Result<Option<Output<'_>>, &'static str> {
        if size == self.size && !self.dirty {
            return Ok(None);
        }
        let frame = self
            .surface
            .draw(size, self.app.design(), |c| self.app.paint(c))?;
        self.dirty = false;
        self.size = size;
        Ok(Some(frame))
    }
}

/// A cancellation token tied to one pending request. Starting another request
/// invalidates the old result even if both requests have identical text.
#[derive(Clone)]
pub struct Ticket(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Ticket {
    /// Poll between bounded work units.
    pub fn cancelled(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Acquire)
    }
}
/// Host-side single-result slot. Late and duplicate deliveries cannot displace current data.
pub struct Latest<T> {
    ticket: Option<Ticket>,
    result: Option<T>,
}
impl<T> Default for Latest<T> {
    fn default() -> Self {
        Self {
            ticket: None,
            result: None,
        }
    }
}
impl<T> Latest<T> {
    /// Start a new request, cancelling the previous one.
    pub fn begin(&mut self) -> Ticket {
        self.cancel();
        let token = Ticket(Default::default());
        self.ticket = Some(token.clone());
        token
    }
    /// Stop accepting outstanding work and release any waiting value.
    pub fn cancel(&mut self) {
        if let Some(t) = self.ticket.take() {
            t.0.store(true, std::sync::atomic::Ordering::Release);
        }
        self.result = None;
    }
    /// Accept the first response bearing the live identity.
    pub fn deliver(&mut self, ticket: &Ticket, value: T) -> bool {
        if !self
            .ticket
            .as_ref()
            .is_some_and(|t| std::sync::Arc::ptr_eq(&t.0, &ticket.0))
        {
            return false;
        }
        self.cancel();
        self.result = Some(value);
        true
    }
    /// Move the pending value into application state.
    pub fn take(&mut self) -> Option<T> {
        self.result.take()
    }
}
impl<T> Drop for Latest<T> {
    fn drop(&mut self) {
        self.cancel();
    }
}
