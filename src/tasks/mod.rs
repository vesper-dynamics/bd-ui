//! Passive deadlines and newest-result slots. The host owns waiting, threads and the event loop.

mod latest;
mod schedule;

pub use latest::{Latest, Ticket};
pub use schedule::Schedule;
