//! Score named tiles as Met, Late, or Missed on logical ticks.
//!
//! `t-minus` 0.2.0 is wall-clock quorum. This crate uses logical ticks.
//! Demand at tick `t` is the named set with `refine_tick <= t < due_tick`.
//! A withheld tile is Missed. A late refine is Late. Neither is Met.
//!
//! ```
//! use tminus_refine::{score_row, DueRow, Verdict};
//!
//! let row = DueRow { tile_id: 1575, due_tick: 6, lead_ticks: 2 };
//! assert_eq!(score_row(row, Some(4)).unwrap(), Verdict::Met);
//! assert_eq!(score_row(row, Some(5)).unwrap(), Verdict::Late);
//! assert_eq!(score_row(row, None).unwrap(), Verdict::Missed);
//! ```

#![forbid(unsafe_code)]

mod sha256;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Logical-tick verdict. This is not a wall-clock t-minus outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Refined at or before the refine tick.
    Met,
    /// Refined after the refine tick and before the due tick.
    Late,
    /// Still coarse when the due tick arrived, or never refined.
    Missed,
}

impl Verdict {
    /// Stable name.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Met => "Met",
            Verdict::Late => "Late",
            Verdict::Missed => "Missed",
        }
    }
}

/// One named tile on a logical schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DueRow {
    pub tile_id: u32,
    pub due_tick: u32,
    /// Non-negative lead. Refine tick = `due_tick - lead_ticks`.
    pub lead_ticks: u32,
}

impl DueRow {
    /// Refine tick. Refuses a lead past the due tick.
    pub fn refine_tick(self) -> Result<u32, RefineError> {
        self.due_tick
            .checked_sub(self.lead_ticks)
            .ok_or(RefineError::LeadPastDue {
                tile_id: self.tile_id,
                due_tick: self.due_tick,
                lead_ticks: self.lead_ticks,
            })
    }
}

/// Demand-set receipt for one logical tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemandReceipt {
    pub tick: u32,
    pub tile_ids: Vec<u32>,
    pub sha256: String,
}

/// One scored row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowScore {
    pub tile_id: u32,
    pub due_tick: u32,
    pub lead_ticks: u32,
    pub refine_tick: u32,
    pub refined_at: Option<u32>,
    pub verdict: Verdict,
}

/// Scored fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreReport {
    pub rows: Vec<RowScore>,
    pub receipts: Vec<DemandReceipt>,
    pub met: usize,
    pub late: usize,
    pub missed: usize,
}

/// Refusal from a logical-tick score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefineError {
    Empty,
    LeadPastDue {
        tile_id: u32,
        due_tick: u32,
        lead_ticks: u32,
    },
    DuplicateTile {
        tile_id: u32,
    },
    UnknownTile {
        tile_id: u32,
    },
    RefinedAtDueOrAfter {
        tile_id: u32,
        refined_at: u32,
        due_tick: u32,
    },
}

impl fmt::Display for RefineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RefineError::Empty => write!(f, "no named tile"),
            RefineError::LeadPastDue {
                tile_id,
                due_tick,
                lead_ticks,
            } => write!(
                f,
                "tile {tile_id} lead {lead_ticks} exceeds due tick {due_tick}"
            ),
            RefineError::DuplicateTile { tile_id } => write!(f, "duplicate tile {tile_id}"),
            RefineError::UnknownTile { tile_id } => write!(f, "unknown tile {tile_id}"),
            RefineError::RefinedAtDueOrAfter {
                tile_id,
                refined_at,
                due_tick,
            } => write!(
                f,
                "tile {tile_id} refined at {refined_at} on or after due tick {due_tick}"
            ),
        }
    }
}

impl std::error::Error for RefineError {}

/// Score one named row from the tick it was refined, or `None` if withheld.
pub fn score_row(row: DueRow, refined_at: Option<u32>) -> Result<Verdict, RefineError> {
    let refine = row.refine_tick()?;
    Ok(match refined_at {
        Some(t) if t <= refine => Verdict::Met,
        Some(t) if t < row.due_tick => Verdict::Late,
        Some(t) => {
            return Err(RefineError::RefinedAtDueOrAfter {
                tile_id: row.tile_id,
                refined_at: t,
                due_tick: row.due_tick,
            });
        }
        None => Verdict::Missed,
    })
}

/// Demand set at logical tick `t`: tiles with `refine_tick <= t < due_tick`.
pub fn demand_at(rows: &[DueRow], tick: u32) -> Result<Vec<u32>, RefineError> {
    if rows.is_empty() {
        return Err(RefineError::Empty);
    }
    let mut ids = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        if !seen.insert(row.tile_id) {
            return Err(RefineError::DuplicateTile {
                tile_id: row.tile_id,
            });
        }
        let refine = row.refine_tick()?;
        if tick >= refine && tick < row.due_tick {
            ids.push(row.tile_id);
        }
    }
    ids.sort_unstable();
    Ok(ids)
}

/// Canonical demand bytes: `tick_le_u32 || count_le_u32 || tile_id_le_u32...`.
pub fn canonical_demand_bytes(tick: u32, tile_ids: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + tile_ids.len() * 4);
    out.extend_from_slice(&tick.to_le_bytes());
    out.extend_from_slice(&(tile_ids.len() as u32).to_le_bytes());
    for id in tile_ids {
        out.extend_from_slice(&id.to_le_bytes());
    }
    out
}

