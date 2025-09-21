use crate::helper::{self, DEFAULT_DURATION, UniqueKeyResolver};
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn layer_works() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(u16::MAX)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(1, 0).await;
}

#[tokio::test]
async fn too_many_requests() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn requests_refill() {
    let capacity = helper::rng();
    let window = DEFAULT_DURATION * capacity.into();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, 0).await;
    tokio::time::sleep(window).await;
    client.assert_allowed_blocked(capacity, 0).await;
}
