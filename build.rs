fn main() {
    #[cfg(windows)]
    {
        use std::io::Write;
        let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("rustnote.ico");
        let sizes = [16_u32, 32, 48, 64, 256];
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(&[0, 0, 1, 0, 5, 0]).unwrap();
        let mut offset = 6 + 16 * sizes.len() as u32;
        for size in sizes {
            let bytes = 40 + size * size * 4 + size.div_ceil(32) * 4 * size;
            file.write_all(&[size as u8, size as u8, 0, 0, 1, 0, 32, 0]).unwrap();
            file.write_all(&bytes.to_le_bytes()).unwrap();
            file.write_all(&offset.to_le_bytes()).unwrap();
            offset += bytes;
        }
        for size in sizes {
            for n in [40, size, size * 2] { file.write_all(&n.to_le_bytes()).unwrap(); }
            file.write_all(&[1, 0, 32, 0]).unwrap();
            file.write_all(&[0; 24]).unwrap();
            for y in (0..size).rev() {
                for x in 0..size {
                    let (x, y) = (x * 64 / size, y * 64 / size);
                    let pixel = if !(4..60).contains(&x) || !(4..60).contains(&y) { [0,0,0,0] }
                    else if (14..50).contains(&x) && (10..54).contains(&y) {
                        if (21..43).contains(&x) && ((22..25).contains(&y) || (30..33).contains(&y) || (38..41).contains(&y)) { [100,76,39,255] }
                        else { [248,242,235,255] }
                    } else { [145,112,28,255] };
                    file.write_all(&pixel).unwrap();
                }
            }
            file.write_all(&vec![0; (size.div_ceil(32) * 4 * size) as usize]).unwrap();
        }
        drop(file);
        winresource::WindowsResource::new()
            .set_icon(path.to_str().unwrap())
            .set("ProductName", "RustNote")
            .set("FileDescription", "RustNote Text Editor")
            .set("OriginalFilename", "rustnote.exe")
            .compile().expect("Windows resource compilation failed");
    }
}
