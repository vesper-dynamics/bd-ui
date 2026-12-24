//! Cooperative deadlines. The host supplies monotonic milliseconds and owns the wait.
struct Timer<K> {
    key: K,
    next: u64,
    period: u64,
}
/// One deadline per key. Missed ticks collapse into a single update.
pub struct Schedule<K>(Vec<Timer<K>>);
impl<K> Default for Schedule<K> {
    fn default() -> Self {
        Self(vec![])
    }
}
impl<K: Copy + Eq> Schedule<K> {
    /// Replace a periodic deadline. A zero period cancels it.
    pub fn every(&mut self, key: K, now: u64, period: u64) {
        self.cancel(key);
        if period > 0
            && let Some(next) = now.checked_add(period)
        {
            self.0.push(Timer { key, next, period });
        }
    }
    /// Replace a one-shot deadline.
    pub fn at(&mut self, key: K, next: u64) {
        self.cancel(key);
        self.0.push(Timer {
            key,
            next,
            period: 0,
        });
    }
    /// Remove a deadline.
    pub fn cancel(&mut self, key: K) {
        self.0.retain(|t| t.key != key);
    }
    /// Milliseconds until work or None when idle.
    pub fn wait(&self, now: u64) -> Option<u64> {
        self.0.iter().map(|t| t.next.saturating_sub(now)).min()
    }
    /// Dispatch in registration order, preserving the original phase.
    pub fn due(&mut self, now: u64) -> Vec<K> {
        let mut result = vec![];
        self.0.retain_mut(|t| {
            if now < t.next {
                return true;
            }
            result.push(t.key);
            if t.period == 0 {
                return false;
            }
            let Some(next) = now.checked_add(t.period - (now - t.next) % t.period) else {
                return false;
            };
            t.next = next;
            true
        });
        result
    }
}
