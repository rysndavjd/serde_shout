#[cfg(feature = "ser")]
mod ser {
    use alloc::collections::BTreeMap;
    use alloc::{string::String, vec::Vec};
    use std::f64::consts::PI;

    use crate::*;

    fn key<F: Formatter>(k: &str, formatter: F) -> Result<String, SerError> {
        let mut map = BTreeMap::new();
        map.insert(k, "Value");
        to_string(formatter, &map)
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

    #[derive(serde::Serialize)]
    struct PosixValidExample {
        unit: (),
        option_none: Option<()>,
        integer: u64,
        float: f64,
        string: String,
    }

    fn posix_valid_example() -> PosixValidExample {
        PosixValidExample {
            unit: (),
            option_none: None,
            integer: 256,
            float: PI,
            string: String::from("Example"),
        }
    }

    #[test]
    fn posix_compact() {
        assert_eq!(
            to_string(PosixCompactFormatter, &posix_valid_example()).unwrap(),
            "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example"
        );
    }

    #[test]
    fn posix_pretty() {
        assert_eq!(
            to_string(PosixPrettyFormatter, &posix_valid_example()).unwrap(),
            "unit=Unit
option_none=None
integer=256
float=3.141592653589793
string=Example
"
        );
    }

    #[test]
    fn export_compact() {
        assert_eq!(
            to_string(ExportCompactFormatter, &posix_valid_example()).unwrap(),
            "export unit=Unit;export option_none=None;export integer=256;export float=3.141592653589793;export string=Example"
        );
    }

    #[test]
    fn export_pretty() {
        assert_eq!(
            to_string(ExportPrettyFormatter, &posix_valid_example()).unwrap(),
            "export unit=Unit
export option_none=None
export integer=256
export float=3.141592653589793
export string=Example
"
        );
    }

    #[derive(serde::Serialize)]
    struct BashValidExample {
        unit: (),
        option_none: Option<()>,
        integer: u64,
        float: f64,
        string: String,
        numbers: Vec<u8>,
        strings: Vec<&'static str>,
    }

    fn bash_valid_example() -> BashValidExample {
        BashValidExample {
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
    fn bash_compact() {
        assert_eq!(
            to_string(BashCompactFormatter, &bash_valid_example()).unwrap(),
            "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers=(10 5 64) strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')"
        );
    }

    #[test]
    fn bash_pretty() {
        assert_eq!(
            to_string(BashPrettyFormatter, &bash_valid_example()).unwrap(),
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
}

#[cfg(feature = "de")]
mod de {
    use alloc::{string::String, vec::Vec};
    use std::println;

    use serde::Deserialize;

    use crate::de::*;

    #[derive(Debug, Deserialize)]
    struct Item {
        Yes: Vec<u8>,
    }

    // #[test]
    // fn ya() {
    //     let t: Item = from_str("Yes=ye' fsc 's", PosixParser).unwrap();

    //     println!("{:?}", t);
    // }
}

// fn value(input: &str) -> Result<String, SerError> {
//     to_string(PosixCompactFormatter, &input)
// }

// #[test]
// fn value_valid() {
//     assert_eq!(value("a+b-c.d/e:f@g]h_i09").unwrap(), "a+b-c.d/e:f@g]h_i09");

//     assert_eq!(value("").unwrap(), "''");
//     assert_eq!(value("test").unwrap(), "test");
//     assert_eq!(value("121").unwrap(), "121");
//     assert_eq!(value("hello world").unwrap(), "'hello world'");
//     assert_eq!(value("$HOME").unwrap(), "'$HOME'");
//     assert_eq!(value("a\\b").unwrap(), "'a\\b'");
//     assert_eq!(value("say \"hi\"").unwrap(), "'say \"hi\"'");
//     assert_eq!(value("a\nb").unwrap(), "'a\nb'");
//     assert_eq!(value("it's").unwrap(), "'it'\\''s'");
//     assert_eq!(value("it's $5").unwrap(), "'it'\\''s $5'");
//     assert_eq!(value("it's a\\b").unwrap(), "'it'\\''s a\\b'");
//     assert_eq!(value("it's \"x\"").unwrap(), "'it'\\''s \"x\"'");
//     assert_eq!(value("it's\nmore").unwrap(), "'it'\\''s\nmore'");
// }

// #[test]
// fn value_invalid() {
//     assert_eq!(value("a\0b"), Err(SerError::NullByte));
//     assert_eq!(value("a b\0"), Err(SerError::NullByte));
// }

// #[test]
// fn empty_in_seq() {
//     let items = ["", "a"].to_vec();
//     assert_eq!(
//         to_string(PosixCompactFormatter, &items).unwrap(),
//         "''\\'''\\'' a'"
//     );
//     assert_eq!(to_string(BashCompactFormatter, &items).unwrap(), "('' a)");
// }

// #[derive(serde::Serialize)]
// struct ValidExample {
//     unit: (),
//     option_none: Option<()>,
//     integer: u64,
//     float: f64,
//     string: String,
//     numbers: Vec<u8>,
//     strings: Vec<&'static str>,
// }

// fn valid_example() -> ValidExample {
//     ValidExample {
//         unit: (),
//         option_none: None,
//         integer: 256,
//         float: PI,
//         string: String::from("Example"),
//         numbers: [10, 5, 64].to_vec(),
//         strings: ["\"Non Nested\"", "String", "Are working", "'¯\\_(ツ)_/¯'"].to_vec(),
//     }
// }

// #[test]
// fn posix_compact() {
//     assert_eq!(
//         to_string(PosixCompactFormatter, &valid_example()).unwrap(),
//         "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers='10 5 64' strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''"
//     );
// }

// #[test]
// fn posix_pretty() {
//     assert_eq!(
//         to_string(PosixPrettyFormatter, &valid_example()).unwrap(),
//         "unit=Unit
// option_none=None
// integer=256
// float=3.141592653589793
// string=Example
// numbers='10 5 64'
// strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''
// "
//     );
// }

// #[test]
// fn bash_compact() {
//     assert_eq!(
//         to_string(BashCompactFormatter, &valid_example()).unwrap(),
//         "unit=Unit option_none=None integer=256 float=3.141592653589793 string=Example numbers=(10 5 64) strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')"
//     );
// }

// #[test]
// fn bash_pretty() {
//     assert_eq!(
//         to_string(BashPrettyFormatter, &valid_example()).unwrap(),
//         "unit=Unit
// option_none=None
// integer=256
// float=3.141592653589793
// string=Example
// numbers=(10 5 64)
// strings=('\"Non Nested\"' String 'Are working' ''\\''¯\\_(ツ)_/¯'\\''')
// "
//     );
// }

// #[test]
// fn export_compact() {
//     assert_eq!(
//         to_string(ExportCompactFormatter, &valid_example()).unwrap(),
//         "export unit=Unit;export option_none=None;export integer=256;export float=3.141592653589793;export string=Example;export numbers='10 5 64';export strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''"
//     );
// }

// #[test]
// fn export_pretty() {
//     assert_eq!(
//             to_string(ExportPrettyFormatter, &valid_example()).unwrap(),
//             "export unit=Unit
// export option_none=None
// export integer=256
// export float=3.141592653589793
// export string=Example
// export numbers='10 5 64'
// export strings=''\\''\"Non Nested\"'\\'' String '\\''Are working'\\'' '\\'''\\''¯\\_(ツ)_/¯'\\'''\\'''
// "
//         );
// }
