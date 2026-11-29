//! # poriborton (পরিবর্তন)
//! A Rust crate for interconversion between Unicode and various Bengali ANSI encodings (precisely [Windows-1252](https://en.m.wikipedia.org/wiki/Windows-1252)).
//!
//! ## Supports
//! * Unicode to Bijoy 2000 encoding
//! * Unicode to Bijoy 52 encoding
//!
//! ## Example
//! ```
//! use poriborton::bijoy2000::unicode_to_bijoy;
//! use poriborton::bijoy52::unicode_to_bijoy52;
//!
//! // Converts Unicode to Bijoy 2000 encoding.
//! assert_eq!(unicode_to_bijoy("আমি বাংলায় গান গাই"), "Avwg evsjvq Mvb MvB");
//!
//! // ক্ষ is ¶ in Bijoy 2000 and ÿ in Bijoy 52.
//! assert_eq!(unicode_to_bijoy52("শিক্ষা"), "wkÿv");
//! ```

mod bijoy;
pub mod bijoy2000;
pub mod bijoy52;
pub(crate) mod chars;
mod utility;
