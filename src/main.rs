use log::info;
use tokio::net::TcpListener;

use translate_all_in_one::http::build_router;
use translate_all_in_one::logging::init_logging;
use translate_all_in_one::provider::aezhushou::AezhushouProvider;
use translate_all_in_one::provider::mock::MockProvider;
use translate_all_in_one::provider::niutrans::NiuTransProvider;
use translate_all_in_one::provider::youdao::YoudaoProvider;
use translate_all_in_one::{ProviderRegistry, TranslationService, register_providers};

#[tokio::main]
async fn main() {
    init_logging();

    let mut registry = ProviderRegistry::new();
    register_providers!(
        registry,
        MockProvider,
        NiuTransProvider::default(),
        AezhushouProvider::default(),
        YoudaoProvider::default()
    );

    let service = TranslationService::new(registry);
    let app = build_router(service);
    let address = "0.0.0.0:3000";
    let listener = TcpListener::bind(address)
        .await
        .expect("failed to bind HTTP server");

    info!("translate aggregator listening on http://{address}");
    info!("GET  /health");
    info!("GET  /providers");
    info!("POST /translate");
    info!("POST /translate/all");

    axum::serve(listener, app)
        .await
        .expect("failed to run HTTP server");
}
