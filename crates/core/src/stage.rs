//! The stages the site shows. Which state wording leads to which stage is
//! decided by each data source, not here.

use serde::{Deserialize, Serialize};

/// Where an open project stands. The page filters on this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Review,
    Approved,
    Construction,
}

/// The wording the page shows. It is finer than [`Stage`]: a conditional
/// approval is still under review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StageLabel {
    #[serde(rename = "Under state review")]
    UnderStateReview,
    #[serde(rename = "Conditionally approved")]
    ConditionallyApproved,
    #[serde(rename = "Approved, not started")]
    ApprovedNotStarted,
    #[serde(rename = "Under construction")]
    UnderConstruction,
}

impl StageLabel {
    /// The stage a label belongs to.
    pub fn stage(self) -> Stage {
        match self {
            Self::UnderStateReview | Self::ConditionallyApproved => Stage::Review,
            Self::ApprovedNotStarted => Stage::Approved,
            Self::UnderConstruction => Stage::Construction,
        }
    }
}
