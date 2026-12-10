use std::collections::HashSet;
use std::path::PathBuf;

use wor_model::hybrid::{Knowledge, Plan, StructureMode};
use wor_model::router::{build, to_text};

fn knowledge() -> Knowledge {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    Knowledge::load(&base.join("facts.tsv"), &base.join("sentences.tsv")).unwrap()
}

#[test]
fn compact_plans_round_trip() {
    let plans = vec![
        Plan::Calc {
            expression: "9.8-9.11".into(),
        },
        Plan::Lookup {
            relation: "capital".into(),
            query: "โตเกียว".into(),
            reverse: true,
        },
        Plan::Lookup {
            relation: "region".into(),
            query: "เชียงใหม่".into(),
            reverse: false,
        },
        Plan::Structure {
            subject: "เด็ก".into(),
            verb: "กิน".into(),
            object: "ข้าว".into(),
            mode: StructureMode::Label,
        },
        Plan::Structure {
            subject: "เด็ก".into(),
            verb: "กิน".into(),
            object: "ข้าว".into(),
            mode: StructureMode::Order,
        },
        Plan::Unknown,
    ];
    for plan in plans {
        let encoded = plan.to_compact();
        assert_eq!(
            Plan::parse_compact(&encoded),
            Some(plan.clone()),
            "failed for {encoded}"
        );
    }
    assert!(Plan::parse_compact("lookup|capital|โตเกียว|sideways").is_none());
    assert!(Plan::parse_compact("calc|").is_none());
}

#[test]
fn router_data_is_deterministic_and_eval_styles_are_held_out() {
    let k = knowledge();
    let (train_a, eval_a) = build(&k, 42);
    let (train_b, eval_b) = build(&k, 42);
    assert_eq!(to_text(&train_a), to_text(&train_b));
    assert_eq!(to_text(&eval_a), to_text(&eval_b));
    assert!(train_a.len() > 5_000, "train too small: {}", train_a.len());
    assert!(eval_a.len() >= 100, "eval too small: {}", eval_a.len());

    let train_questions: HashSet<&str> = train_a.iter().map(|s| s.question.as_str()).collect();
    for sample in &eval_a {
        assert!(
            !train_questions.contains(sample.question.as_str()),
            "eval leaked into train: {}",
            sample.question
        );
    }
    for intent in ["calc", "lookup", "structure", "unknown"] {
        assert!(
            eval_a.iter().any(|s| s.plan.intent() == intent),
            "missing eval intent {intent}"
        );
    }
}
