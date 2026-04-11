use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;

use crate::error::TranslateError;
use crate::model::{
    ProviderMetadata, ProviderTranslationOutcome, TranslationRequest, TranslationResponse,
};
use crate::service::TranslationService;

#[derive(Clone)]
pub struct AppState {
    service: Arc<TranslationService>,
}

pub fn build_router(service: TranslationService) -> Router {
    let state = AppState {
        service: Arc::new(service),
    };

    Router::new()
        .route("/health", get(health))
        .route("/providers", get(list_providers))
        .route("/translate", post(translate))
        .route("/translate/all", post(translate_all))
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn list_providers(State(state): State<AppState>) -> Json<ProvidersResponse> {
    Json(ProvidersResponse {
        providers: state.service.providers(),
    })
}

async fn translate(
    State(state): State<AppState>,
    Json(request): Json<TranslationRequest>,
) -> Result<Json<TranslationResponse>, AppError> {
    let result = match request.provider.as_deref() {
        Some(provider_name) => {
            state
                .service
                .translate_with(provider_name, &request)
                .await?
        }
        None => state.service.translate_first_available(&request).await?,
    };

    Ok(Json(result))
}

async fn translate_all(
    State(state): State<AppState>,
    Json(request): Json<TranslationRequest>,
) -> Json<TranslateAllResponse> {
    Json(TranslateAllResponse {
        results: state.service.translate_all(&request).await,
    })
}

pub struct AppError(pub TranslateError);

impl From<TranslateError> for AppError {
    fn from(value: TranslateError) -> Self {
        Self(value)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            TranslateError::InvalidLanguageCode(_) => StatusCode::BAD_REQUEST,
            TranslateError::ProviderNotFound(_) => StatusCode::NOT_FOUND,
            TranslateError::UnsupportedLanguage { .. } => StatusCode::BAD_REQUEST,
            TranslateError::ProviderAlreadyRegistered(_) => StatusCode::CONFLICT,
            TranslateError::NoAvailableProvider => StatusCode::BAD_GATEWAY,
            TranslateError::ProviderFailed { .. } | TranslateError::Http(_) => {
                StatusCode::BAD_GATEWAY
            }
        };

        (
            status,
            Json(ErrorResponse {
                error: self.0.to_string(),
            }),
        )
            .into_response()
    }
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Debug, Serialize)]
struct ProvidersResponse {
    providers: Vec<ProviderMetadata>,
}

#[derive(Debug, Serialize)]
struct TranslateAllResponse {
    results: Vec<ProviderTranslationOutcome>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}
