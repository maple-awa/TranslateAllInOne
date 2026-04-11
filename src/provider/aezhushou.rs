use reqwest::Url;
use serde_json::Value;

use crate::error::{TranslateError, TranslateResult};
use crate::model::{NormalizedTranslationRequest, TranslationResponse};
use crate::provider::TranslationProvider;

const AEZHUSHOU_URL: &str = "https://translate.aezhushou.com/translate_a/single";
const AEZHUSHOU_TK: &str = "466710.76642";
const AEZHUSHOU_LANGUAGE_MAP: &[(&str, &str)] = &[
    ("zh-CN", "zh-CN"),
    ("en", "en"),
    ("ru", "ru"),
    ("fr", "fr"),
    ("es", "es"),
    ("de", "de"),
    ("pt", "pt"),
    ("it", "it"),
    ("ja", "ja"),
    ("th", "th"),
    ("nl", "nl"),
    ("cs", "cs"),
    ("pl", "pl"),
    ("sq", "sq"),
    ("ar", "ar"),
    ("am", "am"),
    ("as", "as"),
    ("az", "az"),
    ("ee", "ee"),
    ("ay", "ay"),
    ("ga", "ga"),
    ("et", "et"),
    ("or", "or"),
    ("om", "om"),
    ("eu", "eu"),
    ("be", "be"),
    ("bm", "bm"),
    ("bg", "bg"),
    ("is", "is"),
    ("bs", "bs"),
    ("fa", "fa"),
    ("bho", "bho"),
    ("af", "af"),
    ("tt", "tt"),
    ("da", "da"),
    ("dv", "dv"),
    ("ti", "ti"),
    ("doi", "doi"),
    ("sa", "sa"),
    ("fil", "tl"),
    ("fi", "fi"),
    ("fy", "fy"),
    ("km", "km"),
    ("ka", "ka"),
    ("gom", "gom"),
    ("gu", "gu"),
    ("gn", "gn"),
    ("kk", "kk"),
    ("ht", "ht"),
    ("ko", "ko"),
    ("ha", "ha"),
    ("ky", "ky"),
    ("gl", "gl"),
    ("ca", "ca"),
    ("kn", "kn"),
    ("co", "co"),
    ("kri", "kri"),
    ("hr", "hr"),
    ("qu", "qu"),
    ("ku", "ku"),
    ("ckb", "ckb"),
    ("la", "la"),
    ("lv", "lv"),
    ("lo", "lo"),
    ("lt", "lt"),
    ("ln", "ln"),
    ("lg", "lg"),
    ("lb", "lb"),
    ("rw", "rw"),
    ("ro", "ro"),
    ("mg", "mg"),
    ("mt", "mt"),
    ("mr", "mr"),
    ("ml", "ml"),
    ("ms", "ms"),
    ("mk", "mk"),
    ("mai", "mai"),
    ("mi", "mi"),
    ("mni-Mtei", "mni-Mtei"),
    ("mn", "mn"),
    ("bn", "bn"),
    ("lus", "lus"),
    ("my", "my"),
    ("mww", "hmn"),
    ("xh", "xh"),
    ("zu", "zu"),
    ("ne", "ne"),
    ("no", "no"),
    ("pa", "pa"),
    ("ps", "ps"),
    ("ny", "ny"),
    ("ak", "ak"),
    ("sv", "sv"),
    ("sm", "sm"),
    ("sr", "sr"),
    ("nso", "nso"),
    ("st", "st"),
    ("si", "si"),
    ("eo", "eo"),
    ("sk", "sk"),
    ("sl", "sl"),
    ("sw", "sw"),
    ("gd", "gd"),
    ("ceb", "ceb"),
    ("so", "so"),
    ("tg", "tg"),
    ("te", "te"),
    ("ta", "ta"),
    ("tr", "tr"),
    ("tk", "tk"),
    ("cy", "cy"),
    ("ug", "ug"),
    ("ur", "ur"),
    ("uk", "uk"),
    ("uz", "uz"),
    ("he", "iw"),
    ("el", "el"),
    ("haw", "haw"),
    ("sd", "sd"),
    ("hu", "hu"),
    ("sn", "sn"),
    ("hy", "hy"),
    ("ig", "ig"),
    ("ilo", "ilo"),
    ("yi", "yi"),
    ("hi", "hi"),
    ("su", "su"),
    ("id", "id"),
    ("jv", "jw"),
    ("yo", "yo"),
    ("vi", "vi"),
    ("zh-TW", "zh-TW"),
    ("ts", "ts"),
];

#[derive(Debug, Clone)]
pub struct AezhushouProvider {
    client: reqwest::Client,
}

impl Default for AezhushouProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl AezhushouProvider {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait::async_trait]
impl TranslationProvider for AezhushouProvider {
    fn name(&self) -> &'static str {
        "aezhushou"
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        AEZHUSHOU_LANGUAGE_MAP
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let source_lang = self
            .map_source_language(request.source_lang.as_ref())?
            .unwrap_or_else(|| "auto".to_string());
        let target_lang = self.map_target_language(&request.target_lang)?;

        let mut url =
            Url::parse(AEZHUSHOU_URL).map_err(|error| TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: format!("invalid url: {error}"),
            })?;

        url.query_pairs_mut()
            .append_pair("client", "gtx")
            .append_pair("sl", &source_lang)
            .append_pair("tl", &target_lang)
            .append_pair("dt", "t")
            .append_pair("otf", "1")
            .append_pair("ssel", "0")
            .append_pair("tsel", "0")
            .append_pair("kc", "3")
            .append_pair("tk", AEZHUSHOU_TK)
            .append_pair("q", &request.text);

        let response = self.client.get(url).send().await?;
        let status = response.status();
        let body: Value = response.json().await?;

        if !status.is_success() {
            return Err(TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: body.to_string(),
            });
        }

        let translated_text = extract_google_like_translation(&body).ok_or_else(|| {
            TranslateError::ProviderFailed {
                provider: self.name().to_string(),
                message: format!("unexpected response: {body}"),
            }
        })?;

        Ok(TranslationResponse {
            provider: self.name().to_string(),
            translated_text,
            detected_source_lang: extract_google_like_source_lang(&body).or_else(|| {
                request
                    .source_lang
                    .as_ref()
                    .map(|lang| lang.as_str().to_string())
            }),
            target_lang: request.target_lang.as_str().to_string(),
        })
    }
}

fn extract_google_like_translation(value: &Value) -> Option<String> {
    let segments = value.get(0)?.as_array()?;
    let mut parts = Vec::new();

    for segment in segments {
        let translated = segment.get(0).and_then(Value::as_str)?;
        parts.push(translated.to_string());
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(""))
    }
}

fn extract_google_like_source_lang(value: &Value) -> Option<String> {
    let code = value.get(2)?.as_str()?;
    Some(match code {
        "iw" => "he".to_string(),
        "jw" => "jv".to_string(),
        "tl" => "fil".to_string(),
        "hmn" => "mww".to_string(),
        other => other.to_string(),
    })
}
