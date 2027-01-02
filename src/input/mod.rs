//! Focus routing, pointer capture and key sequences. The host supplies decoded events.

mod router;
mod sequences;

pub use router::{Arrow, PointerEvent, Router, Target};
pub use sequences::{KeySequences, SequenceError, SequenceMatch};
