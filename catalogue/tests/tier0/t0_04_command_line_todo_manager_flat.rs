#[test]
fn add_complete_remove_and_filter() {
    let mut todos = TodoList::new();
    let a = todos.add("Write docs").unwrap();
    let b = todos.add("Run tests").unwrap();
    assert_eq!((a, b), (1, 2));

    todos.complete(a).unwrap();
    assert_eq!(todos.list(Some(Status::Done)).len(), 1);
    assert_eq!(todos.list(Some(Status::Pending)).len(), 1);

    let removed = todos.remove(b).unwrap();
    assert_eq!(removed.title, "Run tests");
    assert_eq!(todos.remove(99), Err(TodoError::NotFound(99)));
}

#[test]
fn rejects_empty_title() {
    let mut todos = TodoList::new();
    assert_eq!(todos.add("   "), Err(TodoError::EmptyTitle));
}

#[test]
fn serialize_deserialize_round_trip() {
    let mut todos = TodoList::new();
    let a = todos.add("First").unwrap();
    todos.add("Second").unwrap();
    todos.complete(a).unwrap();

    let raw = todos.serialize();
    let mut loaded = TodoList::deserialize(&raw).unwrap();
    assert_eq!(loaded.list(None).len(), 2);
    assert_eq!(loaded.list(Some(Status::Done))[0].id, 1);

    let c = loaded.add("Third").unwrap();
    assert_eq!(c, 3);
}

#[test]
fn deserialize_reports_bad_line() {
    assert!(matches!(
        TodoList::deserialize("1\t9\tInvalid flag"),
        Err(TodoError::ParseError(_))
    ));
    assert!(matches!(
        TodoList::deserialize("not a valid line"),
        Err(TodoError::ParseError(_))
    ));
}
