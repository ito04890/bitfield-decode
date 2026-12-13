use bitfield::{decode, parse_fields, parse_value, render, Field};

#[test]
fn parses_trimmed_field_names() {
    let names = parse_fields(" a, b , c ").expect("spec should parse");
    assert_eq!(names, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
}

#[test]
fn rejects_duplicate_field_names() {
    let error = parse_fields("a,b,a").expect_err("duplicate should fail");
    assert!(error.to_string().contains("appears more than once"));
}

#[test]
fn rejects_empty_specs_and_fields() {
    let spec_error = parse_fields("  ").expect_err("empty spec should fail");
    assert!(spec_error.to_string().contains("spec cannot be empty"));

    let field_error = parse_fields("a,,b").expect_err("empty field should fail");
    assert!(field_error.to_string().contains("cannot be empty"));
}

#[test]
fn parses_decimal_hex_and_binary_values() {
    assert_eq!(parse_value("11").unwrap(), 11);
    assert_eq!(parse_value("0x0b").unwrap(), 11);
    assert_eq!(parse_value("0b1011").unwrap(), 11);
}

#[test]
fn reports_bad_values() {
    let error = parse_value("nope").expect_err("invalid value should fail");
    assert!(error.to_string().contains("cannot parse"));
}

#[test]
fn decodes_named_bits() {
    let names = parse_fields("a,b,c,d").unwrap();
    let fields = decode(11, &names);
    assert_eq!(
        fields,
        vec![
            Field { name: "a".to_string(), bit: 0, is_set: true },
            Field { name: "b".to_string(), bit: 1, is_set: true },
            Field { name: "c".to_string(), bit: 2, is_set: false },
            Field { name: "d".to_string(), bit: 3, is_set: true },
        ]
    );
}

#[test]
fn renders_all_fields_by_default() {
    let names = parse_fields("a,b,c,d").unwrap();
    let fields = decode(11, &names);
    let output = render(&fields, false);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with(" 0 a"));
    assert!(lines[0].ends_with("on"));
    assert!(lines[2].starts_with(" 2 c"));
    assert!(lines[2].ends_with("off"));
}

#[test]
fn renders_only_set_fields_when_requested() {
    let names = parse_fields("a,b,c,d").unwrap();
    let fields = decode(11, &names);
    let output = render(&fields, true);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with(" 0 a"));
    assert!(lines[1].starts_with(" 1 b"));
    assert!(lines[2].starts_with(" 3 d"));
}

#[test]
fn zero_value_renders_nothing_when_set_only() {
    let names = parse_fields("a,b").unwrap();
    let fields = decode(0, &names);
    assert_eq!(render(&fields, true), "");
}
