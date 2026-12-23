//! New York State filings: fetches them from the state's open data service and
//! normalizes them into [`pp_core::Filing`].

mod application;
mod county;
mod http;
mod normalize;
mod source;
mod status;
mod text;

pub use http::{Http, HttpError, UreqHttp};
pub use source::{Error, NewYork};
pub use status::map_status;
