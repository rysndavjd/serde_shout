use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::f64::consts::PI;

use crate::*;

fn key(k: &str) -> Result<String, SerError> {
    let mut map = BTreeMap::new();
    map.insert(k, 1u8);
    to_string(PosixCompactFormatter, &map)
}

fn value(input: &str) -> Result<String, SerError> {
    to_string(PosixCompactFormatter, &input)
}

#[test]
fn key_valid() {
    assert_eq!(key("key"), Ok(String::from("key=1")));
    assert_eq!(key("_unused"), Ok(String::from("_unused=1")));
    assert_eq!(key("Object_Type1"), Ok(String::from("Object_Type1=1")));
}

#[test]
fn key_invalid() {
    assert_eq!(key(""), Err(SerError::EmptyKey));
    assert_eq!(key("1a"), Err(SerError::KeyStartsWithDigit));
    assert_eq!(key("-a"), Err(SerError::InvalidKey));
    assert_eq!(key("\u{e9}"), Err(SerError::InvalidKey));
    assert_eq!(key("a b"), Err(SerError::InvalidKey));
    assert_eq!(key("a=b"), Err(SerError::InvalidKey));
}

#[test]
fn value_valid() {
    assert_eq!(value("a+b-c.d/e:f@g]h_i09").unwrap(), "a+b-c.d/e:f@g]h_i09");

    assert_eq!(value("").unwrap(), "''");
    assert_eq!(value("test").unwrap(), "test");
    assert_eq!(value("121").unwrap(), "121");
    assert_eq!(value("hello world").unwrap(), "'hello world'");
    assert_eq!(value("$HOME").unwrap(), "'$HOME'");
    assert_eq!(value("a\\b").unwrap(), "'a\\b'");
    assert_eq!(value("say \"hi\"").unwrap(), "'say \"hi\"'");
    assert_eq!(value("a\nb").unwrap(), "'a\nb'");
    assert_eq!(value("it's").unwrap(), "'it'\\''s'");
    assert_eq!(value("it's $5").unwrap(), "'it'\\''s $5'");
    assert_eq!(value("it's a\\b").unwrap(), "'it'\\''s a\\b'");
    assert_eq!(value("it's \"x\"").unwrap(), "'it'\\''s \"x\"'");
    assert_eq!(value("it's\nmore").unwrap(), "'it'\\''s\nmore'");
}

#[test]
fn value_invalid() {
    assert_eq!(value("a\0b"), Err(SerError::NullByte));
    assert_eq!(value("a b\0"), Err(SerError::NullByte));
}

#[test]
fn empty_in_seq() {
    let items = ["", "a"].to_vec();
    assert_eq!(
        to_string(PosixCompactFormatter, &items).unwrap(),
        "''\\'''\\'' a'"
    );
    assert_eq!(to_string(BashCompactFormatter, &items).unwrap(), "('' a)");
}

#[derive(serde::Serialize)]
struct ValidExample {
    unit: (),
    option_none: Option<()>,
    integer: u64,
    float: f64,
    string: String,
    numbers: Vec<u8>,
    strings: Vec<&'static str>,
}

fn valid_example() -> ValidExample {
    ValidExample {
        unit: (),
        option_none: None,
        integer: 256,
        float: PI,
        string: String::from("Example"),
        numbers: [10, 5, 64].to_vec(),
        strings: ["\"Non Nested\"", "String", "Are working", "'¯\\_(ツ)_/¯'"].to_vec(),
    }
}

#[test]
fn posix_compact() {
    assert_eq!(
        to_string(PosixCompactFormatter, &valid_example()).unwrap(),
        "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers='10 5 64' strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''"
    );
}

#[test]
fn posix_pretty() {
    assert_eq!(
        to_string(PosixPrettyFormatter, &valid_example()).unwrap(),
        "unit=Unit
option_none=None
integer=256
float=3.141592653589793
string=Example
numbers='10 5 64'
strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''
"
    );
}

#[test]
fn bash_compact() {
    assert_eq!(
        to_string(BashCompactFormatter, &valid_example()).unwrap(),
        "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers=(10 5 64) strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')"
    );
}

#[test]
fn bash_pretty() {
    assert_eq!(
        to_string(BashPrettyFormatter, &valid_example()).unwrap(),
        "unit=Unit
option_none=None
integer=256
float=3.141592653589793
string=Example
numbers=(10 5 64)
strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')
"
    );
}

#[test]
fn export_compact() {
    assert_eq!(
        to_string(ExportCompactFormatter, &valid_example()).unwrap(),
        "export unit=Unit;export option_none=None;export integer=256;export float=3.141592653589793;export string=Example;export numbers='10 5 64';export strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''"
    );
}

#[test]
fn export_pretty() {
    assert_eq!(
            to_string(ExportPrettyFormatter, &valid_example()).unwrap(),
            "export unit=Unit
export option_none=None
export integer=256
export float=3.141592653589793
export string=Example
export numbers='10 5 64'
export strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''
"
        );
}
