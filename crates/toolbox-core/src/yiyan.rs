/// 按 `^` 拆分外部一言文本；末尾分隔符不产生空句子，句内换行保留。
pub fn parse_yiyan(text: &str) -> Vec<String> {
    text.split('^')
        .filter(|part| !part.is_empty())
        .map(|part| part.to_string())
        .collect()
}

pub fn pick_yiyan(lines: &[String], index: usize) -> Option<&str> {
    lines.get(index).map(|s| s.as_str())
}

#[cfg(test)]
mod tests {
    use crate::yiyan::{parse_yiyan, pick_yiyan};

    #[test]
    fn caret_separates_sentences_without_trailing_empty_entry() {
        assert_eq!(parse_yiyan("a^b^c"), vec!["a", "b", "c"]);
        assert_eq!(parse_yiyan("a^b^"), vec!["a", "b"]);
    }

    #[test]
    fn newline_inside_sentence_is_preserved_and_empty_text_yields_nothing() {
        assert_eq!(parse_yiyan("a\nb^c"), vec!["a\nb", "c"]);
        assert!(parse_yiyan("").is_empty());
    }

    #[test]
    fn pick_yiyan_returns_requested_index() {
        let lines = vec!["a".to_string(), "b".to_string()];
        assert_eq!(pick_yiyan(&lines, 1), Some("b"));
        assert_eq!(pick_yiyan(&lines, 9), None);
    }
}
