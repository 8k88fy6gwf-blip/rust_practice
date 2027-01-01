#[test]
fn basic_literals_alternation_and_groups() {
    let re = Regex::compile("a(b|c)*d").unwrap();
    assert!(re.is_match("ad"));
    assert!(re.is_match("abcd"));
    assert!(re.is_match("acccbd"));
    assert!(!re.is_match("ab"));
    assert!(re.is_match("xxadzz"));
    assert!(!re.is_match("abx"));
    assert!(full_match("a(b|c)*d", "abcd").unwrap());
    assert!(!full_match("a(b|c)*d", "xxad").unwrap());
}

#[test]
fn quantifiers_wildcards_and_escapes() {
    let re = Regex::compile("a+b?").unwrap();
    assert!(re.is_match("a"));
    assert!(re.is_match("aaaa"));
    assert!(re.is_match("aaab"));
    assert!(!re.is_match("b"));
    assert!(Regex::compile("a.b").unwrap().is_match("axb"));
    assert!(!Regex::compile("a.b").unwrap().is_match("ab"));
    assert!(Regex::compile("a\\*b").unwrap().is_match("a*b"));
    assert!(Regex::compile("(ab)*").unwrap().is_match("ababab"));
    assert!(Regex::compile("(ab)*").unwrap().is_match(""));
}

#[test]
fn invalid_patterns_return_errors() {
    assert!(Regex::compile("(").is_err());
    assert!(Regex::compile("a)").is_err());
    assert!(Regex::compile("*a").is_err());
    assert!(Regex::compile("abc\\").is_err());
    assert!(Regex::compile("a|b").unwrap().is_match("b"));
}
