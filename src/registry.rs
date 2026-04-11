use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{TranslateError, TranslateResult};
use crate::model::ProviderMetadata;
use crate::provider::TranslationProvider;

#[derive(Default, Clone)]
pub struct ProviderRegistry {
    providers: HashMap<String, Arc<dyn TranslationProvider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<P>(&mut self, provider: P) -> &mut Self
    where
        P: TranslationProvider + 'static,
    {
        self.providers
            .insert(provider.name().to_string(), Arc::new(provider));
        self
    }

    pub fn try_register<P>(&mut self, provider: P) -> TranslateResult<&mut Self>
    where
        P: TranslationProvider + 'static,
    {
        let name = provider.name().to_string();
        if self.providers.contains_key(&name) {
            return Err(TranslateError::ProviderAlreadyRegistered(name));
        }
        self.providers.insert(name, Arc::new(provider));
        Ok(self)
    }

    pub fn get(&self, provider_name: &str) -> TranslateResult<Arc<dyn TranslationProvider>> {
        self.providers
            .get(provider_name)
            .cloned()
            .ok_or_else(|| TranslateError::ProviderNotFound(provider_name.to_string()))
    }

    pub fn all(&self) -> Vec<Arc<dyn TranslationProvider>> {
        self.providers.values().cloned().collect()
    }

    pub fn names(&self) -> Vec<&str> {
        self.providers.keys().map(String::as_str).collect()
    }

    pub fn metadata(&self) -> Vec<ProviderMetadata> {
        self.providers
            .values()
            .map(|provider| provider.metadata())
            .collect()
    }
}
