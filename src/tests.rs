use alloc::collections::BTreeMap;
use alloc::{string::String, vec::Vec};

use crate::*;

fn key<F: Formatter>(k: &str, formatter: F) -> Result<String, SerError> {
    let mut map = BTreeMap::new();
    map.insert(k, "Value");
    to_string(&map, formatter)
}

#[test]
fn key_valid() {
    assert_eq!(
        key("key", PosixCompactFormatter),
        Ok(String::from("key=Value"))
    );
    assert_eq!(
        key("_unused", PosixCompactFormatter),
        Ok(String::from("_unused=Value"))
    );
    assert_eq!(
        key("Object_Type1", PosixCompactFormatter),
        Ok(String::from("Object_Type1=Value"))
    );

    assert_eq!(
        key("key", PosixPrettyFormatter),
        Ok(String::from("key=Value\n"))
    );
    assert_eq!(
        key("_unused", PosixPrettyFormatter),
        Ok(String::from("_unused=Value\n"))
    );
    assert_eq!(
        key("Object_Type1", PosixPrettyFormatter),
        Ok(String::from("Object_Type1=Value\n"))
    );

    assert_eq!(
        key("key", BashCompactFormatter),
        Ok(String::from("key=Value"))
    );
    assert_eq!(
        key("_unused", BashCompactFormatter),
        Ok(String::from("_unused=Value"))
    );
    assert_eq!(
        key("Object_Type1", BashCompactFormatter),
        Ok(String::from("Object_Type1=Value"))
    );

    assert_eq!(
        key("key", BashPrettyFormatter),
        Ok(String::from("key=Value\n"))
    );
    assert_eq!(
        key("_unused", BashPrettyFormatter),
        Ok(String::from("_unused=Value\n"))
    );
    assert_eq!(
        key("Object_Type1", BashPrettyFormatter),
        Ok(String::from("Object_Type1=Value\n"))
    );

    assert_eq!(
        key("key", ExportCompactFormatter),
        Ok(String::from("export key=Value"))
    );
    assert_eq!(
        key("_unused", ExportCompactFormatter),
        Ok(String::from("export _unused=Value"))
    );
    assert_eq!(
        key("Object_Type1", ExportCompactFormatter),
        Ok(String::from("export Object_Type1=Value"))
    );

    assert_eq!(
        key("key", ExportPrettyFormatter),
        Ok(String::from("export key=Value\n"))
    );
    assert_eq!(
        key("_unused", ExportPrettyFormatter),
        Ok(String::from("export _unused=Value\n"))
    );
    assert_eq!(
        key("Object_Type1", ExportPrettyFormatter),
        Ok(String::from("export Object_Type1=Value\n"))
    );
}

#[test]
fn key_invalid() {
    assert_eq!(key("", PosixCompactFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", PosixCompactFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", PosixCompactFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", PosixCompactFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(key("a b", PosixCompactFormatter), Err(SerError::InvalidKey));
    assert_eq!(key("a=b", PosixCompactFormatter), Err(SerError::InvalidKey));

    assert_eq!(key("", PosixPrettyFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", PosixPrettyFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", PosixPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", PosixPrettyFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(key("a b", PosixPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(key("a=b", PosixPrettyFormatter), Err(SerError::InvalidKey));

    assert_eq!(key("", BashCompactFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", BashCompactFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", BashCompactFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", BashCompactFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(key("a b", BashCompactFormatter), Err(SerError::InvalidKey));
    assert_eq!(key("a=b", BashCompactFormatter), Err(SerError::InvalidKey));

    assert_eq!(key("", BashPrettyFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", BashPrettyFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", BashPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", BashPrettyFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(key("a b", BashPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(key("a=b", BashPrettyFormatter), Err(SerError::InvalidKey));

    assert_eq!(key("", ExportCompactFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", ExportCompactFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", ExportCompactFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", ExportCompactFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(
        key("a b", ExportCompactFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(
        key("a=b", ExportCompactFormatter),
        Err(SerError::InvalidKey)
    );

    assert_eq!(key("", ExportPrettyFormatter), Err(SerError::EmptyKey));
    assert_eq!(
        key("1a", ExportPrettyFormatter),
        Err(SerError::KeyStartsWithDigit)
    );
    assert_eq!(key("-a", ExportPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(
        key("\u{e9}", ExportPrettyFormatter),
        Err(SerError::InvalidKey)
    );
    assert_eq!(key("a b", ExportPrettyFormatter), Err(SerError::InvalidKey));
    assert_eq!(key("a=b", ExportPrettyFormatter), Err(SerError::InvalidKey));
}

#[derive(serde::Deserialize, serde::Serialize)]
struct PosixExample {
    unit: (),
    option_none: Option<()>,
    integer: u64,
    float: f64,
    string: String,
}

#[test]
fn ser_de_posix() {
    let valid = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example";
    let raw_input =
        "unit='Unit' option_none=N'on'e integer=256 float=3.141592653589793 string='Exam'\"pl\"e";

    let de: PosixExample = from_str(raw_input, PosixParser).unwrap();
    let ser = to_string(&de, PosixCompactFormatter).unwrap();

    assert_eq!(valid, ser)
}

// #[derive(serde::Serialize, serde::Deserialize)]
// struct BashExample {
//     unit: (),
//     option_none: Option<()>,
//     integer: u64,
//     float: f64,
//     string: String,
//     numbers: Vec<u8>,
//     strings: Vec<String>,
// }

// #[test]
// fn ser_de_bash() {
//     let original = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers=(10 5 64) strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')";

//     let de: BashExample = from_str(original, BashParser).unwrap();
//     let ser = to_string(&de, BashCompactFormatter).unwrap();

//     assert_eq!(original, ser)
// }
