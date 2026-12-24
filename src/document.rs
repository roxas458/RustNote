use ropey::Rope;
use std::{fs, io, path::{Path, PathBuf}};

const HISTORY_LIMIT: usize = 100;

#[derive(Debug)]
pub struct Document {
    pub path: Option<PathBuf>,
    pub text: Rope,
    pub dirty: bool,
    undo: Vec<String>,
    redo: Vec<String>,
    saved: String,
}

impl Document {
    pub fn blank() -> Self {
        Self { path: None, text: Rope::new(), dirty: false, undo: Vec::new(), redo: Vec::new(), saved: String::new() }
    }

    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let data = fs::read_to_string(path)?;
        Ok(Self {
            path: Some(path.to_path_buf()), text: Rope::from_str(&data),
            dirty: false, undo: Vec::new(), redo: Vec::new(), saved: data,
        })
    }

    pub fn title(&self) -> String {
        self.path.as_ref().and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_string())
    }

    pub fn content(&self) -> String { self.text.to_string() }

    pub fn replace_content(&mut self, value: &str) {
        let old = self.content();
        if old == value { return; }
        self.undo.push(old);
        if self.undo.len() > HISTORY_LIMIT { self.undo.remove(0); }
        self.redo.clear();
        self.text = Rope::from_str(value);
        self.dirty = value != self.saved;
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else { return false; };
        self.redo.push(self.content());
        self.text = Rope::from_str(&previous);
        self.dirty = previous != self.saved;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else { return false; };
        self.undo.push(self.content());
        self.text = Rope::from_str(&next);
        self.dirty = next != self.saved;
        true
    }

    pub fn save(&mut self) -> io::Result<()> {
        let path = self.path.clone().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No path selected"))?;
        self.save_as(path)
    }

    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        let value = self.content();
        fs::write(path, &value)?;
        self.path = Some(path.to_path_buf());
        self.saved = value;
        self.dirty = false;
        Ok(())
    }

    pub fn line_count(&self) -> usize { self.text.len_lines() }
    pub fn char_count(&self) -> usize { self.text.len_chars() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undo_redo() {
        let mut d = Document::blank();
        d.replace_content("Hello");
        d.replace_content("Привет");
        assert!(d.undo());
        assert_eq!(d.content(), "Hello");
        assert!(d.redo());
        assert_eq!(d.content(), "Привет");
    }
    #[test]
    fn unicode_lines() {
        let mut d = Document::blank();
        d.replace_content("Привет\nこんにちは");
        assert_eq!(d.line_count(), 2);
    }
}
