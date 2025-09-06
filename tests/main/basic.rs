use crate::helper::{self, UniqueKeyExtractor};
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn layer_works() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(u16::MAX)
        .per(Duration::from_millis(1))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(1, 0, 0).await;
}

#[tokio::test]
async fn too_many_requests() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(Duration::from_millis(500))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(limit, extra, 0).await;
}

#[tokio::test]
async fn requests_refill() {
    let limit = helper::rng();
    let window = Duration::from_millis(500);
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(window)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(limit, 0, 0).await;
    tokio::time::sleep(window * 2).await;
    client.assert_allowed_blocked_failed(limit, 0, 0).await;
}
