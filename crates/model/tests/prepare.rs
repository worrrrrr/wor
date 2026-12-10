use wor_model::fetch::{clean_text, dedup_paragraphs};

#[test]
fn clean_text_removes_wiki_markup_and_keeps_thai_sentences() {
    let raw = "== ประวัติ ==\n'''ประเทศไทย''' เป็น[[ประเทศ]]ใน{{เอเชีย}}ตะวันออกเฉียงใต้<ref name=\"x\">อ้างอิง</ref>\n\n[[ไฟล์:Flag.png|thumb]]\nดู https://example.com ประกอบ";
    let cleaned = clean_text(raw);
    assert!(
        cleaned.contains("ประเทศไทย"),
        "Thai prose must survive: {cleaned}"
    );
    assert!(
        cleaned.contains("ประเทศ"),
        "wiki link text must survive: {cleaned}"
    );
    assert!(
        !cleaned.contains('<'),
        "markup '<' must be removed: {cleaned}"
    );
    assert!(
        !cleaned.contains('>'),
        "markup '>' must be removed: {cleaned}"
    );
    assert!(
        !cleaned.contains("https://"),
        "URLs must be removed: {cleaned}"
    );
    assert!(
        !cleaned.contains("{{"),
        "templates must be removed: {cleaned}"
    );
    assert!(
        !cleaned.contains("'''"),
        "bold markup must be removed: {cleaned}"
    );
}

#[test]
fn dedup_paragraphs_drops_repeated_blocks() {
    let text = "หนึ่ง\n\nสอง\n\nหนึ่ง\n\nสาม";
    let out = dedup_paragraphs(text);
    assert_eq!(out.matches("หนึ่ง").count(), 1);
    assert!(out.contains("สอง") && out.contains("สาม"));
}
