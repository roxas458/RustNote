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

#[test]
fn existing_file_range_edit_save_and_reopen() {
    let path = std::env::temp_dir().join(format!("rustnote-test-{}-range.txt", std::process::id()));
    std::fs::write(&path, "first\r\n猫🌍\r\nlast").unwrap();
    let mut doc = Document::open(&path).unwrap();
    assert!(doc.replace_range(7..9, "Привет"));
    assert_eq!(doc.content(), "first\r\nПривет\r\nlast");
    assert!(doc.undo());
    assert!(!doc.dirty);
    assert!(doc.redo());
    doc.save().unwrap();
    assert!(!doc.dirty);
    assert_eq!(Document::open(&path).unwrap().content(), "first\r\nПривет\r\nlast");
    std::fs::remove_file(path).unwrap();
}
