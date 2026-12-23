//! Fetches from the live site and prints totals, to compare with the state.
//!
//! `cargo run -p pp-source-ny --example fetch`

use std::collections::BTreeMap;

use pp_core::{Date, Filing, Source, Status};
use pp_source_ny::NewYork;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let since = Date::try_from("2025-01-01".to_string())?;
    let batch = NewYork::new().fetch(since)?;

    println!("state data updated: {}", batch.source_updated_at);
    println!("count query:        {}", batch.source_count);
    println!("returned:           {}", batch.filings.len());
    println!("left out:           {}", batch.left_out.len());
    for left in &batch.left_out {
        println!("  {} {:?}", left.id, left.reason);
    }

    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for filing in &batch.filings {
        let kind = match &filing.status {
            Status::Open(label) => format!("open: {label:?}"),
            Status::Closed => "closed".to_string(),
            Status::NotListed => "not listed".to_string(),
            Status::Unrecognized(_) => "unrecognized".to_string(),
        };
        *kinds.entry(kind).or_default() += 1;
    }
    println!("by status:");
    for (kind, n) in kinds {
        println!("  {kind}: {n}");
    }

    let open: Vec<&Filing> = batch
        .filings
        .iter()
        .filter(|filing| matches!(filing.status, Status::Open(_)))
        .collect();
    let all: Vec<&Filing> = batch.filings.iter().collect();
    for (name, filings) in [("all", all), ("open", open)] {
        let tally = |test: fn(&Filing) -> bool| filings.iter().filter(|f| test(f)).count();
        println!(
            "{name} ({}): blank county {}, blank city {}, blank cost {}, blank description {}",
            filings.len(),
            tally(|f| f.county.is_none()),
            tally(|f| f.city.is_none()),
            tally(|f| f.cost_usd.is_none()),
            tally(|f| f.description.is_empty()),
        );
    }

    println!("unknown values:     {}", batch.unknown_values.len());
    for value in &batch.unknown_values {
        println!("  {} {} {:?}", value.id, value.field, value.text);
    }
    Ok(())
}
