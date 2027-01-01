#[cfg(feature = "alloc")]
use alloc::string::{String, ToString};

use crate::std::fmt;

/// Errors that can occur while serializing data.
#[non_exhaustive]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum SerError {
    /// Serialization method used is not supported.
    UnsupportedSerialization,
    /// Key was empty.
    EmptyKey,
    /// Float was not finite (`NaN` or infinite).
    FloatNotFinite,
    /// Key started with an ASCII digit.
    KeyStartsWithDigit,
    /// Key contained a character outside `[A-Za-z0-9_]`.
    InvalidKey,
    /// String contained a null byte (`\0`).
    NullByte,
    /// Value contains invalid UTF-8.
    InvalidUtf8,
    /// The underlying writer returned an IO error.
    IoError,
    /// Custom message produced through [`serde::ser::Error::custom`].
    Custom(CustomMsg),
}

impl fmt::Display for SerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SerError::UnsupportedSerialization => {
                write!(f, "serialization method used is not supported")
            }
            SerError::EmptyKey => write!(f, "key was empty"),
            SerError::FloatNotFinite => {
                write!(f, "float was not finite (`NaN` or infinite)")
            }
            SerError::KeyStartsWithDigit => write!(f, "key started with an ASCII digit"),
            SerError::InvalidKey => {
                write!(f, "key contained a character outside `[A-Za-z0-9_]`")
            }
            SerError::NullByte => {
                write!(f, "string contained a null byte (`\\0`)")
            }
            SerError::InvalidUtf8 => {
                write!(f, "value contains invalid UTF-8")
            }
            SerError::IoError => {
                write!(f, "the underlying writer returned an IO error")
            }
            SerError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

/// Errors that can occur while deserializing data.
#[non_exhaustive]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum DeError {
    /// Deserialization method used is not supported.
    UnsupportedDeserialization,
    /// Input ended right after an escaping `\`.
    DanglingEscape,
    /// A single-quoted string has no closing `'`.
    UnterminatedSingleQuote,
    /// A double-quoted string has no closing `"`.
    UnterminatedDoubleQuote,
    /// A sequence has no closing delimiter.
    UnterminatedSequence,
    /// Value does not match the unit representation.
    ValueNotUnit,
    /// Value matches neither boolean representation.
    ValueNotBoolean,
    /// Value could not be parsed as `i8`.
    ValueNotI8,
    /// Value could not be parsed as `i16`.
    ValueNotI16,
    /// Value could not be parsed as `i32`.
    ValueNotI32,
    /// Value could not be parsed as `i64`.
    ValueNotI64,
    /// Value could not be parsed as `u8`.
    ValueNotU8,
    /// Value could not be parsed as `u16`.
    ValueNotU16,
    /// Value could not be parsed as `u32`.
    ValueNotU32,
    /// Value could not be parsed as `u64`.
    ValueNotU64,
    /// Value could not be parsed as `f32`.
    ValueNotF32,
    /// Value could not be parsed as `f64`.
    ValueNotF64,
    /// Value is not a single `char`.
    ValueNotChar,
    /// String is empty.
    EmptyString,
    /// Key is empty.
    EmptyKey,
    /// Key started with `[0-9]`.
    KeyStartsWithDigit,
    /// Key contained a character outside `[A-Za-z0-9_]`.
    InvalidKey,
    /// Key is not followed by `=`.
    MissingEqualSeparator,
    /// A sequence was expected, but the value does not start with `(`.
    ExpectedArrayStart,
    /// Input ended before the closing `)` of an array.
    UnterminatedArray,
    /// Array has more elements than the target type reads.
    UnreadArrayElements,
    /// Array syntax or a metacharacter appeared where it is not allowed.
    UnexpectedArrayToken,
    /// An array was requested while already inside an array.
    NestedArray,
    /// String contained a null byte (`\0`).
    NullByte,
    /// Value contains invalid UTF-8.
    InvalidUtf8,
    /// The underlying writer returned an IO error.
    IoError,
    /// Parser specific error. This will change in future to allow parsers to output
    /// what the error actual is instead of just outputing this generic error.
    ParserError,
    #[cfg(not(feature = "alloc"))]
    /// Allocation is required to deserialize the given value.
    AllocationRequired,
    /// Custom message produced through [`serde::de::Error::custom`].
    Custom(CustomMsg),
}

