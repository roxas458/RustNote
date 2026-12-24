use rustnote::{document::Document, search::{matches, SearchOptions}};

#[test]
fn large_document_roundtrip() {
    let text = "Русский текст 🌍\n".repeat(50_000);
    let mut doc = Document::blank();
    let start = std::time::Instant::now();
    doc.replace_content(&text);
    assert_eq!(doc.line_count(), 50_001);
    assert_eq!(doc.content(), text);
    assert!(doc.undo());
    assert!(doc.redo());
    assert_eq!(doc.content(), text);
    eprintln!("Large document roundtrip: {:?}", start.elapsed());
}

#[test]
fn large_unicode_search() {
    let text = "Кот котик КОТ\n".repeat(50_000);
    let start = std::time::Instant::now();
    let ranges = matches(&text, "кот", SearchOptions { match_case: false, whole_word: true });
    assert_eq!(ranges.len(), 100_000);
    eprintln!("Large search: {:?}", start.elapsed());
}
