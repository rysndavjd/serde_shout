#[cfg(feature = "alloc")]
use alloc::{borrow::Cow, vec::Vec};

use serde::de::{
    self, Deserialize, DeserializeSeed, MapAccess, SeqAccess, value::BytesDeserializer,
};

use crate::{error::DeError, std::str::from_utf8};

#[derive(Debug)]
struct ValueDeserializer<'a, 'de, P>
where
    P: Parser,
{
    de: &'a mut Deserializer<'de, P>,
}

impl<'a, 'de, P> de::Deserializer<'de> for &mut ValueDeserializer<'a, 'de, P>
where
    P: Parser,
{
    type Error = DeError;

    fn deserialize_any<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        let bool = if val == self.de.parser.true_repr() {
            true
        } else if val == self.de.parser.false_repr() {
            false
        } else {
            return Err(DeError::ValueNotBoolean);
        };

        visitor.visit_bool(bool)
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_i8(self.de.parser.parse_i8(&val)?)
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_i16(self.de.parser.parse_i16(&val)?)
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_i32(self.de.parser.parse_i32(&val)?)
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_i64(self.de.parser.parse_i64(&val)?)
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_u8(self.de.parser.parse_u8(&val)?)
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_u16(self.de.parser.parse_u16(&val)?)
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_u32(self.de.parser.parse_u32(&val)?)
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_u64(self.de.parser.parse_u64(&val)?)
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_f32(self.de.parser.parse_f32(&val)?)
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_f64(self.de.parser.parse_f64(&val)?)
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        let utf8 = from_utf8(&val).map_err(|_| DeError::InvalidUtf8)?;
        if utf8.len() != 1 {
            return Err(DeError::ValueNotChar);
        }
        visitor.visit_str(utf8)
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_str(from_utf8(&val).map_err(|_| DeError::InvalidUtf8)?)
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[allow(clippy::needless_borrow)]
        visitor.visit_bytes(&val)
    }

    fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        #[cfg(feature = "alloc")]
        {
            match val {
                Cow::Borrowed(v) => visitor.visit_bytes(v),
                Cow::Owned(v) => visitor.visit_byte_buf(v),
            }
        }
        #[cfg(not(feature = "alloc"))]
        visitor.visit_bytes(val)
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let start = self.de.pos;
        let val = P::parse_value(self.de)?;
        if val == self.de.parser.none_repr() {
            return visitor.visit_none();
        }
        self.de.pos = start;
        visitor.visit_some(self)
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let val = P::parse_value(self.de)?;
        if val == self.de.parser.unit_repr() {
            return visitor.visit_unit();
        }

        Err(DeError::ValueNotUnit)
    }

    fn deserialize_unit_struct<V>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        P::validate_seq(self.de)?;
        visitor.visit_seq(self)
    }

    fn deserialize_tuple<V>(self, _: usize, _: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _: &'static str,
        _: usize,
        _: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_map<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_struct<V>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_enum<V>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_identifier<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        P::parse_value(self.de)?;
        visitor.visit_unit()
    }
}

impl<'a, 'de, P> SeqAccess<'de> for &mut ValueDeserializer<'a, 'de, P>
where
    P: Parser,
{
    type Error = DeError;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: DeserializeSeed<'de>,
    {
        P::parse_seq_element(self.de, seed)
    }
}

/// TODO!
#[derive(Debug)]
pub struct Deserializer<'a, P>
where
    P: Parser,
{
    input: &'a [u8],
    parser: P,
    /// Offset into input that has been deserialized.
    pos: usize,
}

impl<'de, P> Deserializer<'de, P>
where
    P: Parser,
{
    /// Creates a deserializer over `input` using `parser` to interpret values.
    #[inline]
    pub fn with_parser(input: &'de [u8], parser: P) -> Self {
        Deserializer {
            input,
            parser,
            pos: 0,
        }
    }
}