impl fmt::Display for DeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeError::UnsupportedDeserialization => {
                write!(f, "deserialization method used is not supported")
            }
            DeError::DanglingEscape => {
                write!(f, "input ended after an escaping backslash")
            }
            DeError::UnterminatedSingleQuote => {
                write!(f, "unterminated single quoted string")
            }
            DeError::UnterminatedDoubleQuote => {
                write!(f, "unterminated double quoted string")
            }
            DeError::UnterminatedSequence => {
                write!(f, "unterminated sequence")
            }
            DeError::ValueNotUnit => {
                write!(f, "value does not match the unit representation")
            }
            DeError::ValueNotBoolean => {
                write!(f, "value is not a boolean")
            }
            DeError::ValueNotI8 => {
                write!(f, "value is not a valid `i8`")
            }
            DeError::ValueNotI16 => {
                write!(f, "value is not a valid `i16`")
            }
            DeError::ValueNotI32 => {
                write!(f, "value is not a valid `i32`")
            }
            DeError::ValueNotI64 => {
                write!(f, "value is not a valid `i64`")
            }
            DeError::ValueNotU8 => {
                write!(f, "value is not a valid `u8`")
            }
            DeError::ValueNotU16 => {
                write!(f, "value is not a valid `u16`")
            }
            DeError::ValueNotU32 => {
                write!(f, "value is not a valid `u32`")
            }
            DeError::ValueNotU64 => {
                write!(f, "value is not a valid `u64`")
            }
            DeError::ValueNotF32 => {
                write!(f, "value is not a valid `f32`")
            }
            DeError::ValueNotF64 => {
                write!(f, "value is not a valid `f64`")
            }
            DeError::ValueNotChar => {
                write!(f, "value is not a single `char`")
            }
            DeError::EmptyString => {
                write!(f, "string is empty")
            }
            DeError::EmptyKey => {
                write!(f, "key is empty")
            }
            DeError::KeyStartsWithDigit => write!(f, "key started with an ASCII digit"),
            DeError::InvalidKey => {
                write!(f, "key contained a character outside `[A-Za-z0-9_]`")
            }
            DeError::MissingEqualSeparator => {
                write!(f, "key is not followed by `=`")
            }
            DeError::ExpectedArrayStart => {
                write!(f, "expected `(` at the start of an array")
            }
            DeError::UnterminatedArray => {
                write!(f, "array is missing its closing `)`")
            }
            DeError::UnreadArrayElements => {
                write!(f, "array has more elements than expected")
            }
            DeError::UnexpectedArrayToken => {
                write!(f, "unexpected token in or around an array")
            }
            DeError::NestedArray => {
                write!(f, "nested arrays are not supported")
            }
            DeError::NullByte => {
                write!(f, "string contained a null byte (`\\0`)")
            }
            DeError::InvalidUtf8 => {
                write!(f, "value contains invalid UTF-8")
            }
            DeError::IoError => {
                write!(f, "the underlying writer returned an IO error")
            }
            DeError::ParserError => {
                write!(f, "parser error")
            }
            #[cfg(not(feature = "alloc"))]
            DeError::AllocationRequired => {
                write!(
                    f,
                    "allocation required to deserialize value (alloc disabled)"
                )
            }
            DeError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

/// Custom message produced through [`serde::ser::Error::custom`].
#[repr(transparent)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct CustomMsg {
    #[cfg(feature = "alloc")]
    msg: String,
}

impl fmt::Display for CustomMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[cfg(feature = "alloc")]
        {
            write!(f, "{}", self.msg)
        }
        #[cfg(not(feature = "alloc"))]
        {
            write!(f, "custom message discarded (alloc disabled)")
        }
    }
}

#[cfg(feature = "alloc")]
impl From<String> for CustomMsg {
    fn from(v: String) -> Self {
        Self { msg: v }
    }
}

#[cfg(feature = "alloc")]
impl From<&str> for CustomMsg {
    fn from(v: &str) -> Self {
        Self { msg: v.to_string() }
    }
}

#[cfg(feature = "alloc")]
impl serde::ser::Error for SerError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        SerError::Custom(CustomMsg {
            msg: msg.to_string(),
        })
    }
}

#[cfg(not(feature = "alloc"))]
impl serde::ser::Error for SerError {
    fn custom<T: fmt::Display>(_msg: T) -> Self {
        SerError::Custom(CustomMsg {})
    }
}

#[cfg(feature = "std")]
impl From<std::io::Error> for SerError {
    fn from(_: std::io::Error) -> Self {
        SerError::IoError
    }
}

#[cfg(feature = "no_std")]
impl<E: embedded_io::Error> From<E> for SerError {
    fn from(_: E) -> Self {
        SerError::IoError
    }
}

#[cfg(feature = "alloc")]
impl serde::de::Error for DeError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        DeError::Custom(CustomMsg {
            msg: msg.to_string(),
        })
    }
}

#[cfg(not(feature = "alloc"))]
impl serde::de::Error for DeError {
    fn custom<T: fmt::Display>(_msg: T) -> Self {
        DeError::Custom(CustomMsg {})
    }
}

#[cfg(feature = "std")]
impl From<std::io::Error> for DeError {
    fn from(_: std::io::Error) -> Self {
        DeError::IoError
    }
}

#[cfg(feature = "no_std")]
impl<E: embedded_io::Error> From<E> for DeError {
    fn from(_: E) -> Self {
        DeError::IoError
    }
}

impl crate::std::error::Error for SerError {}
impl crate::std::error::Error for DeError {}
