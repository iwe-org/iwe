use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceSummary {
    hash: u64,
    lines: u32,
    words: u32,
}

impl SourceSummary {
    pub fn of(text: &str) -> Self {
        SourceSummary {
            hash: hash_text(text),
            lines: text.lines().count() as u32,
            words: text.split_whitespace().count() as u32,
        }
    }

    pub fn matches(&self, text: &str) -> bool {
        self.hash == hash_text(text)
    }

    pub fn lines(&self) -> usize {
        self.lines as usize
    }

    pub fn words(&self) -> usize {
        self.words as usize
    }
}

fn hash_text(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::SourceSummary;

    #[test]
    fn counts_lines_and_words() {
        let summary = SourceSummary::of("# Title\n\nfirst  second\nthird\n");
        assert_eq!((summary.lines(), summary.words()), (4, 5));
    }

    #[test]
    fn matches_only_identical_text() {
        let summary = SourceSummary::of("first  second\n");
        assert!(summary.matches("first  second\n"));
        assert!(!summary.matches("first second\n"));
        assert!(!summary.matches(""));
    }
}
