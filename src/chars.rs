#![allow(dead_code)]
use phf::phf_map;
/* The Unicode Standard 17.0.0
 * https://www.unicode.org/versions/Unicode17.0.0/
 * https://www.unicode.org/Public/17.0.0/charts/PDF/U0980.pdf
 */

/***************************************************************
 * The Bengali script is also known as Bangla. In Assam, the   *
 * preferred name of the script is Asamiya or Assamese. The    *
 * Assamese language has also been written historically using  *
 * distinct regional scripts known as Kamrupi.                 *
 ***************************************************************/

/* We have changed some Character names according to Bangla language or phonetic equivalent.
 * Actual names are denoted by comments */

/* Various signs */
pub(crate) const B_SIGN_ANJI: char = '\u{0980}';
pub(crate) const B_CHANDRA: char = '\u{0981}';
pub(crate) const B_ANUSHAR: char = '\u{0982}'; // BENGALI SIGN ANUSVARA
pub(crate) const B_BISHARGA: char = '\u{0983}'; // BENGALI SIGN VISARGA

/* Independent vowels */
pub(crate) const B_A: char = '\u{0985}';
pub(crate) const B_AA: char = '\u{0986}';
pub(crate) const B_I: char = '\u{0987}';
pub(crate) const B_II: char = '\u{0988}';
pub(crate) const B_U: char = '\u{0989}';
pub(crate) const B_UU: char = '\u{098A}';
pub(crate) const B_RRI: char = '\u{098B}'; // BENGALI LETTER VOCALIC R
pub(crate) const B_VOCALIC_L: char = '\u{098C}';
pub(crate) const B_E: char = '\u{098F}';
pub(crate) const B_OI: char = '\u{0990}'; // BENGALI LETTER AI
pub(crate) const B_O: char = '\u{0993}';
pub(crate) const B_OU: char = '\u{0994}';

/* Consonants */
pub(crate) const B_K: char = '\u{0995}';
pub(crate) const B_KH: char = '\u{0996}';
pub(crate) const B_G: char = '\u{0997}';
pub(crate) const B_GH: char = '\u{0998}';
pub(crate) const B_NGA: char = '\u{0999}';
pub(crate) const B_C: char = '\u{099A}';
pub(crate) const B_CH: char = '\u{099B}';
pub(crate) const B_J: char = '\u{099C}';
pub(crate) const B_JH: char = '\u{099D}';
pub(crate) const B_NYA: char = '\u{099E}';
pub(crate) const B_TT: char = '\u{099F}';
pub(crate) const B_TTH: char = '\u{09A0}';
pub(crate) const B_DD: char = '\u{09A1}';
pub(crate) const B_DDH: char = '\u{09A2}';
pub(crate) const B_NN: char = '\u{09A3}';
pub(crate) const B_T: char = '\u{09A4}';
pub(crate) const B_TH: char = '\u{09A5}';
pub(crate) const B_D: char = '\u{09A6}';
pub(crate) const B_DH: char = '\u{09A7}';
pub(crate) const B_N: char = '\u{09A8}';
pub(crate) const B_P: char = '\u{09AA}';
pub(crate) const B_PH: char = '\u{09AB}';
pub(crate) const B_B: char = '\u{09AC}';
pub(crate) const B_BH: char = '\u{09AD}';
pub(crate) const B_M: char = '\u{09AE}';
pub(crate) const B_Z: char = '\u{09AF}'; // BENGALI LETTER YA
pub(crate) const B_R: char = '\u{09B0}';
pub(crate) const B_L: char = '\u{09B2}';
pub(crate) const B_SH: char = '\u{09B6}';
pub(crate) const B_SS: char = '\u{09B7}';
pub(crate) const B_S: char = '\u{09B8}';
pub(crate) const B_H: char = '\u{09B9}';

/* Various signs */
pub(crate) const B_SIGN_NUKTA: char = '\u{09BC}'; // for extending the alphabet to new letters
pub(crate) const B_SIGN_AVAGRAHA: char = '\u{09BD}';

/* Dependent vowel signs (kars) */
pub(crate) const B_AA_KAR: char = '\u{09BE}';
pub(crate) const B_I_KAR: char = '\u{09BF}';
pub(crate) const B_II_KAR: char = '\u{09C0}';
pub(crate) const B_U_KAR: char = '\u{09C1}';
pub(crate) const B_UU_KAR: char = '\u{09C2}';
pub(crate) const B_RRI_KAR: char = '\u{09C3}'; // BENGALI VOWEL SIGN VOCALIC R
pub(crate) const B_VOCALIC_RR: char = '\u{09C4}'; // BENGALI VOWEL SIGN VOCALIC RR
pub(crate) const B_E_KAR: char = '\u{09C7}';
pub(crate) const B_OI_KAR: char = '\u{09C8}';

