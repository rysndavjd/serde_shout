//! TODO

#![no_std]
#![deny(missing_debug_implementations, missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(all(not(feature = "std"), not(test)))]
extern crate core as std;
#[cfg(any(feature = "std", test))]
extern crate std;

#[cfg(feature = "de")]
mod de;
mod error;
#[cfg(feature = "ser")]
mod ser;
#[cfg(all(test, feature = "alloc"))]
mod tests;

#[cfg(feature = "de")]
pub use crate::de::{Deserializer, from_bytes, from_str};
pub use crate::error::SerError;
#[cfg(feature = "ser")]
pub use crate::ser::{
    BashCompactFormatter, BashPrettyFormatter, ExportCompactFormatter, ExportPrettyFormatter,
    Formatter, PosixCompactFormatter, PosixPrettyFormatter, Serializer, to_writer,
};
#[cfg(feature = "alloc")]
pub use crate::ser::{to_string, to_vec};

#[cfg(all(feature = "std", feature = "no_std"))]
compile_error!("`std` and `no_std` are mutually exclusive");

#[cfg(not(any(feature = "std", feature = "no_std")))]
compile_error!("must enable either `std` or `no_std`");

#[cfg(not(any(feature = "ser", feature = "de")))]
compile_error!("At least one of the features `ser` or `de` must be enabled.");
