//! The one interface a state's data has to offer. A second state adds an
//! implementation of [`Source`] and leaves everything after it alone.

use crate::{Date, Filing, UtcTimestamp};

/// Everything one fetch returned.
///
/// Nothing the state sent disappears silently: `filings.len() + left_out.len()`
/// equals `source_count`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    /// When the state last changed its data.
    pub source_updated_at: UtcTimestamp,
    /// The state's own count of filings in the window.
    pub source_count: usize,
    /// Every usable filing in the window, whatever its status or subject.
    pub filings: Vec<Filing>,
    /// Filings too incomplete to use.
    pub left_out: Vec<LeftOut>,
    /// Values the source could not interpret. Their filings are still in
    /// `filings`, with that value empty or marked unrecognized.
    pub unknown_values: Vec<UnknownValue>,
}

/// A filing that is in the state's count but not in [`Batch::filings`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    pub id: String,
    pub reason: LeftOutReason,
}

/// Why a filing could not be used. `field` is the state's name for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeftOutReason {
    Missing { field: &'static str },
    Invalid { field: &'static str, text: String },
}

/// Text from the state that the source did not understand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownValue {
    pub id: String,
    pub field: &'static str,
    pub text: String,
}

pub trait Source {
    /// Each source picks its own error type.
    type Error: std::error::Error;

    /// Returns all filings received on or after `since`. A partial result is
    /// an error, never a shorter batch.
    fn fetch(&self, since: Date) -> Result<Batch, Self::Error>;
}
