use crate::helper::{
    self, DEFAULT_DURATION, EmptyKeyResolver, FailingKeyResolver, MultiKeyResolver, NoKeyResolver,
    NonUtf8KeyResolver,
};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn invalid_string_works() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(NonUtf8KeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn return_custom_response_when_key_resolve_fails() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(helper::rng())
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(FailingKeyResolver)
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::IM_A_TEAPOT)
        .await
}

#[tokio::test]
async fn empty_key_resolver_works() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(EmptyKeyResolver)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn no_key_resolver_fails_with_500() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(helper::rng())
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(NoKeyResolver)
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::INTERNAL_SERVER_ERROR)
        .await;
}

#[tokio::test]
async fn multi_key_resolver_works() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(MultiKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}
