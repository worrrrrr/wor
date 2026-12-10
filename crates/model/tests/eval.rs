use std::path::PathBuf;

use wor_model::eval::{EvalItem, Report, load_items, matches_generation, normalize};

#[test]
fn text_answers_match_by_containment_while_numbers_match_exactly() {
    let text = EvalItem {
        question: "เมืองหลวงของประเทศไทยคืออะไร".into(),
        answers: vec!["กรุงเทพมหานคร".into()],
        exact: false,
        category: "facts".into(),
    };
    assert!(matches_generation(&text, "กรุงเทพมหานคร"));
    assert!(matches_generation(&text, "ตอบ: กรุงเทพมหานคร"));
    assert!(!matches_generation(&text, "เชียงใหม่"));

    let num = EvalItem {
        question: "7 บวก 0 เท่ากับเท่าไร".into(),
        answers: vec!["7".into()],
        exact: true,
        category: "arithmetic".into(),
    };
    assert!(matches_generation(&num, "7"));
    assert!(!matches_generation(&num, "70"));
}

#[test]
fn normalize_drops_spaces_and_markup() {
    assert_eq!(normalize("  ก ข  "), "กข");
    assert_eq!(normalize("<unk>กรุงเทพ"), "กรุงเทพ");
    assert_eq!(normalize("ตอบ: 77"), "ตอบ77");
}

#[test]
fn eval_items_round_trip_through_jsonl() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("eval-roundtrip.jsonl");
    let item = EvalItem {
        question: "ประเทศไทยมีกี่จังหวัด".into(),
        answers: vec!["77".into()],
        exact: true,
        category: "facts".into(),
    };
    std::fs::write(&path, serde_json::to_string(&item).unwrap() + "\n").unwrap();
    let loaded = load_items(&path).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0], item);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn report_tallies_each_eval_category_separately() {
    let facts = EvalItem {
        question: "เมืองหลวงของประเทศไทยคืออะไร".into(),
        answers: vec!["กรุงเทพมหานคร".into()],
        exact: false,
        category: "facts".into(),
    };
    let hit = EvalItem {
        question: "7 บวก 0 เท่ากับเท่าไร".into(),
        answers: vec!["7".into()],
        exact: true,
        category: "arithmetic".into(),
    };
    let miss = hit.clone();

    let mut report = Report::default();
    report.record(&facts, "กรุงเทพมหานคร");
    report.record(&hit, "7");
    report.record(&miss, "70");

    assert_eq!(report.by_category["facts"].correct, 1);
    assert_eq!(report.by_category["facts"].total, 1);
    assert_eq!(report.by_category["arithmetic"].correct, 1);
    assert_eq!(report.by_category["arithmetic"].total, 2);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.correct, 2);
}

#[test]
fn a_calc_tool_call_scores_against_the_computed_value() {
    let item = EvalItem {
        question: "ใช้เครื่องคิดเลข: 9.8 - 9.11".into(),
        answers: vec!["0.69".into()],
        exact: true,
        category: "tool".into(),
    };
    assert!(matches_generation(&item, "[[calc:9.8-9.11]]"));
    assert!(!matches_generation(&item, "[[calc:9.8-9.1]]"));
}
