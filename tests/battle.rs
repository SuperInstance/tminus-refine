use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use tminus_refine::{
    demand_at, late_refined_at, meet_refined_at, miss_refined_at, receipt_demand, score_row,
    score_schedule, sitting_rows, DueRow, Verdict,
};

fn fixture_text(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read_to_string(path).expect("fixture")
}

fn fixture_verdict(text: &str, tile_id: u32) -> String {
    let needle = format!("\"tile_id\": {tile_id}");
    let at = text.find(&needle).expect("tile row");
    let slice = &text[at..];
    let v = slice.find("\"verdict\": \"").expect("verdict");
    let rest = &slice[v + 12..];
    rest.split('"').next().unwrap().to_string()
}

/// First falsifier: rematch miss fixture tile 8638 Missed.
#[test]
fn miss_fixture_tile_8638_is_missed() {
    let report = score_schedule(&sitting_rows(), &miss_refined_at(), 12).unwrap();
    let row = report.rows.iter().find(|r| r.tile_id == 8638).unwrap();
    assert_eq!(row.verdict, Verdict::Missed);
    assert_eq!(row.refined_at, None);
    assert_eq!(report.met, 3);
    assert_eq!(report.missed, 1);
    assert_eq!(fixture_verdict(&fixture_text("miss.json"), 8638), "Missed");
}

/// A withheld tile scored Met fails.
#[test]
fn withheld_tile_scored_met_fails() {
    let row = DueRow {
        tile_id: 8638,
        due_tick: 8,
        lead_ticks: 3,
    };
    let verdict = score_row(row, None).unwrap();
    assert_eq!(verdict, Verdict::Missed);
    assert_ne!(verdict, Verdict::Met);
}

/// First falsifier: rematch late check tile 1575 Late.
#[test]
fn late_check_tile_1575_is_late() {
    let report = score_schedule(&sitting_rows(), &late_refined_at(), 12).unwrap();
    let row = report.rows.iter().find(|r| r.tile_id == 1575).unwrap();
    assert_eq!(row.verdict, Verdict::Late);
    assert_eq!(row.refined_at, Some(5));
    assert_eq!(report.met, 3);
    assert_eq!(report.late, 1);
    assert_eq!(fixture_verdict(&fixture_text("late.json"), 1575), "Late");
}

/// A Late refine scored Met fails.
#[test]
fn late_refine_scored_met_fails() {
    let row = sitting_rows()[0];
    let verdict = score_row(row, Some(5)).unwrap();
    assert_eq!(verdict, Verdict::Late);
    assert_ne!(verdict, Verdict::Met);
}

#[test]
fn meet_fixture_all_met() {
    let report = score_schedule(&sitting_rows(), &meet_refined_at(), 12).unwrap();
    assert_eq!(report.met, 4);
    assert_eq!(report.late, 0);
    assert_eq!(report.missed, 0);
    for row in &report.rows {
        assert_eq!(row.verdict, Verdict::Met);
    }
    assert_eq!(fixture_verdict(&fixture_text("meet.json"), 1575), "Met");
}

#[test]
fn demand_receipts_match_sitting_tick5() {
    let demand = demand_at(&sitting_rows(), 5).unwrap();
    assert_eq!(demand, vec![1575, 8638]);
    let receipt = receipt_demand(5, &demand);
    assert_eq!(
        receipt.sha256,
        "fb0533762d6815134271fb68b874763d4b8d5edaef91428da2c9d5c8fa11d548"
    );
    let text = fixture_text("meet.json");
    assert!(text.contains("fb0533762d6815134271fb68b874763d4b8d5edaef91428da2c9d5c8fa11d548"));
}

#[test]
fn empty_schedule_refuses() {
    let empty: [DueRow; 0] = [];
    assert!(score_schedule(&empty, &BTreeMap::new(), 12).is_err());
}

#[test]
fn logical_ticks_are_not_wall_clock() {
    let report = score_schedule(&sitting_rows(), &meet_refined_at(), 12).unwrap();
    assert_eq!(report.receipts.len(), 13);
    assert_eq!(report.receipts[0].tick, 0);
    assert_eq!(report.receipts[12].tick, 12);
}
