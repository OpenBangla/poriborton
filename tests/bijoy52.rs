//! Expected Bijoy 52 strings are copied from the samples attached to
//! <https://github.com/OpenBangla/OpenBangla-Keyboard/issues/429>
//! (`bijoy52-doc1.txt`, `bijoy52-doc2.txt`, `bijoy52-doc3.txt`).
//! Those files are Banglapedia articles converted to Bijoy 52. Each expected
//! string below occurs in one of them. Unicode inputs are the corresponding
//! Banglapedia wording.

use poriborton::bijoy2000::unicode_to_bijoy;
use poriborton::bijoy52::unicode_to_bijoy52;
use pretty_assertions::assert_eq;

#[test]
fn kkh_and_ru_differ_from_bijoy_2000() {
    // bijoy52-doc3.txt: শিক্ষা → wkÿv, শুরু → ïiæ.
    // Bijoy 2000 keeps ¶ and U+201C.
    assert_eq!(unicode_to_bijoy("শিক্ষা"), "wk¶v");
    assert_eq!(unicode_to_bijoy52("শিক্ষা"), "wkÿv");
    assert_eq!(unicode_to_bijoy52("ক্ষেত্রে"), "†ÿ‡Î");
    assert_eq!(unicode_to_bijoy52("তীক্ষ্ণ"), "Zxÿè");
    assert_eq!(unicode_to_bijoy52("আকাঙ্ক্ষিত"), "AvKvw•ÿZ");
    assert_eq!(unicode_to_bijoy52("শুরু"), "ïiæ");
    assert_eq!(unicode_to_bijoy52("ফেব্রুয়ারি"), "†deªæqvwi");
    assert_eq!(unicode_to_bijoy52("দ্রুত"), "`ªæZ");
}

#[test]
fn ta_phala_lo_phala_and_reused_bytes() {
    // Í is ্ত in ন্ত/স্ত (doc3 অন্তর্ভুক্ত, doc1/doc3 শান্ত via স্নিগ্ধ's neighbour).
    // ন্ত্র without য-ফলা stays š¿; ন্ত্র্য is šÍª¨ (স্বাতন্ত্র্য).
    assert_eq!(unicode_to_bijoy52("অন্তর্ভুক্ত"), "AšÍf©y³");
    assert_eq!(unicode_to_bijoy52("স্বতন্ত্র"), "¯^Zš¿");
    assert_eq!(unicode_to_bijoy52("স্বাতন্ত্র্য"), "¯^vZšÍª¨");
    assert_eq!(unicode_to_bijoy52("কিন্তু"), "wKš‘");
    // ত্ম moved off Í. আত্মানুসন্ধান → AvZ¥vbymÜvb.
    assert_eq!(unicode_to_bijoy52("আত্মানুসন্ধান"), "AvZ¥vbymÜvb");
    // ল-ফলা is ø; স্ন moved to mœ. কুমিল্লা, বিপ্লব, স্নিগ্ধ.
    assert_eq!(unicode_to_bijoy52("কুমিল্লা"), "Kzwgjøv");
    assert_eq!(unicode_to_bijoy52("শ্লোকই"), "†køvKB");
    assert_eq!(unicode_to_bijoy52("বিপ্লব"), "wecøe");
    assert_eq!(unicode_to_bijoy52("স্নিগ্ধ"), "wmœ»");
    // ম্ন moved off æ. নিম্নপদে in bijoy52-doc2.txt.
    assert_eq!(unicode_to_bijoy52("নিম্নপদে"), "wb¤œc‡`");
}

#[test]
fn sha_ra_po_and_other_ligatures() {
    assert_eq!(unicode_to_bijoy52("মিশ্র"), "wgkÖ");
    assert_eq!(unicode_to_bijoy52("সম্পদ"), "m¤ú`");
    assert_eq!(unicode_to_bijoy52("নিষ্পেষণ"), "wb‡®úlY");
    assert_eq!(unicode_to_bijoy52("ভ্রাতুষ্পুত্রী"), "åvZz®úyÎx");
    assert_eq!(unicode_to_bijoy52("দ্বারোদ্ঘাটনের"), "Øv‡iv˜NvU‡bi");
    assert_eq!(unicode_to_bijoy52("শহীদুল্লাহ্র"), "knx`yjøvn«");
    assert_eq!(unicode_to_bijoy52("দিগ্দর্শনের"), "w`ºk©‡bi");
    assert_eq!(unicode_to_bijoy52("ক্ষুণ্ণ"), "ÿzYœ");
    // স্ত্ত has no ligature; প্রস্ত্ততিপর্ব in bijoy52-doc3.txt is cÖm&ËwZce©.
    assert_eq!(unicode_to_bijoy52("প্রস্ত্ততিপর্ব"), "cÖm&ËwZce©");
}

