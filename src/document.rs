use ropey::Rope;
use std::{collections::VecDeque, fs, io, path::{Path, PathBuf}};

const HISTORY_LIMIT: usize = 100;

#[derive(Debug)]
pub struct Document {
    pub path: Option<PathBuf>,
    pub text: Rope,
    pub dirty: bool,
    undo: VecDeque<Rope>,
    redo: Vec<Rope>,
    saved: Rope,
    pub revision: u64,
}

impl Document {
    pub fn blank() -> Self {
        Self { path: None, text: Rope::new(), dirty: false, undo: VecDeque::new(), redo: Vec::new(), saved: Rope::new(), revision: 0 }
    }

    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        if !fs::metadata(path)?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a regular file")); }
        let file = fs::File::open(path)?;
        if !file.metadata()?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a regular file")); }
        let text = Rope::from_reader(io::BufReader::new(file))?;
        Ok(Self {
            path: Some(path.to_path_buf()), text: text.clone(),
            dirty: false, undo: VecDeque::new(), redo: Vec::new(), saved: text, revision: 0,
        })
    }

    pub fn title(&self) -> String {
        self.path.as_ref().and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_string())
    }

    pub fn content(&self) -> String { self.text.to_string() }

    pub fn replace_content(&mut self, value: &str) {
        let prefix = self.text.chars().zip(value.chars()).take_while(|(a, b)| a == b).count();
        let old_len = self.text.len_chars();
        if prefix == old_len && self.text.len_bytes() == value.len() { return; }
        let new_len = value.chars().count();
        let suffix = self.text.chars_at(old_len).reversed().zip(value.chars().rev())
            .take(old_len.min(new_len) - prefix).take_while(|(a, b)| a == b).count();
        let start = value.char_indices().nth(prefix).map_or(value.len(), |(i, _)| i);
        let end = value.char_indices().nth(new_len - suffix).map_or(value.len(), |(i, _)| i);
        self.undo.push_back(self.text.clone());
        if self.undo.len() > HISTORY_LIMIT { self.undo.pop_front(); }
        self.redo.clear();
        self.text.remove(prefix..old_len - suffix);
        self.text.insert(prefix, &value[start..end]);
        self.revision = self.revision.wrapping_add(1);
        self.dirty = self.text != self.saved;
    }

    /// Replace a character range without flattening the document.
    pub fn replace_range(&mut self, range: std::ops::Range<usize>, value: &str) -> bool {
        if range.start > range.end || range.end > self.text.len_chars() { return false; }
        if self.text.slice(range.clone()).chars().eq(value.chars()) { return false; }
        self.undo.push_back(self.text.clone());
        if self.undo.len() > HISTORY_LIMIT { self.undo.pop_front(); }
        self.redo.clear();
        let start = range.start;
        self.text.remove(range);
        self.text.insert(start, value);
        self.revision = self.revision.wrapping_add(1);
        self.dirty = self.text != self.saved;
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop_back() else { return false; };
        self.redo.push(std::mem::replace(&mut self.text, previous));
        self.revision = self.revision.wrapping_add(1);
        self.dirty = self.text != self.saved;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else { return false; };
        self.undo.push_back(std::mem::replace(&mut self.text, next));
        self.revision = self.revision.wrapping_add(1);
        self.dirty = self.text != self.saved;
        true
    }

    pub fn save(&mut self) -> io::Result<()> {
        let path = self.path.clone().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No path selected"))?;
        self.save_as(path)
    }

    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        let destination = if path.is_symlink() { fs::canonicalize(path)? } else { path.to_path_buf() };
        if let Some(current) = &self.path {
            let same = current == path || fs::canonicalize(current).ok().is_some_and(|p| fs::canonicalize(&destination).ok().as_ref() == Some(&p));
            if same && destination.try_exists()? {
                if !fs::metadata(&destination)?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a regular file")); }
                let disk = Rope::from_reader(io::BufReader::new(fs::File::open(&destination)?))?;
                if disk != self.saved { return Err(io::Error::new(io::ErrorKind::AlreadyExists, "File changed on disk; use Save As to preserve your edits")); }
            }
        }
        let parent = destination.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        if let Ok(metadata) = fs::metadata(&destination) {
            if !metadata.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a regular file")); }
            if metadata.permissions().readonly() { return Err(io::Error::new(io::ErrorKind::PermissionDenied, "File is read-only")); }
            temporary.as_file().set_permissions(metadata.permissions())?;
        }
        {
            let mut file = io::BufWriter::new(temporary.as_file_mut());
            self.text.write_to(&mut file)?;
            io::Write::flush(&mut file)?;
        }
        temporary.as_file().sync_all()?;
        if let Some(current) = &self.path {
            let same = current == path || fs::canonicalize(current).ok().is_some_and(|p| fs::canonicalize(&destination).ok().as_ref() == Some(&p));
            if same && destination.try_exists()? {
                if !fs::metadata(&destination)?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a regular file")); }
                let disk = Rope::from_reader(io::BufReader::new(fs::File::open(&destination)?))?;
                if disk != self.saved { return Err(io::Error::new(io::ErrorKind::AlreadyExists, "File changed during save; use Save As")); }
            }
        }
        temporary.persist(&destination).map_err(|error| error.error)?;
        self.path = Some(path.to_path_buf());
        self.saved = self.text.clone();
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
    fn incremental_unicode_history() {
        let mut d = Document::blank();
        d.replace_content("abc🌍xyz");
        d.replace_content("abc猫xyz");
        assert_eq!(d.content(), "abc猫xyz");
        assert!(d.undo());
        assert_eq!(d.content(), "abc🌍xyz");
        assert!(d.redo());
        assert_eq!(d.content(), "abc猫xyz");
        d.replace_content("");
        assert_eq!(d.content(), "");
    }
    #[test]
    fn range_edit_preserves_surrounding_unicode() {
        let mut d = Document::blank();
        d.replace_content("abc猫xyz");
        assert!(d.replace_range(3..4, "🌍"));
        assert_eq!(d.content(), "abc🌍xyz");
        assert!(d.undo());
        assert_eq!(d.content(), "abc猫xyz");
        assert!(d.redo());
        assert_eq!(d.content(), "abc🌍xyz");
        assert!(!d.replace_range(100..101, "x"));
    }
    #[test]
    fn unicode_lines() {
        let mut d = Document::blank();
        d.replace_content("Привет\nこんにちは");
        assert_eq!(d.line_count(), 2);
    }
}