/* Two-part dependent vowel signs */
pub(crate) const B_O_KAR: char = '\u{09CB}';
pub(crate) const B_OU_KAR: char = '\u{09CC}'; // BENGALI VOWEL SIGN AU

/* Virama or Hasant */
pub(crate) const B_HASANTA: char = '\u{09CD}';

/* Additional consonant */
pub(crate) const B_KHANDATTA: char = '\u{09CE}';

/* Sign */
pub(crate) const B_LENGTH_MARK: char = '\u{09D7}'; // BENGALI AU LENGTH MARK

/* Additional consonants */
pub(crate) const B_RR: char = '\u{09DC}'; // BENGALI LETTER RRA
pub(crate) const B_RH: char = '\u{09DD}'; // BENGALI LETTER RHA
pub(crate) const B_Y: char = '\u{09DF}'; // BENGALI LETTER YYA

/* Additional vowels for Sanskrit */
pub(crate) const B_SANSKRIT_RR: char = '\u{09E0}'; // BENGALI LETTER VOCALIC RR
pub(crate) const B_SANSKRIT_LL: char = '\u{09E1}'; // BENGALI LETTER VOCALIC LL
pub(crate) const B_SIGN_L: char = '\u{09E2}'; // BENGALI VOWEL SIGN VOCALIC L
pub(crate) const B_SIGN_LL: char = '\u{09E3}'; // BENGALI VOWEL SIGN VOCALIC LL

/* Reserved */
/****************************************************************
 * For viram punctuation, use the generic Indic 0964 and 0965.  *
 * Note that these punctuation marks are referred to as dahri   *
 * and double dahri in Bangla.                                  *
 ****************************************************************/
pub(crate) const B_DARI: char = '\u{0964}';
pub(crate) const B_DDARI: char = '\u{0965}';

/* Digits */
pub(crate) const B_0: char = '\u{09E6}';
pub(crate) const B_1: char = '\u{09E7}';
pub(crate) const B_2: char = '\u{09E8}';
pub(crate) const B_3: char = '\u{09E9}';
pub(crate) const B_4: char = '\u{09EA}';
pub(crate) const B_5: char = '\u{09EB}';
pub(crate) const B_6: char = '\u{09EC}';
pub(crate) const B_7: char = '\u{09ED}';
pub(crate) const B_8: char = '\u{09EE}';
pub(crate) const B_9: char = '\u{09EF}';

/* Additions for Assamese */
pub(crate) const B_RM: char = '\u{09F0}'; // BENGALI LETTER RA WITH MIDDLE DIAGONAL
pub(crate) const B_RL: char = '\u{09F1}'; // BENGALI LETTER RA WITH LOWER DIAGONAL

/* Currency signs */
pub(crate) const B_CRTAKA_M: char = '\u{09F2}'; // BENGALI RUPEE MARK = taka
pub(crate) const B_CRTAKA: char = '\u{09F3}'; // BENGALI RUPEE SIGN = Bangladeshi taka

/* Historic symbols for fractional values */
pub(crate) const B_CURRENCYNUMERATOR_ONE: char = '\u{09F4}';
pub(crate) const B_CURRENCYNUMERATOR_TWO: char = '\u{09F5}';
pub(crate) const B_CURRENCYNUMERATOR_THREE: char = '\u{09F6}';
pub(crate) const B_CURRENCYNUMERATOR_FOUR: char = '\u{09F7}';
pub(crate) const B_CURRENCYNUMERATOR_LESS: char = '\u{09F8}';
pub(crate) const B_CURRENCYNUMERATOR_SIXTEEN: char = '\u{09F9}';

/* Sign */
pub(crate) const B_SIGN_ISSHAR: char = '\u{09FA}';

/* Historic currency sign */
pub(crate) const B_CURRENCYGANDA: char = '\u{09FB}'; // BENGALI GANDA MARK

/* Signs */
pub(crate) const B_VEDIC_ANUSVARA: char = '\u{09FC}'; // BENGALI LETTER VEDIC ANUSVARA
pub(crate) const B_ABBREVIATION_SIGN: char = '\u{09FD}'; // BENGALI ABBREVIATION SIGN
pub(crate) const B_SANDHI_MARK: char = '\u{09FE}'; // BENGALI SANDHI MARK

