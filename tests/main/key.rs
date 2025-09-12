use crate::helper::{self, DEFAULT_DURATION};
use axum::{body::Body, response::Response};
use http::{Request, StatusCode};
use tower_rate_limit_redis::{KeyExtractor, RateLimitLayer};

#[derive(Clone)]
pub struct NonUtf8KeyExtractor {}

impl KeyExtractor for NonUtf8KeyExtractor {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(vec![0xff, 0xfe, 0xfd, 0])
    }
}

#[tokio::test]
async fn invalid_string_works() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(NonUtf8KeyExtractor {})
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
}

#[derive(Clone)]
pub struct FailingKeyExtractor {}

impl KeyExtractor for FailingKeyExtractor {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        let mut res = Response::new(Body::from(()));
        *res.status_mut() = StatusCode::IM_A_TEAPOT;
        Err(res)
    }
}

#[tokio::test]
async fn return_custom_response_when_key_extractor_fails() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(helper::rng())
        .per(DEFAULT_DURATION)
        .key_extractor(FailingKeyExtractor {})
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::IM_A_TEAPOT)
        .await
}
