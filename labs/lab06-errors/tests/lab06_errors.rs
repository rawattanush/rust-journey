use lab06_errors::*;

#[test]
fn q1_display() {
    assert_eq!(ParseError::MissingEquals.to_string(), "missing '='");
    assert_eq!(ParseError::BadNumber("x".into()).to_string(), "bad number: x");
}

#[test]
fn q2_parse_pair() {
    assert_eq!(parse_pair(" name = rust "), Ok(("name".into(), "rust".into())));
    assert_eq!(parse_pair("novalue"), Err(ParseError::MissingEquals));
    assert_eq!(parse_pair(" = 3"), Err(ParseError::EmptyKey));
}

#[test]
fn q3_parse_port() {
    assert_eq!(parse_port("port=8080"), Ok(8080));
    assert_eq!(parse_port("port=99999"), Err(ParseError::BadNumber("99999".into())));
    assert_eq!(parse_port("port"), Err(ParseError::MissingEquals));
}

#[test]
fn q4_sum_all() {
    assert_eq!(sum_all("1, 2, 3"), Ok(6));
    assert!(sum_all("1, two").is_err());
}

#[test]
fn q5_safe_div() {
    assert_eq!(safe_div(7, 2), Some(3));
    assert_eq!(safe_div(1, 0), None);
    assert_eq!(safe_div(i32::MIN, -1), None);
}
