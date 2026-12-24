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
