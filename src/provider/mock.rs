use crate::error::TranslateResult;
use crate::model::{NormalizedTranslationRequest, TranslationResponse};
use crate::provider::TranslationProvider;

#[derive(Debug, Default)]
pub struct MockProvider;

const MOCK_LANGUAGE_MAP: &[(&str, &str)] = &[
    ("en", "en"),
    ("zh-CN", "zh"),
    ("zh-TW", "cht"),
    ("ja", "jp"),
    ("ko", "kor"),
];

#[async_trait::async_trait]
impl TranslationProvider for MockProvider {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn language_map(&self) -> &'static [(&'static str, &'static str)] {
        MOCK_LANGUAGE_MAP
    }

    async fn translate(
        &self,
        request: &NormalizedTranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let source_lang = self.map_source_language(request.source_lang.as_ref())?;
        let target_lang = self.map_target_language(&request.target_lang)?;

        Ok(TranslationResponse {
            provider: self.name().to_string(),
            translated_text: format!(
                "[{} -> {}] {}",
                source_lang.unwrap_or_else(|| "auto".to_string()),
                target_lang,
                request.text
            ),
            detected_source_lang: request
                .source_lang
                .as_ref()
                .map(|language| language.as_str().to_string())
                .or_else(|| Some("auto".to_string())),
            target_lang: request.target_lang.as_str().to_string(),
        })
    }
}
