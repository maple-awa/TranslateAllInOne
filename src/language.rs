use crate::error::{TranslateError, TranslateResult};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Language(String);

impl Language {
    pub fn parse(input: &str) -> TranslateResult<Self> {
        let normalized = normalize_language_code(input)?;
        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn normalize_language_code(input: &str) -> TranslateResult<String> {
    let value = input.trim();
    if value.is_empty() {
        return Err(TranslateError::InvalidLanguageCode(input.to_string()));
    }

    let lowered = value.replace('_', "-").to_ascii_lowercase();
    let canonical = match lowered.as_str() {
        "auto" => "auto".to_string(),
        "zh" | "zh-cn" | "zh-hans" | "chs" | "cn" | "simplified-chinese" | "chinese-simplified" => {
            "zh-CN".to_string()
        }
        "zh-tw" | "zh-hant" | "zh-hk" | "cht" | "traditional-chinese" | "chinese-traditional" => {
            "zh-TW".to_string()
        }
        "en" | "en-us" | "en-gb" | "english" | "yw" => "en".to_string(),
        "ja" | "jp" | "japanese" => "ja".to_string(),
        "ko" | "kr" | "kor" | "korean" => "ko".to_string(),
        "fr" | "french" => "fr".to_string(),
        "de" | "german" => "de".to_string(),
        "ru" | "russian" => "ru".to_string(),
        "es" | "spanish" => "es".to_string(),
        "filipino" | "tl" => "fil".to_string(),
        "hebrew" | "iw" => "he".to_string(),
        "georgian" | "jy" => "ka".to_string(),
        "uy" | "uyghur" | "uighur" => "ug".to_string(),
        "moldovan" | "mo" => "ro".to_string(),
        "montenegrin" | "me" => "cnr".to_string(),
        "norwegian" | "nb" | "nn" => "no".to_string(),
        "burmese" => "my".to_string(),
        "hmong" | "hmn" => "mww".to_string(),
        "jw" => "jv".to_string(),
        "mongolian-cyrillic" => "mn-Cyrl".to_string(),
        "mongolian-traditional" => "mn-Mong".to_string(),
        "kazakh-cyrillic" => "kk-Cyrl".to_string(),
        other => canonicalize_bcp47_like(other),
    };

    Ok(canonical)
}

fn canonicalize_bcp47_like(value: &str) -> String {
    let mut segments = value.split('-');
    let Some(language) = segments.next() else {
        return value.to_string();
    };

    let mut result = language.to_ascii_lowercase();
    for segment in segments {
        result.push('-');
        if segment.len() <= 3 {
            result.push_str(&segment.to_ascii_uppercase());
        } else {
            let mut chars = segment.chars();
            if let Some(first) = chars.next() {
                result.push(first.to_ascii_uppercase());
                for ch in chars {
                    result.push(ch.to_ascii_lowercase());
                }
            }
        }
    }

    result
}
