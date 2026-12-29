//! `forecraft inspect <file>`: quick stats for one saved snapshot.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::blizzard::Result;
use crate::commodities::{Lot, TimeLeft, parse_commodities};

pub fn run(path: &Path) -> Result<()> {
    let started = Instant::now();
    let json = fs::read_to_string(path)?;
    let read_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let lots = parse_commodities(&json)?.auctions;
    let parse_ms = started.elapsed().as_millis();

    let items: HashSet<u32> = lots.iter().map(|lot| lot.item.id).collect();
    let total_quantity: u64 = lots.iter().map(|lot| u64::from(lot.quantity)).sum();

    println!(
        "file:     {} ({:.1} MB)",
        path.display(),
        json.len() as f64 / 1e6
    );
    println!("timing:   read {read_ms} ms, parse {parse_ms} ms");
    println!("lots:     {}", lots.len());
    println!("items:    {}", items.len());
    println!("quantity: {total_quantity}");

    let [short, medium, long, very_long] = count_time_left(&lots);
    println!("time_left: SHORT {short}, MEDIUM {medium}, LONG {long}, VERY_LONG {very_long}");

    if let Some(lot) = lots
        .iter()
        .max_by_key(|lot| u128::from(lot.quantity) * u128::from(lot.unit_price))
    {
        println!(
            "biggest:  lot {} item {} qty {} x {} copper",
            lot.id, lot.item.id, lot.quantity, lot.unit_price
        );
    }
    Ok(())
}

/// Lot counts in order: Short, Medium, Long, VeryLong.
fn count_time_left(lots: &[Lot]) -> [usize; 4] {
    let mut counts = [0; 4];
    for lot in lots {
        let i = match lot.time_left {
            TimeLeft::Short => 0,
            TimeLeft::Medium => 1,
            TimeLeft::Long => 2,
            TimeLeft::VeryLong => 3,
        };
        counts[i] += 1;
    }
    counts
}
