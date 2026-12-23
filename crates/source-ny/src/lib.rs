//! New York State filings. Fetching and normalizing are not written yet; this
//! crate will implement [`pp_core::Source`].

mod status;

pub use status::map_status;
