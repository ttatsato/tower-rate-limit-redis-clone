use crate::helper::{self, DEFAULT_DURATION, UniqueKeyExtractor};
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn remaining_header_is_correct() {
    let limit = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    let resp = client.get_allowed().await;
    let remaining = helper::get_header(resp, "x-ratelimit-remaining");
    assert_eq!(remaining, limit - 1);
}

#[tokio::test]
async fn retry_after_header_not_too_short() {
    let limit = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(Duration::from_secs(1) * limit.into())
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(limit, 0, 0).await;
    let resp = client.get_blocked().await;
    let retry_after = helper::get_header(resp, "retry-after");
    tokio::time::sleep(Duration::from_secs(retry_after.into())).await;
    client.get_allowed().await;
}

#[tokio::test]
async fn retry_after_header_not_too_long() {
    let limit = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(Duration::from_secs(1) * limit.into())
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(limit, 0, 0).await;
    let resp = client.get_blocked().await;
    let retry_after = helper::get_header(resp, "retry-after");
    tokio::time::sleep(Duration::from_secs_f32(
        Into::<f32>::into(retry_after) * 0.95,
    ))
    .await;
    client.get_blocked().await;
}
