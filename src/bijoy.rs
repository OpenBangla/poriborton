//! Shared Unicode to Bijoy conversion.
//!
//! Bijoy 2000 and Bijoy 52 share pre-base kar placement, reph, and juktakkhor
//! handling. Each encoding passes the conjuncts whose bytes differ. Bijoy 52
//! also adjusts a few kar shapes that the issue #429 samples attest.

use phf::Map;

use crate::chars::*;
use crate::utility::{
    is_base_line_right_char, is_front_facing, is_front_facing_bijoy52, is_front_kar, is_kar, last,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flavour {
    Bijoy2000,
    Bijoy52,
}

pub(crate) fn convert(
    input: &str,
    overrides: &Map<&'static str, &'static str>,
    flavour: Flavour,
) -> String {
    let composed;
    let text: &str = if flavour == Flavour::Bijoy52 && input.contains('\u{09BC}') {
        composed = compose_nukta(input);
        &composed
    } else {
        input
    };

    let mut output = String::with_capacity(text.len() / 3);
    let mut buffer = String::with_capacity(5 * 3);
    let mut encountered_hasanta = false;

    for (pos, c) in text.char_indices() {
        match c {
            B_O_KAR => {
                output.push(replace_kar(
                    'ে',
                    front_facing(flavour, &text[..pos]),
                    "",
                    flavour,
                ));
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                output.push('v');
            }
            B_OU_KAR => {
                output.push(replace_kar(
                    'ে',
                    front_facing(flavour, &text[..pos]),
                    "",
                    flavour,
                ));
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                output.push('Š');
            }
            c if is_front_kar(c) => {
                output.push(replace_kar(
                    c,
                    front_facing(flavour, &text[..pos]),
                    "",
                    flavour,
                ));
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
            }
            B_U_KAR if buffer == "গ" => {
                output.push('¸');
                buffer.clear();
            }
            B_U_KAR if buffer == "শ" => {
                output.push('ï');
                buffer.clear();
            }
            B_U_KAR if buffer == "হ" => {
                output.push('û');
                buffer.clear();
            }
            B_U_KAR if buffer.ends_with("্ত") => {
                let reph = buffer.starts_with("র্");
                let kar = replace_kar('ু', false, &buffer, flavour);
                let start = output.len();
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                if flavour == Flavour::Bijoy2000 {
                    // Bijoy 2000 always replaces the trailing ্ত mark.
                    output.pop();
                    output.push('‘');
                } else if !reph && output.ends_with('Í') {
                    // ন্ত / স্ত + ু keeps the Bijoy ligature ‘. Reph + ত + ু does not.
                    output.pop();
                    output.push('‘');
                } else {
                    push_kar(&mut output, start, kar, true);
                }
            }
            B_RRI_KAR if buffer == "হ" => {
                output.push('ü');
                buffer.clear();
            }
            c if is_kar(c) => {
                let kar = replace_kar(c, false, &buffer, flavour);
                let start = output.len();
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                push_kar(
                    &mut output,
                    start,
                    kar,
                    flavour == Flavour::Bijoy52 && c == B_U_KAR,
                );
            }
            B_HASANTA => {
                encountered_hasanta = true;
                buffer.push(B_HASANTA);
            }
            B_DARI => {
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                output.push('|');
            }
            B_DDARI => {
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                output.push('\\');
            }
            ZWJ => buffer.push(ZWJ),
            ZWNJ => {
                if buffer.ends_with(B_HASANTA) {
                    buffer.pop();
                    convert_buffer(&mut buffer, &mut output, overrides, flavour);
                    output.push('&');
                    encountered_hasanta = false;
                }
            }
            c if encountered_hasanta
                && (flavour == Flavour::Bijoy2000 || is_conjunct_letter(c)) =>
            {
                buffer.push(c);
                encountered_hasanta = false;
            }
            // Bengali characters and curly quotation marks
            '\u{0980}'..='\u{09FF}' | '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}' => {
                encountered_hasanta = false;
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                buffer.push(c);
            }
            c => {
                encountered_hasanta = false;
                convert_buffer(&mut buffer, &mut output, overrides, flavour);
                output.push(c);
            }
        }
    }

    if !buffer.is_empty() {
        convert_buffer(&mut buffer, &mut output, overrides, flavour);
    }

    output
}

fn front_facing(flavour: Flavour, string: &str) -> bool {
    match flavour {
        Flavour::Bijoy2000 => is_front_facing(string),
        Flavour::Bijoy52 => is_front_facing_bijoy52(string),
    }
}

/// য + ়, ড + ় and ঢ + ় are canonically equivalent to য়, ড় and ঢ়, but
/// Unicode NFC does not recompose them. Bijoy has a single letter for each.
fn compose_nukta(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if chars.peek() == Some(&'\u{09BC}') {
            let composed = match c {
                '\u{09AF}' => Some('\u{09DF}'),
                '\u{09A1}' => Some('\u{09DC}'),
                '\u{09A2}' => Some('\u{09DD}'),
                _ => None,
            };
            if let Some(composed) = composed {
                output.push(composed);
                chars.next();
                continue;
            }
        }
        output.push(c);
    }
    output
}