impl<'de, P> de::Deserializer<'de> for &mut Deserializer<'de, P>
where
    P: Parser,
{
    type Error = DeError;

    fn deserialize_any<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_bool<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_i8<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_i16<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_i32<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_i64<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_u8<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_u16<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_u32<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_u64<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_f32<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_f64<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_char<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_str<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_string<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_bytes<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_byte_buf<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_option<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_unit<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_unit_struct<V>(self, _: &'static str, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_newtype_struct<V>(self, _: &'static str, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_seq<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_tuple<V>(self, _: usize, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _: &'static str,
        _: usize,
        _: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        visitor.visit_map(VarMapAccess {
            de: self,
            equal_pos: 0,
        })
    }

    fn deserialize_struct<V>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_identifier<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    fn deserialize_ignored_any<V>(self, _: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(DeError::UnsupportedDeserialization)
    }
}

struct VarMapAccess<'a, 'de, P>
where
    P: Parser,
{
    de: &'a mut Deserializer<'de, P>,
    /// Offset of '=' relative to the current pair.
    equal_pos: usize,
}

impl<'a, 'de, P> MapAccess<'de> for VarMapAccess<'a, 'de, P>
where
    P: Parser,
{
    type Error = DeError;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: DeserializeSeed<'de>,
    {
        while self.de.pos < self.de.input.len()
            && self.de.parser.is_pair_separator(self.de.input[self.de.pos])
        {
            self.de.pos += 1;
        }

        let input = &self.de.input[self.de.pos..];
        if input.is_empty() {
            return Ok(None);
        }

        let mut i = 0;
        match input[i] {
            b'\0' => return Err(DeError::NullByte),
            b'=' => return Err(DeError::EmptyKey),
            c if c.is_ascii_digit() => return Err(DeError::KeyStartsWithDigit),
            c if !(c.is_ascii_alphabetic() || c == b'_') => return Err(DeError::InvalidKey),
            _ => i += 1,
        }

        let mut found = false;
        while !found && i < input.len() {
            match input[i] {
                b'\0' => return Err(DeError::NullByte),
                b'=' => found = true,
                c if !(c.is_ascii_alphanumeric() || c == b'_') => {
                    return Err(DeError::InvalidKey);
                }
                _ => i += 1,
            }
        }
        if !found {
            return Err(DeError::MissingEqualSeparator);
        }
        self.equal_pos = i;

        seed.deserialize(BytesDeserializer::new(&input[..self.equal_pos]))
            .map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: DeserializeSeed<'de>,
    {
        self.de.pos += self.equal_pos + 1;

        seed.deserialize(&mut ValueDeserializer { de: self.de })
    }
}

/// Defines how a [`Deserializer`] separates pairs and parses their values.
pub trait Parser {
    #[inline]
    fn is_pair_separator(&self, c: u8) -> bool {
        c.is_ascii_whitespace()
    }

    #[cfg(not(feature = "alloc"))]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<&'a [u8], DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len: usize = 0;

        while val_len < rest.len() && !de.parser.is_pair_separator(rest[val_len]) {
            let c = rest[val_len];

            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if de.parser.is_pair_separator(c) {
                break;
            }

            match c {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'/' | b':' | b'.' => (),
                _ => return Err(DeError::ParserError),
            }

            val_len += 1;
        }

        de.pos += val_len;

        Ok(&rest[..val_len])
    }

    #[cfg(feature = "alloc")]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<Cow<'a, [u8]>, DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len: usize = 0;

        while val_len < rest.len() && !de.parser.is_pair_separator(rest[val_len]) {
            let c = rest[val_len];

            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if de.parser.is_pair_separator(c) {
                break;
            }

            match c {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'/' | b':' | b'.' => (),
                _ => return Err(DeError::ParserError),
            }

            val_len += 1;
        }

        de.pos += val_len;

        Ok(Cow::Borrowed(&rest[..val_len]))
    }

    #[cfg(not(feature = "alloc"))]
    fn parse_seq<'a, P>(_de: &mut Deserializer<'a, P>) -> Result<(), DeError>
    where
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[cfg(not(feature = "alloc"))]
    fn parse_seq_element<'a, T, P>(
        _de: &mut Deserializer<'a, P>,
        _seed: T,
    ) -> Result<Option<T::Value>, DeError>
    where
        T: DeserializeSeed<'a>,
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[cfg(feature = "alloc")]
    fn validate_seq<'a, P>(_de: &mut Deserializer<'a, P>) -> Result<(), DeError>
    where
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[cfg(feature = "alloc")]
    fn parse_seq_element<'a, T, P>(
        _de: &mut Deserializer<'a, P>,
        _seed: T,
    ) -> Result<Option<T::Value>, DeError>
    where
        T: DeserializeSeed<'a>,
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[inline]
    fn true_repr(&self) -> &'static [u8] {
        b"true"
    }

    #[inline]
    fn false_repr(&self) -> &'static [u8] {
        b"false"
    }

    #[inline]
    fn none_repr(&self) -> &'static [u8] {
        b"None"
    }

    #[inline]
    fn unit_repr(&self) -> &'static [u8] {
        b"Unit"
    }

    #[inline]
    fn parse_i8(&self, input: &[u8]) -> Result<i8, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotI8)
    }

    #[inline]
    fn parse_i16(&self, input: &[u8]) -> Result<i16, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotI16)
    }

    #[inline]
    fn parse_i32(&self, input: &[u8]) -> Result<i32, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotI32)
    }

    #[inline]
    fn parse_i64(&self, input: &[u8]) -> Result<i64, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotI64)
    }

    #[inline]
    fn parse_u8(&self, input: &[u8]) -> Result<u8, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotU8)
    }

    #[inline]
    fn parse_u16(&self, input: &[u8]) -> Result<u16, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotU16)
    }

    #[inline]
    fn parse_u32(&self, input: &[u8]) -> Result<u32, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotU32)
    }

    #[inline]
    fn parse_u64(&self, input: &[u8]) -> Result<u64, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotU64)
    }

    #[inline]
    fn parse_f32(&self, input: &[u8]) -> Result<f32, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotF32)
    }

    #[inline]
    fn parse_f64(&self, input: &[u8]) -> Result<f64, DeError> {
        lexical_core::parse(input).map_err(|_| DeError::ValueNotF64)
    }
}

