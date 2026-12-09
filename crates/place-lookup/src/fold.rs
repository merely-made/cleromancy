// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The one folding both the index builder and a query go through, so a
//! key and a query compare as bytes.

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::GeneralCategory;

/// Compatibility-decompose, drop combining marks, lower-case, spell out a
/// few letters that carry no decomposition (ß, æ, œ, ø, ł, đ, ð, þ, ı), and
/// turn every run of other characters into one space.
pub fn fold(text: &str) -> String {
    let decomposed = DecomposingNormalizerBorrowed::new_nfkd().normalize(text);
    let category = CodePointMapData::<GeneralCategory>::new();
    let mut out = String::with_capacity(decomposed.len());
    let mut gap = false;
    for ch in decomposed.chars() {
        let kind = category.get(ch);
        if matches!(
            kind,
            GeneralCategory::NonspacingMark | GeneralCategory::EnclosingMark
        ) {
            continue;
        }
        if ch.is_alphanumeric() || kind == GeneralCategory::SpacingMark {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            for lower in ch.to_lowercase() {
                spell(lower, &mut out);
            }
        } else {
            gap = true;
        }
    }
    out
}

fn spell(ch: char, out: &mut String) {
    match ch {
        'ß' => out.push_str("ss"),
        'æ' => out.push_str("ae"),
        'œ' => out.push_str("oe"),
        'þ' => out.push_str("th"),
        'ø' => out.push('o'),
        'ł' => out.push('l'),
        'đ' | 'ð' => out.push('d'),
        'ı' => out.push('i'),
        other => out.push(other),
    }
}

#[cfg(test)]
mod tests {
    use super::fold;

    #[test]
    fn folding_drops_marks_case_and_punctuation() {
        assert_eq!(fold("Saint-Étienne"), "saint etienne");
        assert_eq!(fold("  St. Louis  "), "st louis");
        assert_eq!(fold("Łódź"), "lodz");
        assert_eq!(fold("Straße"), "strasse");
        assert_eq!(fold("Ærøskøbing"), "aeroskobing");
        assert_eq!(fold("São Paulo"), "sao paulo");
        assert_eq!(fold("東京"), "東京");
        assert_eq!(fold("Москва"), "москва");
        assert_eq!(fold("ＴＯＫＹＯ"), "tokyo");
        assert_eq!(fold("--"), "");
    }
}
