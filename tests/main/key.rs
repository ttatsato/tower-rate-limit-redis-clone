use crate::helper::{
    self, DEFAULT_DURATION, EmptyKeyExtractor, FailingKeyExtractor, MultiKeyExtractor,
    NonUtf8KeyExtractor,
};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn invalid_string_works() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(NonUtf8KeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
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

#[tokio::test]
async fn empty_key_extractor_works() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(EmptyKeyExtractor {})
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
}

#[tokio::test]
async fn multi_key_extractor_works() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(MultiKeyExtractor::new())
        .fail_open(false)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
}