/// Parses `key=value` pairs separated by [ASCII whitespace](u8::is_ascii_whitespace).
///
/// # Keys
/// - Must not be empty.
/// - Must start with `A-Z`, `a-z`, or `_`.
/// - May contain only `A-Z`, `a-z`, `0-9`, or `_` after the first character.
///
/// # Values
/// - May contain only `A-Z`, `a-z`, `0-9`, `-`, `_`, `/`, `:`, or `.`.
///
/// # Limitations
/// Input is split on [ASCII whitespace](u8::is_ascii_whitespace), so a value
/// cannot contain spaces. For `key1=value and stuff`, `key1` will contain only
/// `value`. The rest, `and stuff` may be silently ignored.
#[derive(Debug, Copy, Clone, Default, Hash)]
pub struct SimpleParser;

impl Parser for SimpleParser {}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Default)]
enum State {
    #[default]
    Unquoted,
    SingleQuoted,
    DoubleQuoted,
}

/// TODO!
#[derive(Debug, Copy, Clone, Default, Hash)]
pub struct PosixParser;

impl Parser for PosixParser {
    /// For when allocation is not available we still validate given string to
    /// ensure we do not split values incorrectly for values that are valid.
    #[cfg(not(feature = "alloc"))]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<&'a [u8], DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len = 0;
        let mut borrow = true;
        let mut state = State::Unquoted;
        let mut iter = rest.iter().copied();

        while let Some(c) = iter.next() {
            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if c == b'\\' && state != State::SingleQuoted {
                match iter.next() {
                    Some(escaped_char) => {
                        if escaped_char == b'\0' {
                            return Err(DeError::NullByte);
                        }
                        borrow = false;
                        val_len += 2;
                        continue;
                    }
                    None => return Err(DeError::ValueDanglingEscape),
                }
            }

            match state {
                State::Unquoted => match c {
                    b'\'' => {
                        borrow = false;
                        state = State::SingleQuoted;
                    }
                    b'"' => {
                        borrow = false;
                        state = State::DoubleQuoted;
                    }
                    c if de.parser.is_pair_separator(c) => break,
                    _ => (),
                },
                State::SingleQuoted => {
                    if c == b'\'' {
                        state = State::Unquoted;
                    }
                }
                State::DoubleQuoted => {
                    if c == b'"' {
                        state = State::Unquoted;
                    }
                }
            }
            val_len += 1;
        }

        match state {
            State::SingleQuoted => return Err(DeError::ValueUnterminatedSingleQuote),
            State::DoubleQuoted => return Err(DeError::ValueUnterminatedDoubleQuote),
            State::Unquoted => (),
        }

        de.pos += val_len;

