#[test]
fn cyk_parses_balanced_parentheses_in_cnf() {
    // S -> L R | S S | L X; X -> S R; L -> "("; R -> ")"
    let g = CnfGrammar {
        start: "S".into(),
        rules: vec![
            CnfRule::Binary { lhs: "S".into(), left: "L".into(), right: "R".into() },
            CnfRule::Binary { lhs: "S".into(), left: "S".into(), right: "S".into() },
            CnfRule::Binary { lhs: "S".into(), left: "L".into(), right: "X".into() },
            CnfRule::Binary { lhs: "X".into(), left: "S".into(), right: "R".into() },
            CnfRule::Terminal { lhs: "L".into(), sym: "(".into() },
            CnfRule::Terminal { lhs: "R".into(), sym: ")".into() },
        ],
    };
    assert!(cyk_accepts(&g, &["(", ")"]));
    assert!(cyk_accepts(&g, &["(", "(", ")", "(", ")", ")"]));
    assert!(!cyk_accepts(&g, &["(", "(", ")"]));
    assert!(!cyk_accepts(&g, &[")", "("]));
}

#[test]
fn cyk_parses_ambiguous_english_np_vp() {
    // Classic "she eats a fish with a fork" CNF grammar
    let g = CnfGrammar {
        start: "S".into(),
        rules: vec![
            CnfRule::Binary { lhs: "S".into(), left: "NP".into(), right: "VP".into() },
            CnfRule::Binary { lhs: "VP".into(), left: "VP".into(), right: "PP".into() },
            CnfRule::Binary { lhs: "VP".into(), left: "V".into(), right: "NP".into() },
            CnfRule::Binary { lhs: "PP".into(), left: "P".into(), right: "NP".into() },
            CnfRule::Binary { lhs: "NP".into(), left: "Det".into(), right: "N".into() },
            CnfRule::Terminal { lhs: "NP".into(), sym: "she".into() },
            CnfRule::Terminal { lhs: "V".into(), sym: "eats".into() },
            CnfRule::Terminal { lhs: "Det".into(), sym: "a".into() },
            CnfRule::Terminal { lhs: "N".into(), sym: "fish".into() },
            CnfRule::Terminal { lhs: "N".into(), sym: "fork".into() },
            CnfRule::Terminal { lhs: "P".into(), sym: "with".into() },
        ],
    };
    assert!(cyk_accepts(&g, &["she", "eats", "a", "fish", "with", "a", "fork"]));
    assert!(!cyk_accepts(&g, &["eats", "she", "fish"]));
}

#[test]
fn cyk_rejects_empty_input() {
    let g = CnfGrammar { start: "S".into(), rules: vec![] };
    assert!(!cyk_accepts(&g, &[]));
}