#[cfg(test)]
mod save_regressions {
    use super::*;
    #[test]
    fn save_replaces_existing_file_and_preserves_dirty_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.txt");
        fs::write(&path, "original").unwrap();
        let mut doc = Document::open(&path).unwrap();
        doc.replace_content("Привет 🌍");
        assert!(doc.save_as(dir.path().join("missing").join("file.txt")).is_err());
        assert!(doc.dirty);
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        doc.save().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "Привет 🌍");
        assert!(!doc.dirty);
    }
}

#[cfg(test)]
mod external_change_tests {
    use super::*;
    #[test]
    fn external_edit_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.txt");
        fs::write(&path, "original").unwrap();
        let mut doc = Document::open(&path).unwrap();
        doc.replace_content("local");
        fs::write(&path, "external").unwrap();
        assert!(doc.save().is_err());
        assert!(doc.dirty);
        assert_eq!(fs::read_to_string(&path).unwrap(), "external");
        doc.save_as(dir.path().join("copy.txt")).unwrap();
        assert!(!doc.dirty);
    }
}

#[cfg(test)]
mod additional_regressions {
    use super::*;
    #[test]
    fn history_branch_and_saved_state() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = Document::blank();
        d.replace_content("a\r\n猫");
        d.save_as(dir.path().join("text.txt")).unwrap();
        d.replace_content("b");
        assert!(d.undo());
        assert!(!d.dirty);
        d.replace_content("c");
        assert!(!d.redo());
        assert!(d.dirty);
    }
    #[test]
    fn directory_is_not_a_document() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Document::open(dir.path()).is_err());
        let mut d = Document::blank();
        d.replace_content("data");
        assert!(d.save_as(dir.path()).is_err());
        assert!(d.dirty);
    }
}

#[cfg(test)]
mod deleted_file_regression {
    use super::*;
    #[test]
    fn deleted_file_can_be_saved_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("text.txt");
        fs::write(&path, "old").unwrap();
        let mut doc = Document::open(&path).unwrap();
        fs::remove_file(&path).unwrap();
        doc.replace_content("new");
        doc.save().unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "new");
    }
}