        if borrow {
            return Ok(&rest[..val_len]);
        }
        Err(DeError::AllocationRequired)
    }

    #[cfg(feature = "alloc")]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<Cow<'a, [u8]>, DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len = 0;
        let mut val: Option<Vec<u8>> = None;
        let mut state = State::Unquoted;
        let mut iter = rest.iter().copied();

        while let Some(c) = iter.next() {
            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if c == b'\\' && state != State::SingleQuoted {
                match iter.next() {
                    Some(escaped_char) => {
                        if escaped_char == b'\0' {
                            return Err(DeError::NullByte);
                        }
                        let v = val.get_or_insert_with(|| rest[..val_len].to_vec());
                        match escaped_char {
                            // Line continuation, drop both bytes.
                            b'\n' => (),
                            b'$' | b'`' | b'"' | b'\\' => v.push(escaped_char),
                            _ => {
                                // Inside "", the backslash is literal here.
                                if state == State::DoubleQuoted {
                                    v.push(b'\\');
                                }
                                v.push(escaped_char);
                            }
                        }

                        val_len += 2;
                        continue;
                    }
                    None => return Err(DeError::ValueDanglingEscape),
                }
            }

            match state {
                State::Unquoted => match c {
                    b'\'' => {
                        val.get_or_insert_with(|| rest[..val_len].to_vec());
                        state = State::SingleQuoted;
                    }
                    b'"' => {
                        val.get_or_insert_with(|| rest[..val_len].to_vec());
                        state = State::DoubleQuoted;
                    }
                    c if de.parser.is_pair_separator(c) => break,
                    _ => {
                        if let Some(v) = val.as_mut() {
                            v.push(c);
                        }
                    }
                },
                State::SingleQuoted => match c {
                    b'\'' => state = State::Unquoted,
                    _ => val
                        .as_mut()
                        .expect("INVARIANT: val should be initialized in `State::Unquoted`")
                        .push(c),
                },
                State::DoubleQuoted => match c {
                    b'"' => state = State::Unquoted,
                    _ => val
                        .as_mut()
                        .expect("INVARIANT: val should be initialized in `State::Unquoted`")
                        .push(c),
                },
            }
            val_len += 1;
        }

        match state {
            State::SingleQuoted => return Err(DeError::ValueUnterminatedSingleQuote),
            State::DoubleQuoted => return Err(DeError::ValueUnterminatedDoubleQuote),
            State::Unquoted => (),
        }

        de.pos += val_len;

        Ok(match val {
            Some(v) => Cow::Owned(v),
            None => Cow::Borrowed(&rest[..val_len]),
        })
    }
}

/// TODO!
#[derive(Debug, Copy, Clone, Default, Hash)]
pub struct BashParser;

impl Parser for BashParser {
    /// For when allocation is not available we still validate given string to
    /// ensure we do not split values incorrectly for values that are valid.
    #[cfg(not(feature = "alloc"))]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<&'a [u8], DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len = 0;
        let mut borrow = true;
        let mut state = State::Unquoted;
        let mut iter = rest.iter().copied();

        while let Some(c) = iter.next() {
            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if c == b'\\' && state != State::SingleQuoted {
                match iter.next() {
                    Some(escaped_char) => {
                        if escaped_char == b'\0' {
                            return Err(DeError::NullByte);
                        }
                        borrow = false;
                        val_len += 2;
                        continue;
                    }
                    None => return Err(DeError::ValueDanglingEscape),
                }
            }

            match state {
                State::Unquoted => match c {
                    b'\'' => {
                        borrow = false;
                        state = State::SingleQuoted;
                    }
                    b'"' => {
                        borrow = false;
                        state = State::DoubleQuoted;
                    }
                    c if de.parser.is_pair_separator(c) => break,
                    _ => (),
                },
                State::SingleQuoted => {
                    if c == b'\'' {
                        state = State::Unquoted;
                    }
                }
                State::DoubleQuoted => {
                    if c == b'"' {
                        state = State::Unquoted;
                    }
                }
            }
            val_len += 1;
        }

        match state {
            State::SingleQuoted => return Err(DeError::ValueUnterminatedSingleQuote),
            State::DoubleQuoted => return Err(DeError::ValueUnterminatedDoubleQuote),
            State::Unquoted => (),
        }

        de.pos += val_len;

