//! Accept only the newest background result. Late work is cancelled and ignored.

/// A cancellation token tied to one pending request. Starting another request
/// invalidates the old result even if both requests have identical text.
#[derive(Clone)]
pub struct Ticket(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Ticket {
    /// Poll between bounded work units.
    pub fn is_cancelled(&self) -> bool {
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
