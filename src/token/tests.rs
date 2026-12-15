use super::*;

// La table est la source unique : chaque entrée doit être retrouvée par `keyword`.
#[test]
fn test_keyword_table_is_consistent() {
    for (name, kind) in &KEYWORDS {
        assert_eq!(
            keyword(name),
            Some(kind.clone()),
            "keyword table mismatch for {name}"
        );
    }
}

#[test]
fn test_keywords_are_unique() {
    let mut names: Vec<&str> = KEYWORDS.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names.dedup();

    assert_eq!(names.len(), KEYWORDS.len(), "duplicate keyword in KEYWORDS");
}
