use crate::error::{TranslateError, TranslateResult};
use crate::model::{
    ProviderMetadata, ProviderTranslationOutcome, TranslationRequest, TranslationResponse,
};
use crate::registry::ProviderRegistry;

#[derive(Clone)]
pub struct TranslationService {
    registry: ProviderRegistry,
}

impl TranslationService {
    pub fn new(registry: ProviderRegistry) -> Self {
        Self { registry }
    }

    pub fn registry(&self) -> &ProviderRegistry {
        &self.registry
    }

    pub async fn translate_with(
        &self,
        provider_name: &str,
        request: &TranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let normalized = request.normalize()?;
        let provider = self.registry.get(provider_name)?;
        provider.translate(&normalized).await
    }

    pub async fn translate_first_available(
        &self,
        request: &TranslationRequest,
    ) -> TranslateResult<TranslationResponse> {
        let normalized = request.normalize()?;

        for provider in self.registry.all() {
            if !provider.supports(&normalized) {
                continue;
            }

            match provider.translate(&normalized).await {
                Ok(response) => return Ok(response),
                Err(_) => continue,
            }
        }

        Err(TranslateError::NoAvailableProvider)
    }

    pub async fn translate_all(
        &self,
        request: &TranslationRequest,
    ) -> Vec<ProviderTranslationOutcome> {
        let normalized = match request.normalize() {
            Ok(normalized) => normalized,
            Err(error) => {
                let provider = request
                    .provider
                    .clone()
                    .unwrap_or_else(|| "request".to_string());
                return vec![ProviderTranslationOutcome {
                    provider,
                    response: None,
                    error: Some(error.to_string()),
                }];
            }
        };
        let mut results = Vec::new();

        for provider in self.registry.all() {
            if !provider.supports(&normalized) {
                continue;
            }

            let provider_name = provider.name().to_string();
            match provider.translate(&normalized).await {
                Ok(response) => results.push(ProviderTranslationOutcome {
                    provider: provider_name,
                    response: Some(response),
                    error: None,
                }),
                Err(error) => results.push(ProviderTranslationOutcome {
                    provider: provider_name,
                    response: None,
                    error: Some(error.to_string()),
                }),
            }
        }

        results
    }

    pub fn providers(&self) -> Vec<ProviderMetadata> {
        self.registry.metadata()
    }
}
