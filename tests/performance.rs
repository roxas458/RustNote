use rustnote::document::Document;
use std::{io::Write, time::Instant};

#[test]
#[ignore = "large-file benchmark; run explicitly in release mode"]
fn large_file_benchmark() {
    for mib in [1_usize, 10, 50, 100] {
        let path = std::env::temp_dir().join(format!("rustnote-bench-{}-{mib}.txt", std::process::id()));
        let mut file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let block = "0123456789abcdef".repeat(4095) + "0123456789abcde\n";
        for _ in 0..mib * 16 { file.write_all(block.as_bytes()).unwrap(); }
        file.flush().unwrap();
        drop(file);
        let start = Instant::now();
        let mut doc = Document::open(&path).unwrap();
        let open = start.elapsed();
        assert_eq!(doc.text.len_bytes(), mib * 1024 * 1024);
        let start = Instant::now();
        let mut text = doc.content();
        text.push('x');
        doc.replace_content(&text);
        let edit = start.elapsed();
        let start = Instant::now();
        assert!(doc.undo());
        let undo = start.elapsed();
        assert_eq!(doc.text.len_bytes(), mib * 1024 * 1024);
        println!("{mib} MiB: open={open:?}, edit={edit:?}, undo={undo:?}");
        drop(doc);
        std::fs::remove_file(path).unwrap();
    }
}
