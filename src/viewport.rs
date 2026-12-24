use ropey::Rope;
use std::ops::Range;

/// Logical line window with overscan, independent of the GUI.
pub fn visible_lines(total: usize, first: usize, count: usize, overscan: usize) -> Range<usize> {
    let first = first.min(total);
    first.saturating_sub(overscan)..first.saturating_add(count).saturating_add(overscan).min(total)
}

/// Extract only the requested logical lines.
pub fn window_text(rope: &Rope, lines: Range<usize>) -> String {
    let start = lines.start.min(rope.len_lines());
    let end = lines.end.max(start).min(rope.len_lines());
    let start_char = rope.line_to_char(start);
    let end_char = rope.line_to_char(end);
    rope.slice(start_char..end_char).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_and_overscans() {
        assert_eq!(visible_lines(100, 50, 10, 3), 47..63);
        assert_eq!(visible_lines(100, 98, 10, 3), 95..100);
        assert_eq!(visible_lines(0, 0, 10, 3), 0..0);
    }
    #[test]
    fn unicode_window() {
        let rope = Rope::from_str("one\nПривет\n猫\nlast");
        assert_eq!(window_text(&rope, 1..3), "Привет\n猫\n");
        assert_eq!(window_text(&rope, 3..4), "last");
        assert_eq!(window_text(&rope, 4..4), "");
    }
}

#[derive(Debug)]
pub struct ViewportWindow {
    pub lines: Range<usize>,
    pub chars: Range<usize>,
    pub text: String,
}

impl ViewportWindow {
    pub fn new(rope: &Rope, first: usize, count: usize, overscan: usize) -> Self {
        let lines = visible_lines(rope.len_lines(), first, count, overscan);
        let chars = rope.line_to_char(lines.start)..rope.line_to_char(lines.end);
        let text = rope.slice(chars.clone()).to_string();
        Self { lines, chars, text }
    }

    pub fn global_cursor(&self, local: usize) -> usize {
        self.chars.start + local.min(self.chars.end - self.chars.start)
    }

    pub fn local_cursor(&self, global: usize) -> Option<usize> {
        (self.chars.start..=self.chars.end).contains(&global).then(|| global - self.chars.start)
    }
}

#[cfg(test)]
mod cursor_tests {
    use super::*;
    #[test]
    fn cursor_mapping_uses_chars_not_bytes() {
        let rope = Rope::from_str("abc\n猫🌍\nlast");
        let window = ViewportWindow::new(&rope, 1, 1, 0);
        assert_eq!(window.text, "猫🌍\n");
        assert_eq!(window.global_cursor(2), 6);
        assert_eq!(window.local_cursor(6), Some(2));
        assert_eq!(window.local_cursor(0), None);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalSelection {
    pub anchor: usize,
    pub cursor: usize,
}

impl GlobalSelection {
    pub fn range(self, rope: &Rope) -> Range<usize> {
        let a = self.anchor.min(rope.len_chars());
        let b = self.cursor.min(rope.len_chars());
        a.min(b)..a.max(b)
    }

    pub fn visible_range(self, rope: &Rope, window: &ViewportWindow) -> Option<Range<usize>> {
        let range = self.range(rope);
        let start = range.start.max(window.chars.start);
        let end = range.end.min(window.chars.end);
        (start < end).then(|| start - window.chars.start..end - window.chars.start)
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    #[test]
    fn selection_crosses_windows() {
        let rope = Rope::from_str("abc\n猫🌍\nlast");
        let selection = GlobalSelection { anchor: 9, cursor: 2 };
        assert_eq!(selection.range(&rope), 2..9);
        let window = ViewportWindow::new(&rope, 1, 1, 0);
        assert_eq!(selection.visible_range(&rope, &window), Some(0..3));
    }

    #[test]
    fn bounded_window_in_large_document() {
        let rope = Rope::from_str(&"0123456789\n".repeat(100_000));
        let window = ViewportWindow::new(&rope, 50_000, 40, 10);
        assert_eq!(window.lines, 49_990..50_050);
        assert_eq!(window.text.len(), 660);
    }
}
