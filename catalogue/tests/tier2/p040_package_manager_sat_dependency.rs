#[test]
fn semver_parsing_and_constraints() {
    let caret = Constraint::parse("^1.2.3").unwrap();
    assert!(caret.matches(&Version::new(1, 2, 3)));
    assert!(caret.matches(&Version::new(1, 9, 0)));
    assert!(!caret.matches(&Version::new(2, 0, 0)));

    let tilde = Constraint::parse("~1.2.3").unwrap();
    assert!(tilde.matches(&Version::new(1, 2, 9)));
    assert!(!tilde.matches(&Version::new(1, 3, 0)));

    let range = Constraint::parse(">=1.0.0, <2.0.0").unwrap();
    assert!(range.matches(&Version::new(1, 5, 0)));
    assert!(!range.matches(&Version::new(0, 9, 9)));
    assert!(!range.matches(&Version::new(2, 0, 0)));
}

#[test]
fn resolver_backtracks_to_find_compatible_versions() {
    let mut reg = Registry::new();
    reg.publish(Package {
        name: "app".into(),
        version: Version::new(1, 0, 0),
        deps: vec![
            ("a".into(), Constraint::parse("^1.0.0").unwrap()),
            ("b".into(), Constraint::parse("^1.0.0").unwrap()),
        ],
    });
    // a 1.1 requires core ^2.0, while a 1.0 requires core ^1.0
    reg.publish(Package {
        name: "a".into(),
        version: Version::new(1, 1, 0),
        deps: vec![("core".into(), Constraint::parse("^2.0.0").unwrap())],
    });
    reg.publish(Package {
        name: "a".into(),
        version: Version::new(1, 0, 0),
        deps: vec![("core".into(), Constraint::parse("^1.0.0").unwrap())],
    });
    // b 1.0 requires core ^1.0
    reg.publish(Package {
        name: "b".into(),
        version: Version::new(1, 0, 0),
        deps: vec![("core".into(), Constraint::parse("^1.0.0").unwrap())],
    });
    reg.publish(Package { name: "core".into(), version: Version::new(2, 0, 0), deps: vec![] });
    reg.publish(Package { name: "core".into(), version: Version::new(1, 3, 0), deps: vec![] });

    let solved = resolve(&reg, &[("app".into(), Constraint::parse("*").unwrap())]).unwrap();
    assert_eq!(solved["a"], Version::new(1, 0, 0));
    assert_eq!(solved["b"], Version::new(1, 0, 0));
    assert_eq!(solved["core"], Version::new(1, 3, 0));
}

#[test]
fn resolver_reports_missing_and_unsatisfiable() {
    let reg = Registry::new();
    assert_eq!(
        resolve(&reg, &[("ghost".into(), Constraint::parse("*").unwrap())]),
        Err(ResolveError::MissingPackage("ghost".into()))
    );

    let mut reg2 = Registry::new();
    reg2.publish(Package { name: "x".into(), version: Version::new(1, 0, 0), deps: vec![] });
    assert!(matches!(
        resolve(&reg2, &[("x".into(), Constraint::parse("^2.0.0").unwrap())]),
        Err(ResolveError::Unsatisfiable { .. })
    ));
}
