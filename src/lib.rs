pub mod error;
pub mod http;
pub mod language;
pub mod logging;
pub mod model;
pub mod provider;
pub mod registry;
pub mod service;

pub use error::{TranslateError, TranslateResult};
pub use language::Language;
pub use model::{
    ProviderMetadata, ProviderTranslationOutcome, TranslationRequest, TranslationResponse,
};
pub use provider::TranslationProvider;
pub use registry::ProviderRegistry;
pub use service::TranslationService;

#[macro_export]
macro_rules! register_providers {
    ($registry:expr, $($provider:expr),+ $(,)?) => {{
        $(
            $registry.register($provider);
        )+
    }};
}
