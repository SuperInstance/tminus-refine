# tminus-refine

`tminus-refine` scores named tiles as Met, Late, or Missed on logical ticks, and receipts that demand set.

`t-minus` 0.2.0 is wall-clock quorum. `refine-demand` receipts occupancy-boundary demand and says a demand-set equality is not a t-minus policy. This crate is the logical-tick refine score.

This is an independent crate. The library has no dependencies.

## Install

The library name is `tminus_refine`.

```rust
use tminus_refine::{score_row, DueRow, Verdict};

let row = DueRow { tile_id: 1575, due_tick: 6, lead_ticks: 2 };
assert_eq!(score_row(row, Some(4)).unwrap(), Verdict::Met);
assert_eq!(score_row(row, Some(5)).unwrap(), Verdict::Late);
assert_eq!(score_row(row, None).unwrap(), Verdict::Missed);
```

## Level 1 — logical ticks

Ticks are integers. They are not wall-clock deadlines.

## Level 2 — Met, Late, Missed

Met: refined at or before the refine tick. Late: refined after the refine tick and before the due tick. Missed: withheld through the due tick.

## Level 3 — sitting fixtures

Miss fixture tile 8638 is Missed. Late check tile 1575 is Late. A withheld tile scored Met fails. A Late refine scored Met fails.

## Level 4 — what a Met row does not prove

A Met row means the logical scheduler refined the named tile at or before the refine tick. It does not mean a wall-clock lead was met.

## For agents

1. Name tile id, due tick, and lead ticks.
2. Refine tick is `due_tick - lead_ticks`.
3. Demand at tick `t` is `refine_tick <= t < due_tick`.
4. Receipt the demand set.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
