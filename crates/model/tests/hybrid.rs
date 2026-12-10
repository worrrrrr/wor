use std::path::PathBuf;

use wor_model::hybrid::{Knowledge, Plan, StructureMode};

fn knowledge() -> Knowledge {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    Knowledge::load(&base.join("facts.tsv"), &base.join("sentences.tsv")).unwrap()
}

#[test]
fn hybrid_answers_math_facts_and_composed_sentences() {
    let k = knowledge();

    assert_eq!(k.answer("9.8 - 9.11 เท่ากับเท่าไร").as_deref(), Some("0.69"));
    assert_eq!(k.answer("ใช้เครื่องคิดเลข: 2 + 3 * 4").as_deref(), Some("14"));
    assert_eq!(k.answer("ประเทศไทยมีกี่จังหวัด").as_deref(), Some("77"));
    assert_eq!(k.answer("82 บวก 70 เท่ากับเท่าไร").as_deref(), Some("152"));
    assert_eq!(
        k.answer("ใช้เครื่องคิดเลข: -9.8 + 3.1").as_deref(),
        Some("-6.7")
    );
    assert!(k.answer("จังหวัดเชียงใหม่อยู่ภาคใด").unwrap().contains("เหนือ"));
    assert_eq!(
        k.answer("เมืองหลวงของประเทศญี่ปุ่นคืออะไร").as_deref(),
        Some("โตเกียว")
    );

    // Composed sentence that is not a row in sentences.tsv.
    assert_eq!(
        k.answer("โครงสร้างประโยค: แมวกินข้าว").as_deref(),
        Some("ประธาน=แมว กริยา=กิน กรรม=ข้าว")
    );
    assert_eq!(
        k.answer("เรียงคำให้เป็นประโยค: ข้าว / กิน / เด็ก").as_deref(),
        Some("เด็กกินข้าว")
    );
}

#[test]
fn unknown_questions_are_not_fabricated() {
    let k = knowledge();
    assert!(k.answer("วันนี้อากาศเป็นอย่างไร").is_none());
    assert!(k.answer("ช่วยเล่าเรื่องตลกให้ฟัง").is_none());
}

#[test]
fn hybrid_covers_aliases_and_keyword_variants() {
    let k = knowledge();
    assert_eq!(k.answer("กรุงเทพฯอยู่ภาคไหน").as_deref(), Some("กลาง"));
    assert_eq!(k.answer("ญี่ปุ่นมีเมืองหลวงอะไร").as_deref(), Some("โตเกียว"));
    assert_eq!(k.answer("เงินของญี่ปุ่นคืออะไร").as_deref(), Some("เยน"));
    assert_eq!(k.answer("ช่วยบวก 12 กับ 30 ให้หน่อย").as_deref(), Some("42"));
    assert_eq!(
        k.answer("โครงสร้างของประโยค แมวกินข้าว").as_deref(),
        Some("ประธาน=แมว กริยา=กิน กรรม=ข้าว")
    );
    assert_eq!(
        k.answer("เรียงประโยค: ข้าว/กิน/เด็ก").as_deref(),
        Some("เด็กกินข้าว")
    );
    assert_eq!(k.answer("สุนัขร้องอย่างไร").as_deref(), Some("โฮ่ง"));
}

#[test]
fn reverse_lookup_answers_country_from_capital_or_currency() {
    let k = knowledge();
    assert_eq!(
        k.answer("โตเกียวเป็นเมืองหลวงของประเทศอะไร").as_deref(),
        Some("ประเทศญี่ปุ่น")
    );
    assert_eq!(
        k.answer("ปารีสเป็นเมืองหลวงของประเทศใด").as_deref(),
        Some("ประเทศฝรั่งเศส")
    );
    assert_eq!(
        k.answer("เยนเป็นเงินของประเทศอะไร").as_deref(),
        Some("ประเทศญี่ปุ่น")
    );
    assert!(k.answer("โตเกียวเป็นเมืองในประเทศอะไร").is_none());
}