fn is_conjunct_letter(c: char) -> bool {
    matches!(c, B_K..=B_H | '\u{09DC}' | '\u{09DD}' | '\u{09DF}')
}

/// Place উ-কার before য-ফলা. Bijoy 52 samples write ত্যু as `y¨`, not `¨y`.
fn push_kar(output: &mut String, start: usize, kar: char, before_zfola: bool) {
    if before_zfola {
        let suffix = output[start..].to_string();
        if let Some(index) = suffix.find('¨') {
            output.truncate(start);
            output.push_str(&suffix[..index]);
            output.push(kar);
            output.push_str(&suffix[index..]);
            return;
        }
    }
    output.push(kar);
}

fn lookup<'a>(buffer: &str, overrides: &'a Map<&'static str, &'static str>) -> Option<&'a str> {
    overrides
        .get(buffer)
        .copied()
        .or_else(|| BIJOY_COMMON.get(buffer).copied())
}

/// A cluster with no ligature is written as the first letter, an explicit
/// hasanta, and the remaining cluster. Issue samples spell স্ত্ত that way
/// (`m&Ë` in প্রস্ত্ততি).
fn fallback_conjunct(buffer: &str, overrides: &Map<&'static str, &'static str>) -> Option<String> {
    let mut chars = buffer.chars();
    let first = chars.next()?;
    if chars.next() != Some(B_HASANTA) {
        return None;
    }
    let rest: String = chars.collect();
    if rest.is_empty() {
        return None;
    }
    let first_enc = lookup(&first.to_string(), overrides)?;
    if let Some(rest_enc) = lookup(&rest, overrides) {
        return Some(format!("{first_enc}&{rest_enc}"));
    }
    let rest_fallback = fallback_conjunct(&rest, overrides)?;
    Some(format!("{first_enc}&{rest_fallback}"))
}

fn convert_buffer(
    buffer: &mut String,
    output: &mut String,
    overrides: &Map<&'static str, &'static str>,
    flavour: Flavour,
) {
    let mut reph = false;
    let mut z_fola = false;
    let mut hasanta = false;
    // Reph
    if buffer.starts_with("র্") {
        buffer.drain(..6);
        reph = true;
    }
    // R + ZWJ + Hasanta
    if buffer.starts_with("র\u{200D}") {
        buffer.drain(3..6);
    }
    // Z fola
    if buffer.ends_with("্য") {
        buffer.truncate(buffer.len() - 6);
        z_fola = true;
    }
    // Non Juktokkhor making trailing Hasanta
    if buffer.ends_with('্') {
        buffer.pop();
        hasanta = true;
    }

    if flavour == Flavour::Bijoy52 && z_fola && buffer == "ন্ত্র" {
        // ন্ত্র keeps š¿, but ন্ত্র্য does not. স্বাতন্ত্র্য in bijoy52-doc3.txt is šÍª¨.
        output.push_str("šÍª");
    } else if let Some(replace) = lookup(buffer, overrides) {
        output.push_str(replace);
    } else if flavour == Flavour::Bijoy52 {
        if let Some(replace) = fallback_conjunct(buffer, overrides) {
            output.push_str(&replace);
        }
    }
    buffer.clear();

    if z_fola {
        output.push('¨');
    }

    if reph {
        output.push('©');
    }

    if hasanta {
        output.push('&');
    }
}

fn ru_mark(flavour: Flavour) -> char {
    match flavour {
        // U+201C, the Bijoy 2000 উ-কার used after র.
        Flavour::Bijoy2000 => '“',
        // U+00E6. Bijoy 52 samples: শুরু → ïiæ, ফেব্রুয়ারি → the same mark.
        Flavour::Bijoy52 => 'æ',
    }
}

