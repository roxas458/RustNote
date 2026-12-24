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
