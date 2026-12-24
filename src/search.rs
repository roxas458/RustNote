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
    let word = |c: char| c.is_alphanumeric() || c == '_';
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
    let mut result = text.to_owned();
    for range in ranges.iter().rev() { result.replace_range(range.clone(), replacement); }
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
