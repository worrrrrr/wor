use rand::SeedableRng;
use rand::rngs::StdRng;
use wor_model::data::Corpus;
use wor_model::tokenizer::Vocab;

#[test]
fn corpus_splits_at_the_requested_ratio_and_batches_stay_in_bounds() {
    let text: String = "กขคงจฉชซญฎฏฐฑฒณ".repeat(200);
    let vocab = Vocab::build(&text);
    let (ids, _) = vocab.encode(&text);
    let corpus = Corpus::from_ids(ids.clone(), 0.2);
    assert_eq!(corpus.train_len() + corpus.val_len(), ids.len());
    assert!(corpus.val_len() > 0);

    let mut rng = StdRng::seed_from_u64(7);
    let (x, y) = corpus.batch(true, 2, 8, &mut rng).unwrap();
    assert_eq!(x.dims(), &[2, 8]);
    assert_eq!(y.dims(), &[2, 8]);

    let xv = x.flatten_all().unwrap().to_vec1::<u32>().unwrap();
    let yv = y.flatten_all().unwrap().to_vec1::<u32>().unwrap();
    for row in 0..2 {
        for col in 0..7 {
            assert_eq!(
                yv[row * 8 + col],
                xv[row * 8 + col + 1],
                "y is x shifted by one"
            );
        }
    }
}

#[test]
fn corpus_rejects_text_shorter_than_the_block() {
    let vocab = Vocab::build("กขค");
    let (ids, _) = vocab.encode("กขค");
    let corpus = Corpus::from_ids(ids, 0.1);
    let mut rng = StdRng::seed_from_u64(1);
    assert!(corpus.batch(true, 1, 16, &mut rng).is_err());
}
