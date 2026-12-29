//! `forecraft compare <old> <new>`: M0 check of how lot ids behave between snapshots.
//!
//! The question: does a lot keep its id while it sits on the auction house,
//! and does its quantity go down when someone buys part of it?
//! If yes, section 5 of the spec (sales estimation) works as designed.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::blizzard::Result;
use crate::commodities::{Lot, parse_commodities};

/// Counters for one pair of snapshots. Every lot id falls into exactly one of
/// `survived`, `disappeared`, `appeared`. The rest only look at survivors.
#[derive(Debug, Default, PartialEq)]
pub struct IdComparison {
    /// Id present in both snapshots.
    pub survived: usize,
    /// Id only in `old`.
    pub disappeared: usize,
    /// Id only in `new`.
    pub appeared: usize,
    /// Survivor whose quantity went down: a partial sale.
    pub decreased: usize,
    /// Survivor whose quantity went up. Should never happen.
    pub increased: usize,
    /// Survivor whose item or unit price changed. Should never happen:
    /// if it does, ids are reused and can't identify a lot.
    pub changed: usize,
}

pub fn compare(old: &[Lot], new: &[Lot]) -> IdComparison {
    let new_map: HashMap<u64, &Lot> = new.iter().map(|lot| (lot.id, lot)).collect();

    let pairs: Vec<(&Lot, &Lot)> = old
        .iter()
        .filter_map(|old_lot| new_map.get(&old_lot.id).map(|new_lot| (old_lot, *new_lot)))
        .collect();

    IdComparison {
        survived: pairs.len(),
        disappeared: old.len() - pairs.len(),
        appeared: new_map.len() - pairs.len(),
        decreased: pairs
            .iter()
            .filter(|(old, new)| old.quantity > new.quantity)
            .count(),
        increased: pairs
            .iter()
            .filter(|(old, new)| old.quantity < new.quantity)
            .count(),
        changed: pairs
            .iter()
            .filter(|(old, new)| old.item.id != new.item.id || old.unit_price != new.unit_price)
            .count(),
    }
}

pub fn run(old_path: &Path, new_path: &Path) -> Result<()> {
    let old = parse_commodities(&fs::read_to_string(old_path)?)?.auctions;
    let new = parse_commodities(&fs::read_to_string(new_path)?)?.auctions;
    let c = compare(&old, &new);

    println!("old lots:    {}", old.len());
    println!("new lots:    {}", new.len());
    println!("survived:    {}", c.survived);
    println!("disappeared: {}", c.disappeared);
    println!("appeared:    {}", c.appeared);
    println!("decreased:   {}  (partial sales)", c.decreased);
    println!("increased:   {}  (should be 0)", c.increased);
    println!("changed:     {}  (should be 0)", c.changed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commodities::{ItemRef, TimeLeft};

    fn lot(id: u64, item: u32, quantity: u32, unit_price: u64) -> Lot {
        Lot {
            id,
            item: ItemRef { id: item },
            quantity,
            unit_price,
            time_left: TimeLeft::Long,
        }
    }

    #[test]
    fn partial_sale_keeps_id_and_lowers_quantity() {
        let old = [lot(1, 10, 100, 500)];
        let new = [lot(1, 10, 70, 500)];
        let expected = IdComparison {
            survived: 1,
            decreased: 1,
            ..Default::default()
        };
        assert_eq!(compare(&old, &new), expected);
    }

    #[test]
    fn counts_gone_and_new_ids() {
        let old = [lot(1, 10, 5, 500), lot(2, 10, 5, 600)];
        let new = [lot(1, 10, 5, 500), lot(3, 10, 5, 700)];
        let expected = IdComparison {
            survived: 1,
            disappeared: 1,
            appeared: 1,
            ..Default::default()
        };
        assert_eq!(compare(&old, &new), expected);
    }

    #[test]
    fn flags_impossible_changes() {
        // Same id, but quantity went up and the price changed: one lot, two flags.
        let old = [lot(1, 10, 5, 500)];
        let new = [lot(1, 10, 8, 900)];
        let expected = IdComparison {
            survived: 1,
            increased: 1,
            changed: 1,
            ..Default::default()
        };
        assert_eq!(compare(&old, &new), expected);
    }
}
