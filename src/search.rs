fn regex_syntax_word(c: char) -> bool {
    // Match the Unicode word definition used by the regex engine.
    static WORD: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let mut buffer = [0; 4];
    WORD.get_or_init(|| regex::Regex::new(r"^\w$").expect("valid word regex")).is_match(c.encode_utf8(&mut buffer))
}

pub fn find_all(text: &str, query: &str) -> Vec<usize> {
    if query.is_empty() { return Vec::new(); }
    text.match_indices(query).map(|(byte, _)| byte).collect()
}

pub fn replace_all(text: &str, query: &str, replacement: &str) -> (String, usize) {
    if query.is_empty() { return (text.to_owned(), 0); }
    let count = find_all(text, query).len();
    (text.replace(query, replacement), count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_search() {
        assert_eq!(find_all("🌍 hello 🌍", "🌍"), vec![0, 11]);
    }
    #[test]
    fn replace_unicode() {
        assert_eq!(replace_all("кот и кот", "кот", "cat"), ("cat и cat".to_owned(), 2));
    }
    #[test]
    fn no_empty_query_replacement() {
        assert_eq!(replace_all("abc", "", "x"), ("abc".into(), 0));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    pub match_case: bool,
    pub whole_word: bool,
}

pub fn matches(text: &str, query: &str, options: SearchOptions) -> Vec<std::ops::Range<usize>> {
    if query.is_empty() { return Vec::new(); }
    let pattern = regex::escape(query);
    let Ok(regex) = regex::RegexBuilder::new(&pattern)
        .case_insensitive(!options.match_case).build() else { return Vec::new(); };
    let word = regex_syntax_word;
    regex.find_iter(text).filter_map(|m| {
        let range = m.range();
        if options.whole_word &&
            (text[..range.start].chars().next_back().is_some_and(word) ||
             text[range.end..].chars().next().is_some_and(word)) { return None; }
        Some(range)
    }).collect()
}

pub fn replace_with_options(text: &str, query: &str, replacement: &str, options: SearchOptions) -> (String, usize) {
    let ranges = matches(text, query, options);
    let mut result = String::with_capacity(text.len());
    let mut offset = 0;
    for range in &ranges {
        result.push_str(&text[offset..range.start]);
        result.push_str(replacement);
        offset = range.end;
    }
    result.push_str(&text[offset..]);
    (result, ranges.len())
}

#[cfg(test)]
mod advanced_tests {
    use super::*;
    #[test]
    fn unicode_case_and_words() {
        let options = SearchOptions { match_case: false, whole_word: true };
        assert_eq!(matches("Кот котик КОТ", "кот", options).len(), 2);
        assert_eq!(replace_with_options("Кот котик КОТ", "кот", "$1", options).0, "$1 котик $1");
    }
    #[test]
    fn literal_pattern() {
        assert_eq!(matches("a.b axb", "a.b", SearchOptions::default()), vec![0..3]);
    }
}

/// Search logical lines without flattening the entire rope.
/// Returns global character offsets; multiline queries are not supported.
pub fn rope_line_matches(rope: &ropey::Rope, query: &str, options: SearchOptions) -> Vec<std::ops::Range<usize>> {
    if query.is_empty() || query.contains(['\r', '\n']) { return Vec::new(); }
    let Ok(regex) = regex::RegexBuilder::new(&regex::escape(query))
        .case_insensitive(!options.match_case).build() else { return Vec::new(); };
    let mut result = Vec::new();
    let mut base = 0;
    for line in rope.lines() {
        let text = line.to_string();
        let mut byte = 0;
        let mut chars = 0;
        for m in regex.find_iter(&text) {
            let word = regex_syntax_word;
            if options.whole_word && (text[..m.start()].chars().next_back().is_some_and(word) || text[m.end()..].chars().next().is_some_and(word)) { continue; }
            chars += text[byte..m.start()].chars().count();
            let start = base + chars;
            chars += m.as_str().chars().count();
            byte = m.end();
            result.push(start..base + chars);
        }
        base += line.len_chars();
    }
    result
}

#[cfg(test)]
mod rope_search_tests {
    use super::*;
    #[test]
    fn global_unicode_offsets() {
        let rope = ropey::Rope::from_str("猫 test\nTEST testx\n");
        assert_eq!(rope_line_matches(&rope, "test", SearchOptions { match_case: false, whole_word: true }), vec![2..6, 7..11]);
    }
}

#[cfg(test)]
mod replacement_regressions {
    use super::*;
    #[test]
    fn expanding_and_deleting_unicode_matches() {
        let options = SearchOptions::default();
        assert_eq!(replace_with_options("猫a猫b猫", "猫", "🌍🌍", options), ("🌍🌍a🌍🌍b🌍🌍".into(), 3));
        assert_eq!(replace_with_options("猫a猫b猫", "猫", "", options), ("ab".into(), 3));
        assert_eq!(replace_with_options("a".repeat(10000).as_str(), "a", "bb", options), ("bb".repeat(10000), 10000));
    }
}

#[cfg(test)]
mod combining_mark_tests {
    use super::*;
    #[test]
    fn whole_word_does_not_split_combining_marks() {
        let options = SearchOptions { match_case: true, whole_word: true };
        assert_eq!(matches("e\u{301} e", "e", options), vec![4..5]);
    }
}
