use crate::helper::{self, UniqueKeyResolver};
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn retry_after_header_not_too_short() {
    let capacity = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(Duration::from_secs(1) * capacity.into())
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, 0).await;
    let resp = client.get_blocked().await;
    let retry_after = helper::get_header(resp, "retry-after");
    tokio::time::sleep(Duration::from_secs(retry_after.into())).await;
    client.get_allowed().await;
}

#[tokio::test]
async fn retry_after_header_not_too_long() {
    let capacity = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(Duration::from_secs(1) * capacity.into())
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, 0).await;
    let resp = client.get_blocked().await;
    let retry_after = helper::get_header(resp, "retry-after");
    tokio::time::sleep(Duration::from_secs_f32(
        Into::<f32>::into(retry_after) * 0.95,
    ))
    .await;
    client.get_blocked().await;
}
