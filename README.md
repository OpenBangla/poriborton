# poriborton (পরিবর্তন)
[![Build Status](https://github.com/OpenBangla/poriborton/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/OpenBangla/poriborton/actions?query=branch%3Amain)
[![crates.io](https://img.shields.io/crates/v/poriborton.svg)](https://crates.io/crates/poriborton)
[![docs.rs](https://docs.rs/poriborton/badge.svg)](https://docs.rs/poriborton/latest/poriborton)
[![Rust](https://img.shields.io/badge/rust-1.63.0%2B-blue.svg?maxAge=3600)](https://github.com/OpenBangla/riti)

A Rust crate for interconversion between Unicode and various Bengali ANSI encodings (precisely [Windows-1252](https://en.m.wikipedia.org/wiki/Windows-1252)).

## Supports
* Unicode to Bijoy 2000 encoding
* Unicode to Bijoy 52 encoding

## Example
```rust
use poriborton::bijoy2000::unicode_to_bijoy;
use poriborton::bijoy52::unicode_to_bijoy52;

fn main() {
    // Converts Unicode to Bijoy 2000 encoding.
    assert_eq!(unicode_to_bijoy("আমি বাংলায় গান গাই"), "Avwg evsjvq Mvb MvB");

    // ক্ষ is ¶ in Bijoy 2000 and ÿ in Bijoy 52.
    // wkÿv is the Bijoy 52 spelling of শিক্ষা in the samples attached to
    // https://github.com/OpenBangla/OpenBangla-Keyboard/issues/429
    assert_eq!(unicode_to_bijoy52("শিক্ষা"), "wkÿv");
}
```

## Acknowledgement
* [Avro Keyboard](https://github.com/mugli/Avro-Keyboard/) - Unicode to Bijoy2000 encoding conversion implementation.
* [bondhon](https://github.com/banglakit/bondhon) - An encoding conversion library for the Bengali (বাংলা) script.
* [বাংলা যুক্তবর্ণের তালিকা](https://bn.wikibooks.org/wiki/%E0%A6%AC%E0%A6%BE%E0%A6%82%E0%A6%B2%E0%A6%BE_%E0%A6%AF%E0%A7%81%E0%A6%95%E0%A7%8D%E0%A6%A4%E0%A6%BE%E0%A6%95%E0%A7%8D%E0%A6%B7%E0%A6%B0) - উইকিবই বাংলা