/* Unicode Addition */
pub(crate) const ZWJ: char = '\u{200D}';
pub(crate) const ZWNJ: char = '\u{200C}';

/// Character map shared by Bijoy 2000 and Bijoy 52.
///
/// Entries whose bytes differ between the two encodings are not here; each
/// encoding supplies those in its own override map.
pub(crate) static BIJOY_COMMON: phf::Map<&'static str, &'static str> = phf_map![
    "০" => "0",
    "১" => "1",
    "২" => "2",
    "৩" => "3",
    "৪" => "4",
    "৫" => "5",
    "৬" => "6",
    "৭" => "7",
    "৮" => "8",
    "৯" => "9",
    "ৎ" => "r",
    "ঁ" => "u",
    "ং" => "s",
    "ঃ" => "t",
    "৳" => "$",
    // Quotation marks (in the range U+2018..=U+201D)
    "“" => "Ò",
    "”" => "Ó",
    "‘" => "Ô",
    "’" => "Õ",
    // Vowels and Consonants
    "অ" => "A",
    "আ" => "Av",
    "ই" => "B",
    "ঈ" => "C",
    "উ" => "D",
    "ঊ" => "E",
    "ঋ" => "F",
    "এ" => "G",
    "ঐ" => "H",
    "ও" => "I",
    "ঔ" => "J",
    "ক" => "K",
    "খ" => "L",
    "গ" => "M",
    "ঘ" => "N",
    "ঙ" => "O",
    "চ" => "P",
    "ছ" => "Q",
    "জ" => "R",
    "ঝ" => "S",
    "ঞ" => "T",
    "ট" => "U",
    "ঠ" => "V",
    "ড" => "W",
    "ঢ" => "X",
    "ণ" => "Y",
    "ত" => "Z",
    "থ" => "_",
    "দ" => "`",
    "ধ" => "a",
    "ন" => "b",
    "প" => "c",
    "ফ" => "d",
    "ব" => "e",
    "ভ" => "f",
    "ম" => "g",
    "য" => "h",
    "র" => "i",
    "ল" => "j",
    "শ" => "k",
    "ষ" => "l",
    "স" => "m",
    "হ" => "n",
    "ঢ়" => "p",
    "ড়" => "o",
    "য়" => "q",
    "য়" => "q",
    // Juktaokkhors
    "স্ত্র" => "¯¿",
    "স্ট্র" => "÷ª",
    "স্ক্র" => "¯Œ",
    "ষ্প্র" => "®cÖ",
    "ষ্ট্র" => "óª",
    "ষ্ক্র" => "®Œ",
    "ষ্ক্ব" => "®‹¡",
    "ম্ভ্র" => "¤£",
    "ম্ব্র" => "¤^ª",
    "ন্ধ্র" => "Üª",
    "ন্দ্র" => "›`ª",
    "ন্দ্ব" => "›Ø",
    "ন্থ্র" => "š’ª",
    "ন্ড্র" => "Ûª",
    "ন্ট্র" => "›Uª",
    "ন্স" => "Ý",
    "দ্ভ্র" => "™£",
    "দ্দ্ব" => "Ï¡",
    "ত্ত্র" => "Ë«",
    "ত্ত্ব" => "Ë¡",
    "ণ্ড্র" => "Êª",
    "জ্জ্ব" => "¾¡",
    "চ্ছ্র" => "”Qª",
    "চ্ছ্ব" => "”Q¡",
    "ঙ্ঘ্র" => "•Nª",
    "গ্ধ্র" => "»ª",
    "ক্ষ্ম" => "²",
    "ক্ত্র" => "³«",
    "ক্ট্র" => "±ª",
    "হ্ম" => "þ",
    "হ্ব" => "nŸ",
    "হ্ন" => "ý",
    "হ্ণ" => "nœ",
    "হ্ল" => "n¬",
    "স্ল" => "¯¬",
    "স্র" => "mª",
    "স্ম" => "¯§",
    "স্ব" => "¯^",
    "স্ফ" => "ù",
    "স্থ" => "¯’",
    "স্ট" => "÷",
    "স্খ" => "ö",
    "স্ক" => "¯‹",
    "ষ্ম" => "®§",
    "ষ্ব" => "®^",
    "ষ্ফ" => "õ",
    "ষ্প" => "®c",
    "ষ্ণ" => "ò",
    "ষ্ণ্ব" => "ò¡",
    "ষ্ঠ" => "ô",
    "ষ্ট" => "ó",
    "ষ্ক" => "®‹",
    "শ্ম" => "k¥",
    "শ্ব" => "k¦",
    "শ্ন" => "kœ",
    "শ্ছ" => "ñ",
    "শ্চ" => "ð",
    "ল্ম" => "j¥",
    "ল্ব" => "j¡",
    "ল্প" => "í",
    "ল্ড" => "ì",
    "ল্ট" => "ë",
    "ল্গ" => "ê",
    "ল্ক" => "é",
    "ল্ভ" => "j¢",
    "ল্ফ" => "î",
    "ম্ল" => "¤¬",
    "ম্র" => "gª",
    "ম্ম" => "¤§",
    "ম্ভ" => "¤¢",
    "ম্ব" => "¤^",
    "ম্ফ" => "ç",
    "ভ্র" => "å",
    "ভ্ব" => "f¡",
    "ভ্ল" => "f¬",
    "ব্র" => "eª",
    "ব্ব" => "eŸ",
    "ব্ধ" => "ä",
    "ব্দ" => "ã",
    "ব্জ" => "â",
    "ফ্ল" => "d¬",
    "ফ্র" => "d«",
    "প্স" => "á",
    "প্র" => "cÖ",
    "প্প" => "à",
    "প্ন" => "cœ",
    "প্ত" => "ß",
    "প্ট" => "Þ",
    "ন্ম" => "b¥",
    "ন্ব" => "š^",
    "ন্ন" => "bœ",
    "ন্হ" => "›n",
    "ন্ধ" => "Ü",
    "ন্দ" => "›`",
    "ন্থ" => "š’",
    "ন্ড" => "Û",
    "ন্ঠ" => "Ú",
    "ন্ট" => "›U",
    "ধ্র" => "aª",
    "ধ্ম" => "a¥",
    "ধ্ব" => "aŸ",
    "ধ্ন" => "aœ",
    "দ্র" => "`ª",
    "দ্ম" => "Ù",
    "দ্ভ" => "™¢",
    "দ্ব" => "Ø",
    "দ্ধ" => "×",
    "দ্দ" => "Ï",
    "দ্গ" => "˜M",
    "থ্র" => "_ª",
    "থ্ব" => "_¡",
    "ত্র" => "Î",
    "ত্ব" => "Z¡",
    "ত্ন" => "Zœ",
    "ত্থ" => "Ì",
    "ত্ত" => "Ë",
    "ণ্ম" => "Y¥",
    "ণ্ব" => "Y¡",
    "ণ্ণ" => "Yè",
    "ণ্ঢ" => "YX",
    "ণ্ড" => "Ê",
    "ণ্ঠ" => "É",
    "ণ্ট" => "È",
    "ঢ্র" => "Xª",
    "ড্র" => "Wª",
    "ড্ব" => "W¡",
    "ড্ড" => "Ç",
    "ড্ম" => "W¥",
    "ন্ড্ব" => "Û¡",
    "ট্র" => "Uª",
    "ট্ম" => "U¥",
    "ট্ব" => "U¡",
    "ট্ট" => "Æ",
    "ঞ্ঝ" => "Å",
    "ঞ্জ" => "Ä",
    "ঞ্ছ" => "Ã",
    "ঞ্চ" => "Â",
    "জ্র" => "Rª",
    "জ্ব" => "R¡",
    "জ্ঞ" => "Á",
    "জ্ঝ" => "À",
    "জ্জ" => "¾",
    "চ্ব" => "”¡",
    "চ্ঞ" => "”T",
    "চ্ছ" => "”Q",
    "চ্চ" => "”P",
    "ঙ্ম" => "•g",
    "ঙ্ঘ" => "•N",
    "ঙ্গ" => "½",
    "ঙ্খ" => "•L",
    "ঙ্ক" => "¼",
    "ঘ্র" => "Nª",
    "ঘ্ন" => "Nœ",
    "গ্র" => "MÖ",
    "গ্ম" => "M¥",
    "গ্ব" => "M¦",
    "গ্ন" => "Mœ",
    "গ্ধ" => "»",
    "খ্র" => "Lª",
    "ক্স" => "·",
    "ক্ল" => "K¬",
    "ক্ন" => "Kè",
    "ক্র" => "µ",
    "ক্ম" => "´",
    "ক্ব" => "K¡",
    "ক্ত" => "³",
    "ক্ট" => "±",
    "ক্ক" => "°",
    // Same in both encodings. Bijoy 52 spells ন্ত্র + য-ফলা as šÍª¨; see bijoy.rs.
    "ন্ত্র" => "š¿",
];
