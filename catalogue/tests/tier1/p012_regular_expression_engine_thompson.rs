#[test]
fn matches_literals_alternation_and_dot() {
    let re = Regex::compile("(cat|dog).").unwrap();
    assert!(re.is_match("cats"));
    assert!(re.is_match("dog!"));
    assert!(!re.is_match("cat"));
    assert!(!re.is_match("bird!"));
}

#[test]
fn matches_quantifiers_star_plus_question() {
    let re = Regex::compile("ab*c+d?").unwrap();
    assert!(re.is_match("ac"));
    assert!(re.is_match("abbbcccd"));
    assert!(re.is_match("acc"));
    assert!(!re.is_match("ab"));
    assert!(!re.is_match("abccdd"));
}

#[test]
fn immune_to_catastrophic_backtracking() {
    // Classic exponential backtracking trap for naive recursive engines.
    let re = Regex::compile("a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?aaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    assert!(re.is_match("aaaaaaaaaaaaaaaaaaaaaaaaa"));
    assert!(!re.is_match("aaaaaaaaaaaaaaaaaaaaaaaa"));
}

#[test]
fn rejects_invalid_patterns() {
    assert!(Regex::compile("").is_err());
    assert!(Regex::compile("(abc").is_err());
    assert!(Regex::compile("abc)").is_err());
    assert!(Regex::compile("*a").is_err());
    assert!(Regex::compile("a|").is_err());
}
