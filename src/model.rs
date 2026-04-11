use crate::error::TranslateResult;
use crate::language::Language;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub text: String,
    pub source_lang: Option<String>,
    pub target_lang: String,
    pub provider: Option<String>,
}

impl TranslationRequest {
    pub fn new(text: impl Into<String>, target_lang: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            source_lang: None,
            target_lang: target_lang.into(),
            provider: None,
        }
    }

    pub fn with_source_lang(mut self, source_lang: impl Into<String>) -> Self {
        self.source_lang = Some(source_lang.into());
        self
    }

    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    pub fn normalize(&self) -> TranslateResult<NormalizedTranslationRequest> {
        Ok(NormalizedTranslationRequest {
            text: self.text.clone(),
            source_lang: self
                .source_lang
                .as_deref()
                .map(Language::parse)
                .transpose()?,
            target_lang: Language::parse(&self.target_lang)?,
            provider: self.provider.clone(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct NormalizedTranslationRequest {
    pub text: String,
    pub source_lang: Option<Language>,
    pub target_lang: Language,
    pub provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResponse {
    pub provider: String,
    pub translated_text: String,
    pub detected_source_lang: Option<String>,
    pub target_lang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderTranslationOutcome {
    pub provider: String,
    pub response: Option<TranslationResponse>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderMetadata {
    pub name: String,
    pub auto_source_code: Option<String>,
    pub language_mappings: Vec<LanguageMapping>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanguageMapping {
    pub internal_code: String,
    pub provider_code: String,
}
