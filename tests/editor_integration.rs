use rustnote::{document::Document, search::replace_all};

#[test]
fn utf8_open_edit_save_roundtrip() {
    let path = std::env::temp_dir().join(format!("rustnote-test-{}-unicode.txt", std::process::id()));
    let mut doc = Document::blank();
    doc.replace_content("Здравствуйте 🌍\n第二行");
    doc.save_as(&path).unwrap();
    assert!(!doc.dirty);
    let mut loaded = Document::open(&path).unwrap();
    assert_eq!(loaded.content(), "Здравствуйте 🌍\n第二行");
    let (new, matches) = replace_all(&loaded.content(), "🌍", "世界");
    assert_eq!(matches, 1);
    loaded.replace_content(&new);
    assert!(loaded.dirty);
    loaded.save().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Здравствуйте 世界\n第二行");
    std::fs::remove_file(path).unwrap();
}