#[test]
fn router_returns_calc_lookup_and_unknown_plans() {
    let k = knowledge();

    assert_eq!(
        k.plan("9.8 - 9.11 เท่ากับเท่าไร"),
        Plan::Calc {
            expression: "9.8 - 9.11".into()
        }
    );
    assert_eq!(
        k.plan("82 บวก 70 เท่ากับเท่าไร"),
        Plan::Calc {
            expression: "82+70".into()
        }
    );
    assert_eq!(
        k.plan("โตเกียวเป็นเมืองหลวงของประเทศอะไร"),
        Plan::Lookup {
            relation: "capital".into(),
            query: "โตเกียว".into(),
            reverse: true
        }
    );
    assert_eq!(
        k.plan("ประเทศไทยมีกี่จังหวัด"),
        Plan::Lookup {
            relation: "count".into(),
            query: "ประเทศไทย".into(),
            reverse: false
        }
    );
    assert_eq!(k.plan("วันนี้อากาศเป็นอย่างไร"), Plan::Unknown);

    match k.plan("โครงสร้างประโยค: เด็กกินข้าว")
    {
        Plan::Structure {
            subject,
            verb,
            object,
            mode,
        } => {
            assert_eq!(
                (subject.as_str(), verb.as_str(), object.as_str()),
                ("เด็ก", "กิน", "ข้าว")
            );
            assert_eq!(mode, StructureMode::Label);
        }
        other => panic!("expected structure plan, got {other:?}"),
    }
}

#[test]
fn intent_guided_plans_extract_hard_paraphrases() {
    let k = knowledge();

    assert_eq!(
        k.plan_with_intent("ห้าบวกห้าเท่ากับเท่าไร", "calc"),
        Plan::Calc {
            expression: "5+5".into()
        }
    );
    assert_eq!(
        k.plan_with_intent("แปดคูณเจ็ดเท่ากับเท่าไร", "calc"),
        Plan::Calc {
            expression: "8*7".into()
        }
    );

    match k.plan_with_intent("ประโยค แมวกินข้าว มีประธานอะไร", "structure")
    {
        Plan::Structure { subject, mode, .. } => {
            assert_eq!(subject, "แมว");
            assert_eq!(mode, StructureMode::Label);
        }
        other => panic!("expected structure, got {other:?}"),
    }

    match k.plan_with_intent("ช่วยเรียง ข้าว กิน เด็ก", "structure")
    {
        Plan::Structure { mode, .. } => assert_eq!(mode, StructureMode::Order),
        other => panic!("expected order, got {other:?}"),
    }

    assert_eq!(
        k.plan_with_intent("ประเทศไทยมีจังหวัดทั้งหมดกี่แห่ง", "lookup"),
        Plan::Lookup {
            relation: "count".into(),
            query: "ประเทศไทย".into(),
            reverse: false
        }
    );
}

#[test]
fn exact_math_keeps_fractions_and_powers_exact() {
    let k = knowledge();
    assert_eq!(
        k.plan("1/3 + 1/6 เป็นเศษส่วนเท่าไร"),
        Plan::Exact {
            expression: "1/3 + 1/6".into()
        }
    );
    assert_eq!(k.answer("1/3 + 1/6 เป็นเศษส่วนเท่าไร").as_deref(), Some("1/2"));
    assert_eq!(
        k.answer("0.1 + 0.2 เป็นเศษส่วนเท่าไร").as_deref(),
        Some("3/10")
    );
    assert_eq!(
        k.answer("2^100 เท่ากับเท่าไร").as_deref(),
        Some("1267650600228229401496703205376")
    );
    // Without an exact marker the everyday float path still applies.
    assert_eq!(k.answer("9.8 - 9.11 เท่ากับเท่าไร").as_deref(), Some("0.69"));
}
