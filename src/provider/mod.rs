pub mod aezhushou;
pub mod mock;
pub mod niutrans;
pub mod youdao;

use crate::error::{TranslateError, TranslateResult};
use crate::language::Language;
use crate::model::{
    LanguageMapping, NormalizedTranslationRequest, ProviderMetadata, TranslationResponse,
};

#[derive(Debug, Clone, Copy)]
pub enum LanguageRole {
    Source,
    Target,
}

#[async_trait::async_trait]
pub trait TranslationProvider: Send + Sync {
    fn name(&self) -> &'static str;

    fn supports(&self, _request: &NormalizedTranslationRequest) -> bool {
        true
    }

    fn auto_source_code(&self) -> Option<&'static str> {
        Some("auto")
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    fn map_language(&self, language: &Language, _role: LanguageRole) -> TranslateResult<String> {
        let mappings = self.language_map();
        if mappings.is_empty() {
            return Ok(language.as_str().to_string());
        }

        mappings
            .iter()
            .find(|(internal, _)| *internal == language.as_str())
            .map(|(_, provider)| (*provider).to_string())
            .ok_or_else(|| TranslateError::UnsupportedLanguage {
                provider: self.name().to_string(),
                language: language.as_str().to_string(),
            })
    }

    fn map_source_language(&self, language: Option<&Language>) -> TranslateResult<Option<String>> {
        match language {
            Some(language) => self.map_language(language, LanguageRole::Source).map(Some),
            None => Ok(self.auto_source_code().map(str::to_string)),
        }
    }

    fn map_target_language(&self, language: &Language) -> TranslateResult<String> {
        self.map_language(language, LanguageRole::Target)
    }

    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            name: self.name().to_string(),
            auto_source_code: self.auto_source_code().map(str::to_string),
            language_mappings: self
                .language_map()
                .iter()
                .map(|(internal_code, provider_code)| LanguageMapping {
                    internal_code: (*internal_code).to_string(),
                    provider_code: (*provider_code).to_string(),
                })
                .collect(),
        }
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse>;
}
