//! Shared failure for typed search filters.
use super::QueryError;

/// Why a filter cannot select anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterError {
    /// The text is not one printable line within the size limit.
    Rejected,
    /// The search expression is invalid.
    Invalid(QueryError),
}
impl FilterError {
    /// A short message for the user.
    pub const fn message(self) -> &'static str {
        match self {
            Self::Rejected => "enter a single line of at most 1024 bytes",
            Self::Invalid(error) => error.message(),
        }
    }
}
impl std::fmt::Display for FilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
impl std::error::Error for FilterError {}
