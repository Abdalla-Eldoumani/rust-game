use crate::MyError;

#[test]
fn parses_an_id() {
    assert_eq!(crate::parse_id("42").unwrap(), 42);
}

#[test]
fn parse_maps_error() {
    assert!(matches!(crate::parse_id("x"), Err(MyError::Parse(_))));
}

#[test]
fn not_found_says_what() {
    assert_eq!(MyError::NotFound("7".to_string()).to_string(), "not found: 7");
}