#[test]
fn kar_shape_from_the_samples() {
    assert_eq!(unicode_to_bijoy52("জুড়ে"), "Ry‡o");
    assert_eq!(unicode_to_bijoy52("মঞ্জু"), "gÄy");
    assert_eq!(unicode_to_bijoy52("কার্টুন"), "KvU©yb");
    assert_eq!(unicode_to_bijoy52("পর্তুগিজ"), "cZ©ywMR");
    assert_eq!(unicode_to_bijoy52("আবির্ভূত"), "Avwef©~Z");
    assert_eq!(unicode_to_bijoy52("দীনবন্ধু"), "`xbeÜz");
    assert_eq!(unicode_to_bijoy52("স্থূল"), "¯’‚j");
    // উ-কার is written before য-ফলা. মৃত্যুর → g„Zy¨i.
    assert_eq!(unicode_to_bijoy52("মৃত্যুর"), "g„Zy¨i");
    assert_eq!(unicode_to_bijoy52("কর্তৃক"), "KZ©„K");
    assert_eq!(unicode_to_bijoy52("বিস্তৃত"), "we¯Í„Z");
    assert_eq!(unicode_to_bijoy52("উদ্ধৃতিতে"), "D×…wZ‡Z");
}

#[test]
fn nukta_letters_and_front_facing_e_kar() {
    // Banglapedia writes য় as য + nukta. The samples still use q and ‡.
    assert_eq!(unicode_to_bijoy52("কয\u{09BC}েকটি"), "K‡qKwU");
    assert_eq!(unicode_to_bijoy52("কয়েকটি"), "K‡qKwU");
    assert_eq!(unicode_to_bijoy52("হয়েছে"), "n‡q‡Q");
    // `(` blocks the front-facing e-kar; a curly quote does not.
    assert_eq!(unicode_to_bijoy52("(রোসাঙ্গ)"), "(‡ivmv½)");
    assert_eq!(unicode_to_bijoy52("‘রেনেসাঁ’"), "Ô†i‡bmvuÕ");
}

#[test]
fn banglapedia_sahitto_opening_sentence() {
    // First sentence of বাংলা সাহিত্য, byte-for-byte inside bijoy52-doc3.txt.
    assert_eq!(
        unicode_to_bijoy52(
            "বাংলা সাহিত্য কালবিচারে বাংলা সাহিত্যকে তিনটি প্রধান ভাগে ভাগ করা যায়: প্রাচীন যুগ (৬৫০-১২০০), মধ্যযুগ (১২০০-১৮০০) ও আধুনিক যুগ (১৮০০-)।"
        ),
        "evsjv mvwnZ¨ KvjwePv‡i evsjv mvwnZ¨‡K wZbwU cÖavb fv‡M fvM Kiv hvq: cÖvPxb hyM (650-1200), ga¨hyM (1200-1800) I AvaywbK hyM (1800-)|"
    );
}

#[test]
fn bangalah_phrase_from_doc1() {
    // bijoy52-doc1.txt, the বাঙ্গালাহ article.
    assert_eq!(unicode_to_bijoy52("বাঙ্গালাহ"), "ev½vjvn");
    assert_eq!(
        unicode_to_bijoy52("চৌদ্দ শতক হতে, বিশেষ করে"),
        "†PŠÏ kZK n‡Z, we‡kl K‡i"
    );
    assert_eq!(
        unicode_to_bijoy52("সুলতান শামসুদ্দীন ইলিয়াস শাহএর আমল থেকে"),
        "myjZvb kvgmyÏxb Bwjqvm kvnGi Avgj †_‡K"
    );
}

/// bijoy52-doc3.txt encodes এ্রতেই as `Gª‡ZB` (এ + র-ফলা). The cluster is a
/// vowel followed by hasanta and র, and this file is the only token. Needs
/// verification against real Bijoy 52 text before treating that as a rule.
#[ignore = "needs verification against real Bijoy 52 text beyond this one token"]
#[test]
fn vowel_hasanta_ra_needs_verification() {
    assert_eq!(unicode_to_bijoy52("এ্রতেই"), "Gª‡ZB");
}

/// Issue 429 samples use `ÿ` for ক্ষ. Bijoy 2000 uses `ÿ` for ড়্গ, and none
/// of the samples contain ড়্গ, so that ligature is not mapped.
#[ignore = "needs verification against real Bijoy 52 text; issue 429 samples do not contain ড়্গ"]
#[test]
fn ridgo_ligature_unattested() {}
