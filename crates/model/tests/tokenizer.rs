use wor_model::tokenizer::Vocab;

#[test]
fn vocab_round_trips_thai_text_and_maps_unknown_chars_to_unk() {
    let text = "สวัสดีชาวโลก\nhello 123 ประเทศไทย";
    let vocab = Vocab::build(text);
    assert!(
        vocab.vocab_size() > 10,
        "vocab should contain the Thai characters"
    );

    let (ids, unknown) = vocab.encode(text);
    assert_eq!(unknown, 0);
    assert_eq!(vocab.decode(&ids), text);

    let (ids2, unknown2) = vocab.encode("สวัสดี 🚀");
    assert!(unknown2 >= 1, "emoji is not in the corpus vocab");
    assert!(ids2.contains(&0), "unknown characters must map to id 0");
    assert_eq!(vocab.decode(&[0]), "<unk>");
}

#[test]
fn vocab_persists_to_json_and_reloads_identically() {
    let text = "กขคงจฉชซญ";
    let vocab = Vocab::build(text);
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("target/test-tmp/vocab-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("vocab.json");
    vocab.save(&path).unwrap();
    let loaded = Vocab::load(&path).unwrap();
    assert_eq!(loaded.chars(), vocab.chars());
    assert_eq!(loaded.encode(text), vocab.encode(text));
    let _ = std::fs::remove_dir_all(&dir);
}
