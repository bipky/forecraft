//! Shape of the `GET /data/wow/auctions/commodities` response.
//!
//! These types mirror the API JSON as-is. Clean domain types (with `Copper`)
//! come later in `core`, so the Blizzard format doesn't leak into the logic.
//!
//! Example of one response (trimmed):
//!
//! ```json
//! {
//!   "_links": { "self": { "href": "..." } },
//!   "auctions": [
//!     { "id": 1300370892, "item": { "id": 56150 }, "quantity": 20,
//!       "unit_price": 48907300, "time_left": "SHORT" }
//!   ]
//! }
//! ```

use serde::Deserialize;

#[derive(Deserialize)]
pub struct CommoditiesResponse {
    pub auctions: Vec<Lot>,
}

#[derive(Deserialize)]
pub struct Lot {
    pub id: u64,
    pub item: ItemRef,
    pub quantity: u32,
    pub unit_price: u64,
    pub time_left: TimeLeft,
}

#[derive(Deserialize)]
pub struct ItemRef {
    pub id: u32,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimeLeft {
    Short,
    Medium,
    Long,
    VeryLong,
}

/// Parses the full response body.
pub fn parse_commodities(json: &str) -> Result<CommoditiesResponse, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_lot_with_all_fields() {
        let json = r#"{
            "auctions": [
                { "id": 1300370892, "item": { "id": 56150 }, "quantity": 20,
                  "unit_price": 9999999999, "time_left": "VERY_LONG" }
            ]
        }"#;
        let response = parse_commodities(json).unwrap();
        let lot = &response.auctions[0];
        assert_eq!(lot.id, 1300370892);
        assert_eq!(lot.item.id, 56150);
        assert_eq!(lot.quantity, 20);
        // 999,999g 99s 99c: real commodity prices can get this high.
        assert_eq!(lot.unit_price, 9_999_999_999);
        assert_eq!(lot.time_left, TimeLeft::VeryLong);
    }

    #[test]
    fn ignores_links_and_reads_every_lot() {
        let json = r#"{
            "_links": { "self": { "href": "https://example.invalid" } },
            "auctions": [
                { "id": 1, "item": { "id": 10 }, "quantity": 1, "unit_price": 100, "time_left": "SHORT" },
                { "id": 2, "item": { "id": 10 }, "quantity": 5, "unit_price": 200, "time_left": "MEDIUM" }
            ]
        }"#;
        let response = parse_commodities(json).unwrap();
        assert_eq!(response.auctions.len(), 2);
        assert_eq!(response.auctions[1].time_left, TimeLeft::Medium);
    }

    #[test]
    fn rejects_unknown_time_left() {
        let json = r#"{
            "auctions": [
                { "id": 1, "item": { "id": 10 }, "quantity": 1, "unit_price": 100, "time_left": "FOREVER" }
            ]
        }"#;
        assert!(parse_commodities(json).is_err());
    }
}
