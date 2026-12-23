//! One filing after a data source has normalized it, before any sorting.

use std::num::NonZeroU64;

use crate::{Date, StageLabel};

/// What a source made of the state's status wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Open, and shown with this label if it sorts into a type.
    Open(StageLabel),
    /// Finished or dropped. Only the id is published, in `closed_ids`.
    Closed,
    /// A known wording whose meaning is not confirmed. Not listed.
    NotListed,
    /// Wording the source has never seen. Not listed, and the run reports it.
    Unrecognized(String),
}

/// What the filing was submitted to the state as, in terms any state could use.
/// A second signal beside the description: a source that cannot tell leaves
/// both `false`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Application {
    /// A change of operator or owner.
    pub ownership_change: bool,
    /// Submitted under an equipment review. Only a hint: states use it widely.
    pub filed_as_equipment: bool,
}

/// A state filing in the shape every source must produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filing {
    pub id: String,
    pub facility: String,
    pub city: Option<String>,
    pub county: Option<String>,
    pub status: Status,
    /// Whole dollars. A missing cost and a cost of zero are both `None`.
    pub cost_usd: Option<NonZeroU64>,
    pub received_on: Date,
    pub status_on: Date,
    pub application: Application,
    /// Cleaned for display.
    pub description: String,
    /// As the state wrote it, kept so a cleaning mistake can be traced.
    pub original_description: String,
}
