//! Unicode to Bijoy 52 encoding.
//!
//! The converter reuses Bijoy 2000's reordering and juktakkhor handling.
//! Only bytes that differ in the Bijoy 52 samples attached to
//! [OpenBangla-Keyboard issue 429](https://github.com/OpenBangla/OpenBangla-Keyboard/issues/429)
//! are overridden here. See that module's override map for the attested pairs.
use phf::phf_map;

use crate::bijoy::{convert, Flavour};

static OVERRIDES: phf::Map<&'static str, &'static str> = phf_map![
    // ক্ষ and ligatures built on it. শিক্ষা is wkÿv and তীক্ষ্ণ is Zxÿè in bijoy52-doc3.txt.
    // ক্ষ্ব is that ক্ষ plus the same ব-ফলা; no sample token contains it.
    "ক্ষ" => "ÿ",
    "ক্ষ্ব" => "ÿ¡",
    "ক্ষ্ণ" => "ÿè",
    "ঙ্ক্ষ" => "•ÿ",
    // ্ত inside ন্ত / স্ত. অন্তর্ভুক্ত is AšÍf©y³ in bijoy52-doc3.txt.
    // ন্ত্ব / স্ত্ব are that ্ত plus the same ব-ফলা; no sample token contains them.
    "ন্ত" => "šÍ",
    "স্ত" => "¯Í",
    "ন্ত্ব" => "šÍ¡",
    "স্ত্ব" => "¯Í¡",
    // ত্ম gave up Í to ্ত. আত্মানুসন্ধান begins AvZ¥ in bijoy52-doc3.txt.
    "ত্ম" => "Z¥",
    // ম্ন gave up æ to র + ু. নিম্নপদে → wb¤œc‡`.
    "ম্ন" => "¤œ",
    // ল-ফলা took ø; স্ন moved to স + ্ন-ফলা. স্নিগ্ধ → wmœ».
    "স্ন" => "mœ",
    "শ্ল" => "kø",
    "গ্ল" => "Mø",
    "ল্ল" => "jø",
    "প্ল" => "cø",
    "ব্ল" => "eø",
    // শ্র uses Ö, the same র-ফলা as গ্র / প্র. মিশ্র → wgkÖ.
    "শ্র" => "kÖ",
    // প inside স্প and ম্প. সম্পদ is m¤ú` and সম্প্রদায় uses ¤úÖ in bijoy52-doc3.txt.
    // স্প্র / স্প্ল apply that same প and ল-ফলা swap; no sample token contains them.
    "স্প" => "¯ú",
    "স্প্র" => "¯úÖ",
    "স্প্ল" => "¯úø",
    "ম্প" => "¤ú",
    "ম্প্র" => "¤úÖ",
    // দ্ঘ. দ্বারোদ্ঘাটনের in bijoy52-doc3.txt contains ˜N.
    "দ্ঘ" => "˜N",
    // হ্র. The samples only contain it in শহীদুল্লাহ্র (`knx`yjøvn«`).
    "হ্র" => "n«",
    // ণ্ণ. ক্ষুণ্ণ → ÿzYœ and বিষণ্ণ → welYœ in bijoy52-doc3.txt.
    "ণ্ণ" => "Yœ",
    // ষ্প, same প shift as স্প / ম্প. নিষ্পেষণ and ভ্রাতুষ্পুত্রী in bijoy52-doc3.txt.
    "ষ্প" => "®ú",
    // গ্দ. দিগ্দর্শন in bijoy52-doc3.txt uses º. Bijoy 2000 has no ligature for it.
    "গ্দ" => "º",
];

/// Convert Unicode `input` text to Bijoy 52 encoding.
///
/// # Example
/// ```
/// use poriborton::bijoy52::unicode_to_bijoy52;
/// # fn main() {
/// // Attested in the Bijoy 52 samples on OpenBangla-Keyboard issue 429:
/// // শিক্ষা is wkÿv there, and wk¶v in Bijoy 2000.
/// assert_eq!(unicode_to_bijoy52("শিক্ষা"), "wkÿv");
/// # }
/// ```
pub fn unicode_to_bijoy52(input: &str) -> String {
    convert(input, &OVERRIDES, Flavour::Bijoy52)
}
