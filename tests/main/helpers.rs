use axum::{Router, body::Body, routing::get};
use http::{Request, StatusCode};
use nanoid::nanoid;
use podi::{Container, ContainerError};
use redis::aio::MultiplexedConnection;
use std::convert::Infallible;
use tokio::sync::OnceCell;
use tower_rate_limit_redis::{KeyExtractor, RateLimitLayer};

static REDIS_CLIENT: OnceCell<redis::Client> = OnceCell::const_new();
pub const DEFAULT_REDIS_PORT: u16 = 6379;

pub async fn default_redis_conn() -> MultiplexedConnection {
    let client = REDIS_CLIENT
        .get_or_init(|| async { new_redis_client(DEFAULT_REDIS_PORT).await })
        .await;
    return get_conn(client).await;
}

async fn new_redis_client(port: u16) -> redis::Client {
    let container = KvContainer::new(port);
    container.start().unwrap();
    let client = redis::Client::open(format!("valkey://localhost:{port}"))
        .expect("Failed to create Redis client");
    tokio::time::sleep(Duration::from_millis(100)).await;
    client
}

async fn get_conn(client: &redis::Client) -> MultiplexedConnection {
    client
        .get_multiplexed_async_connection()
        .await
        .expect("Failed to connect to Redis")
}

#[derive(Clone)]
pub struct TestClient {
    port: u16,
    client: reqwest::Client,
}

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
    TestClient {
        port,
        client: reqwest::Client::default(),
    }
}

impl TestClient {
    pub async fn get(&self) -> reqwest::Response {
        self.client
            .get(format!("http://localhost:{}", self.port))
            .send()
            .await
            .expect("Failed to execute request")
    }
}

#[derive(Clone)]
pub struct UniqueKeyExtractor {
    key: String,
}

impl UniqueKeyExtractor {
    pub fn new() -> Self {
        UniqueKeyExtractor { key: nanoid!() }
    }
}

impl KeyExtractor for UniqueKeyExtractor {
    type Key = String;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

pub struct KvContainer {
    container_name: String,
    args: Vec<String>,
}

impl Container for KvContainer {
    type Error = Infallible;

    fn name(&self, _: podi::Token) -> &str {
        &self.container_name
    }

    fn image(&self, _: podi::Token) -> &str {
        "valkey/valkey:9.0.0-rc1-alpine3.22"
    }

    fn args(&self, _: podi::Token) -> Vec<&str> {
        self.args.iter().map(String::as_str).collect()
    }
}

impl KvContainer {
    fn new(port: u16) -> Self {
        Self {
            container_name: format!("trlr_test_{port}"),
            args: vec!["--publish".to_string(), format!("{port}:6379")],
        }
    }

    fn start(&self) -> Result<(), ContainerError<Infallible>> {
        podi::start(self)
    }
}
