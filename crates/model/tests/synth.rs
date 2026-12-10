use std::collections::HashSet;
use std::path::PathBuf;

use wor_model::calc::{eval as calc_eval, find_call};
use wor_model::synth::{
    Fact, Sentence, arithmetic_pairs, eval_items, load_facts, load_sentences, sentence_pairs,
    to_text, tool_pairs, train_pairs,
};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(name)
}

#[test]
fn same_facts_and_seed_produce_identical_training_pairs() {
    let facts = load_facts(&data("facts.tsv")).unwrap();
    let sentences = load_sentences(&data("sentences.tsv")).unwrap();
    assert!(facts.len() >= 40, "fact table should be substantial");
    assert!(sentences.len() >= 10);

    let a = train_pairs(&facts, &sentences, 42);
    let b = train_pairs(&facts, &sentences, 42);
    assert_eq!(a.len(), b.len());
    assert_eq!(to_text(&a), to_text(&b));
    assert!(a.len() > 20_000, "expected arithmetic plus fact pairs");

    let ev = eval_items(&facts, &sentences, 42);
    assert!(ev.len() >= 60, "eval set too small: {}", ev.len());
    let train_questions: HashSet<&str> = a.iter().map(|p| p.question.as_str()).collect();
    for item in ev.iter().filter(|i| !i.exact) {
        assert!(
            !train_questions.contains(item.question.as_str()),
            "fact eval phrasing leaked into train: {}",
            item.question
        );
    }
}

#[test]
fn sentence_tasks_encode_subject_verb_object_structure() {
    let s = Sentence {
        subject: "เด็ก".into(),
        verb: "กิน".into(),
        object: "ข้าว".into(),
    };
    let pairs = sentence_pairs(&s);
    assert!(pairs.iter().any(|p| p.answer == "เด็กกินข้าว"));
    let structure = pairs
        .iter()
        .find(|p| p.answer.starts_with("ประธาน="))
        .expect("structure pair");
    assert!(structure.answer.contains("ประธาน=เด็ก"));
    assert!(structure.answer.contains("กริยา=กิน"));
    assert!(structure.answer.contains("กรรม=ข้าว"));
}

#[test]
fn arithmetic_eval_uses_a_held_out_range() {
    let train = arithmetic_pairs(200, 0, 20, 1);
    let eval = arithmetic_pairs(50, 21, 99, 2);
    let sums = |pairs: &[wor_model::synth::Pair]| -> Vec<String> {
        pairs.iter().map(|p| p.answer.clone()).collect()
    };
    let train_max: i64 = sums(&train)
        .iter()
        .map(|s| s.parse::<i64>().unwrap())
        .max()
        .unwrap();
    let eval_min: i64 = sums(&eval)
        .iter()
        .map(|s| s.parse::<i64>().unwrap())
        .min()
        .unwrap();
    assert!(
        eval_min > train_max,
        "eval range must not overlap train: {eval_min} <= {train_max}"
    );
}

#[test]
fn fact_loader_rejects_malformed_rows() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bad-facts.tsv");
    std::fs::write(
        &path, "ก	ข
",
    )
    .unwrap();
    assert!(load_facts(&path).is_err());
    let _ = std::fs::remove_file(&path);
    let _ = Fact {
        subject: String::new(),
        relation: String::new(),
        object: String::new(),
    };
}

#[test]
fn tool_pairs_emit_calc_calls_with_valid_expressions() {
    let pairs = tool_pairs(100, 7);
    assert_eq!(pairs.len(), 100);
    for pair in &pairs {
        assert!(
            pair.answer.starts_with("[[calc:"),
            "not a tool call: {}",
            pair.answer
        );
        assert!(pair.answer.ends_with("]]"));
        let expr = find_call(&pair.answer).expect("call");
        assert!(calc_eval(expr).is_ok(), "bad expression: {expr}");
    }
    assert_eq!(to_text(&pairs), to_text(&tool_pairs(100, 7)));
}
