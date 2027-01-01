# tminus-refine guide

## Why a logical-tick score exists

`t-minus` 0.2.0 publishes wall-clock `Fired` and `Missed` for quorum events. It has no tile id and no refine tick. This crate scores named tiles on logical ticks.

## Rules

- Refine tick = `due_tick - lead_ticks`.
- Demand at tick `t`: tiles with `refine_tick <= t < due_tick`.
- Receipt: SHA-256 of `tick_le_u32 || count_le_u32 || tile_id_le_u32...`.
- Met: refined at or before refine tick.
- Late: refined after refine tick and before due tick.
- Missed: still coarse at due tick, or withheld.

## Sitting fixtures

Named tiles `1575`, `8638`, `13058`, `6971`. Logical ticks `0..=12`.

| Fixture | tile | refined_at | verdict |
|---|---:|---|---|
| meet | 1575 | 4 | Met |
| miss | 8638 | none | Missed |
| late | 1575 | 5 | Late |

Tick 5 demand is `[1575, 8638]`. Receipt `fb0533762d6815134271fb68b874763d4b8d5edaef91428da2c9d5c8fa11d548`.

## Caller job

1. Name the due rows.
2. Record the tick each named tile was refined, or withhold it.
3. Call `score_schedule`.
4. Keep Missed and Late distinct from Met.
5. Receipt every logical tick in the named window.
