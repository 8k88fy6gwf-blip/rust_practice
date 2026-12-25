#[test]
fn parses_struct_with_attributes() {
    let src = r#"
        pub struct Packet {
            #[wire(tag = 7)]
            pub id: u32,
            #[wire(skip)]
            cached: bool,
            name: String,
            payload: Vec<u8>,
            meta: Header,
        }
    "#;
    let spec = parse_struct_spec(src).unwrap();
    assert_eq!(spec.name, "Packet");
    assert_eq!(spec.fields.len(), 5);
    assert_eq!(spec.fields[0].tag, Some(7));
    assert_eq!(spec.fields[0].ty, FieldType::U32);
    assert!(spec.fields[1].skip);
    assert_eq!(spec.fields[2].ty, FieldType::String);
    assert_eq!(spec.fields[3].ty, FieldType::Bytes);
    assert_eq!(spec.fields[4].ty, FieldType::Custom("Header".into()));
}

#[test]
fn generates_wire_encode_skipping_flagged_fields() {
    let src = r#"
        struct Msg {
            #[wire(tag = 1)]
            seq: u64,
            #[wire(skip)]
            secret_cache: u32,
            ok: bool,
        }
    "#;
    let spec = parse_struct_spec(src).unwrap();
    let code = generate_wire_encode(&spec);
    assert!(code.contains("impl WireEncode for Msg"));
    assert!(code.contains("1u32.to_le_bytes()"));
    assert!(code.contains("self.seq.to_le_bytes()"));
    assert!(code.contains("u8::from(self.ok)"));
    assert!(!code.contains("secret_cache"));
}

#[test]
fn rejects_invalid_specs() {
    assert_eq!(parse_struct_spec("fn foo() {}"), Err(SpecError::MissingStructHeader));
    assert!(matches!(
        parse_struct_spec("struct Bad {\n #[wire(bogus)]\n x: u8\n}"),
        Err(SpecError::InvalidAttribute(_))
    ));
}
