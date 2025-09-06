mod client;
mod conn;
mod container;
mod key_extractor;

pub use conn::*;
pub use key_extractor::*;

use axum::{Router, body::Body, routing::get};
use client::TestClient;
use http::StatusCode;
use tower_rate_limit_redis::{KeyExtractor, RateLimitLayer};

pub async fn start_app<K>(rate_limit_layer: RateLimitLayer<K>) -> TestClient
where
    K: KeyExtractor<ErrorBody = Body> + Send + Sync + 'static,
{
    let router = Router::new()
        .route("/", get(|| async { StatusCode::NO_CONTENT }))
        .layer(rate_limit_layer);
    let listener = tokio::net::TcpListener::bind("localhost:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = axum::serve(listener, router);
    tokio::spawn(async move { app.await });
    TestClient::new(port)
}

pub fn rng() -> u16 {
    rand::random_range(5..=10)
}