        if borrow {
            return Ok(&rest[..val_len]);
        }
        Err(DeError::AllocationRequired)
    }

    #[cfg(feature = "alloc")]
    fn parse_value<'a, P>(de: &mut Deserializer<'a, P>) -> Result<Cow<'a, [u8]>, DeError>
    where
        P: Parser,
    {
        let rest = &de.input[de.pos..];

        let mut val_len = 0;
        let mut val: Option<Vec<u8>> = None;
        let mut state = State::Unquoted;
        let mut iter = rest.iter().copied();

        while let Some(c) = iter.next() {
            if c == b'\0' {
                return Err(DeError::NullByte);
            }

            if c == b'\\' && state != State::SingleQuoted {
                match iter.next() {
                    Some(escaped_char) => {
                        if escaped_char == b'\0' {
                            return Err(DeError::NullByte);
                        }
                        let v = val.get_or_insert_with(|| rest[..val_len].to_vec());
                        match escaped_char {
                            // Line continuation, drop both bytes.
                            b'\n' => (),
                            b'$' | b'`' | b'"' | b'\\' => v.push(escaped_char),
                            _ => {
                                // Inside "", the backslash is literal here.
                                if state == State::DoubleQuoted {
                                    v.push(b'\\');
                                }
                                v.push(escaped_char);
                            }
                        }

                        val_len += 2;
                        continue;
                    }
                    None => return Err(DeError::ValueDanglingEscape),
                }
            }

            match state {
                State::Unquoted => match c {
                    b'\'' => {
                        val.get_or_insert_with(|| rest[..val_len].to_vec());
                        state = State::SingleQuoted;
                    }
                    b'"' => {
                        val.get_or_insert_with(|| rest[..val_len].to_vec());
                        state = State::DoubleQuoted;
                    }
                    c if de.parser.is_pair_separator(c) => break,
                    _ => {
                        if let Some(v) = val.as_mut() {
                            v.push(c);
                        }
                    }
                },
                State::SingleQuoted => match c {
                    b'\'' => state = State::Unquoted,
                    _ => val
                        .as_mut()
                        .expect("INVARIANT: val should be initialized in `State::Unquoted`")
                        .push(c),
                },
                State::DoubleQuoted => match c {
                    b'"' => state = State::Unquoted,
                    _ => val
                        .as_mut()
                        .expect("INVARIANT: val should be initialized in `State::Unquoted`")
                        .push(c),
                },
            }
            val_len += 1;
        }

        match state {
            State::SingleQuoted => return Err(DeError::ValueUnterminatedSingleQuote),
            State::DoubleQuoted => return Err(DeError::ValueUnterminatedDoubleQuote),
            State::Unquoted => (),
        }

        de.pos += val_len;

        Ok(match val {
            Some(v) => Cow::Owned(v),
            None => Cow::Borrowed(&rest[..val_len]),
        })
    }

    #[cfg(not(feature = "alloc"))]
    fn validate_seq<'a, P>(_de: &mut Deserializer<'a, P>) -> Result<(), DeError>
    where
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[cfg(not(feature = "alloc"))]
    fn parse_seq_element<'a, T, P>(
        _de: &mut Deserializer<'a, P>,
        _seed: T,
    ) -> Result<Option<T::Value>, DeError>
    where
        T: DeserializeSeed<'a>,
        P: Parser,
    {
        Err(DeError::UnsupportedDeserialization)
    }

    #[cfg(feature = "alloc")]
    fn validate_seq<'a, P>(_de: &mut Deserializer<'a, P>) -> Result<(), DeError>
    where
        P: Parser,
    {
        todo!()
    }

    #[cfg(feature = "alloc")]
    fn parse_seq_element<'a, T, P>(
        _de: &mut Deserializer<'a, P>,
        _seed: T,
    ) -> Result<Option<T::Value>, DeError>
    where
        T: DeserializeSeed<'a>,
        P: Parser,
    {
        todo!()
    }
}

/// Deserialize type `T` using parser `P` from string slice.
pub fn from_str<'de, T, P>(input: &'de str, parser: P) -> Result<T, DeError>
where
    T: Deserialize<'de>,
    P: Parser,
{
    from_bytes(input.as_bytes(), parser)
}

/// Deserialize type `T` using parser `P` from bytes slice.
pub fn from_bytes<'de, T, P>(input: &'de [u8], parser: P) -> Result<T, DeError>
where
    T: Deserialize<'de>,
    P: Parser,
{
    T::deserialize(&mut Deserializer::with_parser(input, parser))
}
