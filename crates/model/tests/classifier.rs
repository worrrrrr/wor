use wor_model::classifier::IntentModel;

fn samples() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for i in 0..40 {
        out.push((format!("{i} บวก {i} เท่ากับเท่าไร"), "calc".to_string()));
        out.push((format!("จังหวัดเชียงใหม่ที่{i}อยู่ภาคใด"), "lookup".to_string()));
        out.push((
            format!("โครงสร้างประโยค: เด็กกินข้าว{i}"),
            "structure".to_string(),
        ));
        out.push((format!("ช่วยเล่าเรื่องตลกตอนที่{i}"), "unknown".to_string()));
    }
    out
}

#[test]
fn classifier_learns_four_intents_and_is_deterministic() {
    let a = IntentModel::train(&samples(), 20, 0.5, 42).unwrap();
    let b = IntentModel::train(&samples(), 20, 0.5, 42).unwrap();
    assert_eq!(a, b);

    let cases = [
        ("9 บวก 3 เท่ากับเท่าไร", "calc"),
        ("จังหวัดขอนแก่นอยู่ภาคใด", "lookup"),
        ("โครงสร้างประโยค: แมวกินปลา", "structure"),
        ("ช่วยเล่าเรื่องผีให้ฟัง", "unknown"),
    ];
    for (question, want) in cases {
        let (label, confidence) = a.predict(question);
        assert_eq!(label, want, "question={question} confidence={confidence}");
    }
}

#[test]
fn model_round_trips_through_json() {
    let model = IntentModel::train(&samples(), 5, 0.5, 7).unwrap();
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("intent-model.json");
    model.save(&path).unwrap();
    let loaded = IntentModel::load(&path).unwrap();
    assert_eq!(loaded, model);
    let _ = std::fs::remove_file(&path);
}
