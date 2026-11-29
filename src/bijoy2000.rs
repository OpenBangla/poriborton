//! Unicode to Bijoy 2000 encoding.
use phf::phf_map;

use crate::bijoy::{convert, Flavour};

static OVERRIDES: phf::Map<&'static str, &'static str> = phf_map![
    "স্প্র" => "¯cÖ",
    "স্ত্ব" => "¯—¡",
    "শ্ল" => "k−",
    "ম্প্র" => "¤cÖ",
    "ন্ত্ব" => "š—¡",
    "ঙ্ক্ষ" => "•¶",
    "ক্ষ্ব" => "¶¡",
    "ক্ষ্ণ" => "¶è",
    "হ্র" => "nª",
    "স্প" => "¯c",
    "স্প্ল" => "¯c−",
    "স্ন" => "ø",
    "স্ত" => "¯—",
    "শ্র" => "kª",
    "ল্ল" => "j−",
    "ম্প" => "¤c",
    "ম্ন" => "æ",
    "ব্ল" => "e\u{AD}",
    "প্ল" => "c\u{AD}",
    "ন্ত" => "š—",
    "দ্ঘ" => "™N",
    "ত্ম" => "Í",
    "গ্ল" => "M−",
    "ক্ষ" => "¶",
    "ড়্গ" => "ÿ",
];

