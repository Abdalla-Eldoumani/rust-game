// Define a public error type `MyError` using thiserror, with two variants:
// - NotFound(String), whose message is "not found: " and then the string
// - Parse(std::num::ParseIntError)
//
// Then change parse_id to return Result<i32, MyError>, with a number that
// doesn't parse coming back as MyError::Parse.
pub fn parse_id(_s: &str) -> Result<i32, String> {
    Err("todo".into())
}
