use thiserror::Error;

pub type TranslateResult<T> = Result<T, TranslateError>;

#[derive(Debug, Error)]
pub enum TranslateError {
    #[error("invalid language code `{0}`")]
    InvalidLanguageCode(String),
    #[error("provider `{0}` already registered")]
    ProviderAlreadyRegistered(String),
    #[error("provider `{0}` not found")]
    ProviderNotFound(String),
    #[error("provider `{provider}` does not support language `{language}`")]
    UnsupportedLanguage { provider: String, language: String },
    #[error("provider `{provider}` failed: {message}")]
    ProviderFailed { provider: String, message: String },
    #[error("no available provider could handle this request")]
    NoAvailableProvider,
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}
