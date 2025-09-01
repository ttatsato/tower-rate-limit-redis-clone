use axum::{Router, routing::get};
use http::StatusCode;
use redis::aio::MultiplexedConnection;
use reqwest::Response;
use tokio::sync::OnceCell;
use tower_rate_limit_redis::RateLimitLayer;

static REDIS_CLIENT: OnceCell<redis::Client> = OnceCell::const_new();

pub async fn new_redis_conn() -> MultiplexedConnection {
    REDIS_CLIENT
        .get_or_init(|| async {
            redis::Client::open("valkey://localhost").expect("Failed to create Redis client")
        })
        .await
        .get_multiplexed_async_connection()
        .await
        .expect("Failed to connect to Redis")
}

#[derive(Clone)]
pub struct TestClient {
    port: u16,
    client: reqwest::Client,
}

pub async fn start_app(rate_limit_layer: RateLimitLayer) -> TestClient {
    let router = Router::new()
        .route("/", get(|| async { StatusCode::NO_CONTENT }))
        .layer(rate_limit_layer);
    let listener = tokio::net::TcpListener::bind("localhost:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = axum::serve(listener, router);
    tokio::spawn(async move { app.await });
    TestClient {
        port,
        client: reqwest::Client::default(),
    }
}

impl TestClient {
    pub async fn get(&self) -> Response {
        self.client
            .get(format!("http://localhost:{}", self.port))
            .send()
            .await
            .expect("Failed to execute request")
    }
}
