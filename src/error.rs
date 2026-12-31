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

/// Errors that can occur while serializing data.
#[non_exhaustive]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum DeError {
    /// Deserialization method used is not supported.
    UnsupportedDeserialization,
    ValueDanglingEscape,
    ValueUnterminatedSingleQuote,
    ValueUnterminatedDoubleQuote,
    ValueUnterminatedSequence,
    ValueNotUnit,
    ValueNotBoolean,
    ValueNotI8,
    ValueNotI16,
    ValueNotI32,
    ValueNotI64,
    ValueNotU8,
    ValueNotU16,
    ValueNotU32,
    ValueNotU64,
    ValueNotF32,
    ValueNotF64,
    ValueNotChar,
    EmptyString,
    // Key is empty.
    EmptyKey,
    /// Key started with `[0-9]`.
    KeyStartsWithDigit,
    /// Key contained a character outside `[A-Za-z0-9_]`.
    InvalidKey,
    MissingEqualSeparator,
    ExpectedArrayStart,
    UnterminatedArray,
    UnreadArrayElements,
    UnexpectedArrayToken,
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
    /// Custom message produced through [`serde::ser::Error::custom`].
    Custom(CustomMsg),
}

impl fmt::Display for DeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeError::UnsupportedDeserialization => {
                write!(f, "deserialization method used is not supported")
            }
            DeError::ValueDanglingEscape => {
                write!(f, "TODO!")
            }
            DeError::ValueUnterminatedSingleQuote => {
                write!(f, "TODO!")
            }
            DeError::ValueUnterminatedDoubleQuote => {
                write!(f, "TODO!")
            }
            DeError::ValueUnterminatedSequence => {
                write!(f, "TODO!")
            }
            DeError::ValueNotUnit => {
                write!(f, "TODO!")
            }
            DeError::ValueNotBoolean => {
                write!(f, "TODO!")
            }
            DeError::ValueNotI8 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotI16 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotI32 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotI64 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotU8 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotU16 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotU32 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotU64 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotF32 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotF64 => {
                write!(f, "TODO!")
            }
            DeError::ValueNotChar => {
                write!(f, "TODO!")
            }
            DeError::EmptyString => {
                write!(f, "TODO!")
            }
            DeError::EmptyKey => {
                write!(f, "TODO!")
            }
            DeError::KeyStartsWithDigit => write!(f, "key started with an ASCII digit"),
            DeError::InvalidKey => {
                write!(f, "key contained a character outside `[A-Za-z0-9_]`")
            }
            DeError::MissingEqualSeparator => {
                write!(f, "TODO!")
            }
            DeError::ExpectedArrayStart => {
                write!(f, "TODO!")
            }
            DeError::UnterminatedArray => {
                write!(f, "TODO!")
            }
            DeError::UnreadArrayElements => {
                write!(f, "TODO!")
            }
            DeError::UnexpectedArrayToken => {
                write!(f, "TODO!")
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
                write!(f, "Parser used had an error.")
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