fn replace_kar(kar: char, front: bool, preceding: &str, flavour: Flavour) -> char {
    let mut out = match (kar, front) {
        ('া', _) => 'v',
        ('ী', _) => 'x',
        // U Kar
        ('ু', _) if preceding == "র" => ru_mark(flavour),
        ('ু', _) => match last(preceding, 1) {
            Some("র") => {
                if is_special_combination_with_r_fola(last(preceding, 3))
                    || is_special_combination_with_r_fola(last(preceding, 5))
                {
                    ru_mark(flavour)
                } else {
                    'y'
                }
            }
            Some("ল") => {
                if is_special_combination_with_l(last(preceding, 3))
                    || matches!(last(preceding, 5), Some("স্প্ল"))
                {
                    '“'
                } else {
                    'y'
                }
            }
            Some("ণ") => {
                if matches!(last(preceding, 3), Some("ষ্ণ")) {
                    'z'
                } else {
                    'y'
                }
            }
            Some("ষ") => {
                if matches!(last(preceding, 3), Some("ক্ষ")) {
                    'z'
                } else {
                    'y'
                }
            }
            // জু is y in the Bijoy 52 samples (জুলেখা, মজুমদার, মঞ্জু).
            Some("জ") if flavour == Flavour::Bijoy52 => 'y',
            Some(c) if is_base_line_right_char(c) => 'y',
            Some("ড়") | Some("ঢ়") => '–',
            _ => 'z',
        },
        // UU Kar
        ('ূ', _) if preceding == "র" => 'ƒ',
        ('ূ', _) => match last(preceding, 1) {
            Some("র") => {
                if is_special_combination_with_r_fola(last(preceding, 3))
                    || is_special_combination_with_r_fola(last(preceding, 5))
                {
                    'ƒ'
                } else {
                    '~'
                }
            }
            Some("ল") => {
                if is_special_combination_with_l(last(preceding, 3))
                    || matches!(last(preceding, 5), Some("স্প্ল"))
                {
                    'ƒ'
                } else {
                    '~'
                }
            }
            Some("ষ") => {
                if matches!(last(preceding, 3), Some("ক্ষ")) {
                    '‚'
                } else {
                    '~'
                }
            }
            Some(c) if is_base_line_right_char(c) => '~',
            _ => '‚',
        },
        // RRI Kar
        ('ৃ', _) => match last(preceding, 1) {
            Some(c) if is_base_line_right_char(c) => '„',
            _ => '…',
        },
        ('ি', _) => 'w',
        ('ে', true) => '†',
        ('ে', _) => '‡',
        ('ৈ', true) => 'ˆ',
        ('ৈ', _) => '‰',
        _ => panic!("Unknown Kar replacement combination!"),
    };

    if flavour == Flavour::Bijoy52 && preceding.starts_with("র্") {
        // Reph takes the right-side kar (কার্টুন KvU©yb, আবির্ভূত Avwef©~Z, কর্তৃক KZ©„K).
        if out == 'z' {
            out = 'y';
        } else if out == '‚' {
            out = '~';
        } else if out == '…' {
            out = '„';
        }
    }
    if flavour == Flavour::Bijoy52 && preceding.ends_with("স্ত") && kar == 'ৃ' {
        // বিস্তৃত in the samples is we¯Í„Z, not the below-form ৃ of ত.
        out = '„';
    }
    if flavour == Flavour::Bijoy52 && preceding.ends_with("দ্ধ") && kar == 'ৃ' {
        // উদ্ধৃতিতে in bijoy52-doc3.txt uses the below-form ৃ, D×…wZ.
        out = '…';
    }
    if flavour == Flavour::Bijoy52 && preceding.ends_with("ন্ধ") && kar == 'ু' {
        // ন্ধ + ু in দীনবন্ধু is `z`, not the right-side `y` of ধ.
        out = 'z';
    }
    if flavour == Flavour::Bijoy52 && preceding.ends_with("স্থ") && kar == 'ূ' {
        // স্থ + ূ in স্থূল is `‚`, not the right-side `~` of থ.
        out = '‚';
    }

    out
}

#[rustfmt::skip]
fn is_special_combination_with_r_fola(string: Option<&str>) -> bool {
    matches!(
        string,
        // Two character combination (excluding Hasanta).
        Some("শ্র") | Some("দ্র") | Some("গ্র") | Some("ত্র") | Some("জ্র") | Some("থ্র") |
        Some("ধ্র") | Some("প্র") | Some("ব্র") | Some("ভ্র") | Some("ম্র") | Some("স্র") |
        // Three character combination (excluding Hasanta).
        Some("ন্দ্র") | Some("ম্প্র") | Some("ষ্প্র") | Some("স্প্র")
    )
}

fn is_special_combination_with_l(string: Option<&str>) -> bool {
    matches!(
        string,
        Some("গ্ল") | Some("প্ল") | Some("ব্ল") | Some("শ্ল") | Some("স্ল")
    )
}
