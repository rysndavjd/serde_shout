extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::{string::String, vec::Vec};

use crate::*;

// We have to do this as when `alloc` is disabled `embedded-io` doesnt implement
// `write` trait for `Vec` so a static buffer is used to get around this.
fn buf_to_string(buf: &[u8]) -> String {
    let nil = buf.iter().position(|b| *b == b'\0').unwrap_or(buf.len());
    String::from_utf8(buf[..nil].to_vec()).unwrap()
}

#[cfg(feature = "ser")]
fn key<F: Formatter>(k: &str, formatter: F) -> Result<String, SerError> {
    let mut map = BTreeMap::new();
    map.insert(k, "Value");
    let mut buf = [0u8; 64];
    to_writer(buf.as_mut_slice(), &map, formatter)?;
    Ok(buf_to_string(&buf))
}

#[cfg(feature = "ser")]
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

#[cfg(feature = "ser")]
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

#[cfg(all(feature = "de", feature = "ser"))]
#[derive(serde::Deserialize, serde::Serialize)]
struct Example {
    unit: (),
    option_none: Option<()>,
    integer: u64,
    float: f64,
    string: String,
}

#[cfg(all(feature = "de", feature = "ser"))]
#[test]
fn ser_de_posix() {
    let valid = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example";
    let original = "#Unit variable kinda useless\n unit=Unit option_none=None # A integer\n integer=256 # Pie \nfloat=3.141592653589793 string=Example";

    let de: Example = from_str(original, PosixParser).unwrap();
    let mut buf = [0u8; 128];
    to_writer(buf.as_mut_slice(), &de, PosixCompactFormatter).unwrap();

    assert_eq!(valid, buf_to_string(&buf))
}

#[cfg(all(feature = "alloc", feature = "de", feature = "ser"))]
#[test]
fn ser_de_posix_alloc() {
    let valid = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example";
    let original = "#Unit variable kinda useless\n unit='Unit' option_none=N'on'e # A integer\n integer=256 # Pie \nfloat=3.141592653589793 string='Exam'\"pl\"e";

    let de: Example = from_str(original, PosixParser).unwrap();
    let mut buf = String::new();
    to_writer(unsafe { buf.as_mut_vec() }, &de, PosixCompactFormatter).unwrap();

    assert_eq!(valid, buf)
}

#[cfg(all(feature = "de", feature = "ser"))]
#[test]
fn ser_de_bash() {
    let valid = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example";
    let original = "#Unit variable kinda useless\n unit=Unit option_none=None # A integer\n integer=256 # Pie \nfloat=3.141592653589793 string=Example";

    let de: Example = from_str(original, BashParser).unwrap();
    let mut buf = [0u8; 128];
    to_writer(buf.as_mut_slice(), &de, BashCompactFormatter).unwrap();

    assert_eq!(valid, buf_to_string(&buf))
}

#[cfg(all(feature = "alloc", feature = "de", feature = "ser"))]
#[derive(serde::Serialize, serde::Deserialize)]
struct BashArrayExample {
    unit: (),
    option_none: Option<()>,
    integer: u64,
    float: f64,
    string: String,
    numbers: Vec<u8>,
    strings: Vec<String>,
    array: [u8; 4],
}

#[cfg(all(feature = "alloc", feature = "de", feature = "ser"))]
#[test]
fn ser_de_bash_alloc() {
    let valid = "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers=(10 5 64) strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''') array=(1 2 3 4)";
    let original = "#Unit variable kinda useless\n unit='Unit' option_none=N'on'e # A integer\n integer=256 # Pie \nfloat=3.141592653589793 string='Exam'\"pl\"e #Numbers with inbetween comment\nnumbers=(10 \n#67\n 5 64) strings=('\"Non Nested\"' #Comment\nString 'Are working' ''\\''¯\\_(ツ)_/¯'\\''') array=(1 2 3 4)";

    let de: BashArrayExample = from_str(original, BashParser).unwrap();
    let mut buf = String::new();
    to_writer(unsafe { buf.as_mut_vec() }, &de, BashCompactFormatter).unwrap();

    assert_eq!(valid, buf)
}
