mod client;
mod conn;
mod container;
mod key_resolver;
mod timeout;
#[cfg(feature = "tracing")]
pub mod tracing;

pub use conn::*;
#[cfg(feature = "tracing")]
pub use key_resolver::tracing::*;
pub use key_resolver::*;
pub use timeout::*;

use axum::{Router, body::Body, routing::get};
use client::TestClient;
use http::StatusCode;
use reqwest::Response;
use std::time::Duration;
use tower_rate_limit_redis::{KeyResolver, RateLimitLayer};

pub const DEFAULT_DURATION: Duration = Duration::from_millis(100);

pub async fn start_app<K>(rate_limit_layer: RateLimitLayer<K>) -> TestClient
where
    K: KeyResolver<ErrorBody = Body> + Send + Sync + 'static,
{
    let router = Router::new()
        .route(
            "/",
            get(|| async {
                #[cfg(feature = "tracing")]
                ::tracing::info!("{}", tracing::EVENT_NOT_IN_SPAN);
                StatusCode::NO_CONTENT
            }),
        )
        .route_layer(rate_limit_layer);
    let listener = tokio::net::TcpListener::bind("localhost:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = axum::serve(listener, router);
    tokio::spawn(async move { app.await });
    TestClient::new(port)
}

pub fn rng() -> u16 {
    rand::random_range(5..=10)
}

pub fn get_header(resp: Response, header: &str) -> u16 {
    let value = resp
        .headers()
        .get(header)
        .unwrap_or_else(|| panic!("Missing header {header}"));
    value
        .to_str()
        .unwrap_or_else(|_| panic!("Failed to convert {value:?} to str"))
        .parse()
        .unwrap()
}