/// Receipt one demand set.
pub fn receipt_demand(tick: u32, tile_ids: &[u32]) -> DemandReceipt {
    let bytes = canonical_demand_bytes(tick, tile_ids);
    DemandReceipt {
        tick,
        tile_ids: tile_ids.to_vec(),
        sha256: sha256::hex32(&sha256::sha256(&bytes)),
    }
}

/// Score named rows from a map of tile id to refined tick.
///
/// A missing tile id is withheld and scores Missed. Receipts cover ticks
/// `0..=last_tick`.
pub fn score_schedule(
    rows: &[DueRow],
    refined_at: &BTreeMap<u32, u32>,
    last_tick: u32,
) -> Result<ScoreReport, RefineError> {
    if rows.is_empty() {
        return Err(RefineError::Empty);
    }
    let named: BTreeSet<u32> = rows.iter().map(|r| r.tile_id).collect();
    if named.len() != rows.len() {
        let mut seen = BTreeSet::new();
        for row in rows {
            if !seen.insert(row.tile_id) {
                return Err(RefineError::DuplicateTile {
                    tile_id: row.tile_id,
                });
            }
        }
    }
    for tile_id in refined_at.keys() {
        if !named.contains(tile_id) {
            return Err(RefineError::UnknownTile { tile_id: *tile_id });
        }
    }

    let mut receipts = Vec::new();
    for tick in 0..=last_tick {
        let demand = demand_at(rows, tick)?;
        receipts.push(receipt_demand(tick, &demand));
    }

    let mut scored = Vec::new();
    let mut met = 0usize;
    let mut late = 0usize;
    let mut missed = 0usize;
    for row in rows {
        let at = refined_at.get(&row.tile_id).copied();
        let verdict = score_row(*row, at)?;
        match verdict {
            Verdict::Met => met += 1,
            Verdict::Late => late += 1,
            Verdict::Missed => missed += 1,
        }
        scored.push(RowScore {
            tile_id: row.tile_id,
            due_tick: row.due_tick,
            lead_ticks: row.lead_ticks,
            refine_tick: row.refine_tick()?,
            refined_at: at,
            verdict,
        });
    }

    Ok(ScoreReport {
        rows: scored,
        receipts,
        met,
        late,
        missed,
    })
}

/// Sitting named rows: tiles 1575, 8638, 13058, 6971.
pub fn sitting_rows() -> [DueRow; 4] {
    [
        DueRow {
            tile_id: 1575,
            due_tick: 6,
            lead_ticks: 2,
        },
        DueRow {
            tile_id: 8638,
            due_tick: 8,
            lead_ticks: 3,
        },
        DueRow {
            tile_id: 13058,
            due_tick: 10,
            lead_ticks: 1,
        },
        DueRow {
            tile_id: 6971,
            due_tick: 8,
            lead_ticks: 2,
        },
    ]
}

/// Meet fixture: every named tile refined at its refine tick.
pub fn meet_refined_at() -> BTreeMap<u32, u32> {
    BTreeMap::from([(1575, 4), (8638, 5), (13058, 9), (6971, 6)])
}

/// Miss fixture: tile 8638 withheld.
pub fn miss_refined_at() -> BTreeMap<u32, u32> {
    BTreeMap::from([(1575, 4), (13058, 9), (6971, 6)])
}

/// Late check: tile 1575 refined at tick 5.
pub fn late_refined_at() -> BTreeMap<u32, u32> {
    BTreeMap::from([(1575, 5), (8638, 5), (13058, 9), (6971, 6)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitting_refine_ticks() {
        let rows = sitting_rows();
        assert_eq!(rows[0].refine_tick().unwrap(), 4);
        assert_eq!(rows[1].refine_tick().unwrap(), 5);
        assert_eq!(rows[2].refine_tick().unwrap(), 9);
        assert_eq!(rows[3].refine_tick().unwrap(), 6);
    }

    #[test]
    fn withheld_is_missed_not_met() {
        let row = sitting_rows()[1];
        assert_eq!(score_row(row, None).unwrap(), Verdict::Missed);
        assert_ne!(score_row(row, None).unwrap(), Verdict::Met);
    }

    #[test]
    fn late_refine_is_late_not_met() {
        let row = sitting_rows()[0];
        assert_eq!(score_row(row, Some(5)).unwrap(), Verdict::Late);
        assert_ne!(score_row(row, Some(5)).unwrap(), Verdict::Met);
    }

    #[test]
    fn tick5_demand_receipt_matches_sitting() {
        let demand = demand_at(&sitting_rows(), 5).unwrap();
        assert_eq!(demand, vec![1575, 8638]);
        let receipt = receipt_demand(5, &demand);
        assert_eq!(
            receipt.sha256,
            "fb0533762d6815134271fb68b874763d4b8d5edaef91428da2c9d5c8fa11d548"
        );
    }

    #[test]
    fn sha256_empty_known_answer() {
        assert_eq!(
            sha256::hex32(&sha256::sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