/// Convert Unicode `input` text to Bijoy 2000 encoding.
///
/// # Example
/// ```
/// use poriborton::bijoy2000::unicode_to_bijoy;
/// # fn main() {
///
/// assert_eq!(unicode_to_bijoy("বিজয় ২০০০"), "weRq 2000");
/// # }
/// ```
pub fn unicode_to_bijoy(input: &str) -> String {
    convert(input, &OVERRIDES, Flavour::Bijoy2000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_various() {
        assert_eq!(unicode_to_bijoy("কতল"), "KZj");
        assert_eq!(unicode_to_bijoy("সুতরাং"), "myZivs");
        assert_eq!(unicode_to_bijoy("চাঁদ"), "Pvu`");
        assert_eq!(unicode_to_bijoy("দুঃখ"), "`ytL");
        assert_eq!(unicode_to_bijoy("অর্ক"), "AK©");
        assert_eq!(unicode_to_bijoy("কিংকর্তব্যবিমূঢ়"), "wKsKZ©e¨weg~p");
        assert_eq!(
            unicode_to_bijoy("ংঃঅআইঈউঊঋএঐওঔকখগঘঙচছজঝঞটঠডঢণতথদধনপফবভমযরলশষসহঢ়ড়য়য"),
            "stAAvBCDEFGHIJKLMNOPQRSTUVWXYZ_`abcdefghijklmnpoqh"
        );
        assert_eq!(unicode_to_bijoy("০১২৩৪৫৬৭৮৯৳।\u{0965}"), "0123456789$|\\");
        assert_eq!(
            unicode_to_bijoy("বাংলা আমার ভাষা। আমি বাংলায় দেখি স্বপ্ন!"),
            "evsjv Avgvi fvlv| Avwg evsjvq †`wL ¯^cœ!"
        );
        assert_eq!(unicode_to_bijoy("\"'/{}();:![]\\"), "\"'/{}();:![]\\");
        assert_eq!(
            unicode_to_bijoy("“আজো তার ফুলকলিদের ঘুম টুটেনি, তন্দ্রাতে বিলোল”"),
            "ÒAv‡Rv Zvi dzjKwj‡`i Nyg Uz‡Uwb, Z›`ªv‡Z we‡jvjÓ"
        );
        assert_eq!(
            unicode_to_bijoy("‘আসেনি দখিন হাওয়া গজল গাওয়া মৌমাছি বিভোল’"),
            "ÔAv‡mwb `wLb nvIqv MRj MvIqv †gŠgvwQ we‡fvjÕ"
        );
    }

    #[test]
    fn test_with_kars() {
        assert_eq!(unicode_to_bijoy("কুহেলিকা"), "Kz‡nwjKv");
        assert_eq!(unicode_to_bijoy("কূকেকৈকী"), "K‚‡K‰KKx");
        assert_eq!(unicode_to_bijoy("কি"), "wK");
        assert_eq!(unicode_to_bijoy("কীট"), "KxU");
        assert_eq!(unicode_to_bijoy("কে"), "†K");
        assert_eq!(unicode_to_bijoy("স্পেক"), "†¯cK");
        assert_eq!(unicode_to_bijoy("কৈ"), "ˆK");
        assert_eq!(unicode_to_bijoy("কো"), "†Kv");
        assert_eq!(unicode_to_bijoy("কৌ"), "†KŠ");
        assert_eq!(unicode_to_bijoy("ককোন"), "K‡Kvb");
        assert_eq!(unicode_to_bijoy("ককৌন"), "K‡KŠb");
        // U Kar
        assert_eq!(unicode_to_bijoy("রু"), "i“");
        assert_eq!(unicode_to_bijoy("নু"), "by");
        assert_eq!(unicode_to_bijoy("ণু"), "Yy");
        assert_eq!(unicode_to_bijoy("ড়ু"), "o–");
        assert_eq!(unicode_to_bijoy("কু"), "Kz");
        assert_eq!(unicode_to_bijoy("গু"), "¸");
        assert_eq!(unicode_to_bijoy("শু"), "ï");
        assert_eq!(unicode_to_bijoy("হু"), "û");
        assert_eq!(unicode_to_bijoy("ষু"), "ly");
        assert_eq!(unicode_to_bijoy("ক্ষু"), "¶z");
        // UU Kar
        assert_eq!(unicode_to_bijoy("রূ"), "iƒ");
        assert_eq!(unicode_to_bijoy("ণূ"), "Y~");
        assert_eq!(unicode_to_bijoy("কূ"), "K‚");
        assert_eq!(unicode_to_bijoy("ষূ"), "l~");
        assert_eq!(unicode_to_bijoy("ক্ষূ"), "¶‚");
        // RRI Kar
        assert_eq!(unicode_to_bijoy("হৃ"), "ü");
        assert_eq!(unicode_to_bijoy("রৃ"), "i„");
        assert_eq!(unicode_to_bijoy("কৃ"), "K…");
        assert_eq!(unicode_to_bijoy("নৃ"), "b„");
    }

    #[test]
    fn test_with_juktakkhors() {
        assert_eq!(unicode_to_bijoy("ন্ত্র্য"), "š¿¨");
        assert_eq!(unicode_to_bijoy("অল্প"), "Aí");
        assert_eq!(unicode_to_bijoy("বক্স"), "e·");
        assert_eq!(unicode_to_bijoy("পক্ব"), "cK¡");
        assert_eq!(unicode_to_bijoy("সংখ্যা"), "msL¨v");
        assert_eq!(unicode_to_bijoy("উৎস"), "Drm");
        assert_eq!(unicode_to_bijoy("বিদ্যুৎ"), "we`¨yr");
        assert_eq!(unicode_to_bijoy("কিন্তু"), "wKš‘");
        assert_eq!(unicode_to_bijoy("আগন্তুক"), "AvMš‘K");
        assert_eq!(unicode_to_bijoy("র‍্যাব"), "i¨ve");
        assert_eq!(unicode_to_bijoy("ফিনান্সিয়াল"), "wdbvwÝqvj");
    }

    #[test]
    fn test_zwnj() {
        assert_eq!(unicode_to_bijoy("স্প্‌ল"), "¯c&j");
        assert_eq!(unicode_to_bijoy("ঙ্‌ক্ত"), "O&³");
        assert_eq!(unicode_to_bijoy("ল্‌ভ"), "j&f");
        assert_eq!(unicode_to_bijoy("ল্‌ফ"), "j&d");
        assert_eq!(unicode_to_bijoy("গ্‌ণ"), "M&Y");
    }

    #[test]
    fn test_hasanta() {
        assert_eq!(unicode_to_bijoy("্"), "&");
        assert_eq!(unicode_to_bijoy("ক্"), "K&");
        assert_eq!(unicode_to_bijoy("কক্ষ্"), "K¶&");
    }
}
