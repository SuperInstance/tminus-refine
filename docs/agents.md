# tminus-refine agent contract

## Call

- `score_row(row, refined_at) -> Result<Verdict, RefineError>`
- `demand_at(rows, tick) -> Result<Vec<u32>, RefineError>`
- `receipt_demand(tick, tile_ids) -> DemandReceipt`
- `score_schedule(rows, refined_at, last_tick) -> Result<ScoreReport, RefineError>`
- `sitting_rows() -> [DueRow; 4]`
- `canonical_demand_bytes(tick, tile_ids) -> Vec<u8>`

Ticks are logical. Do not pass a wall-clock deadline.

## Success

`Ok(ScoreReport)` names Met, Late, and Missed counts, per-tile verdicts, and demand receipts.

Miss fixture tile 8638 is Missed. Late check tile 1575 is Late. Meet fixture scores four Met rows.

## Failure

| Error | Meaning |
|---|---|
| `RefineError::Empty` | no named tile was present |
| `RefineError::LeadPastDue` | `lead_ticks` exceeded `due_tick` |
| `RefineError::DuplicateTile` | two rows named the same tile |
| `RefineError::UnknownTile` | a refined tile was not named |
| `RefineError::RefinedAtDueOrAfter` | a tile was marked refined on or after its due tick |

On any error, emit no score. Do not score a withheld tile as Met. Do not score a Late refine as Met.

## Invariants

- Ticks are logical integers.
- Refine tick is `due_tick - lead_ticks`.
- Demand at tick `t` is `refine_tick <= t < due_tick`.
- A withheld tile is Missed.
- A late refine is Late.
- This crate is not wall-clock t-minus.

## Out of scope

Wall-clock quorum, SQLite, camel-guard retention, occupancy-boundary demand, GPU work, and rate claims.

## Does not prove

A Met row does not prove a wall-clock lead was met.

A demand-set receipt does not prove occupancy-boundary demand.

A logical-tick score does not prove a real-time schedule on this machine.

A matching fixture verdict does not prove unnamed tiles were refined.
