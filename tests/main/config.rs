use crate::helper::{self, DEFAULT_DURATION, FallibleKeyResolver, TIMEOUT, UniqueKeyResolver};
use http::StatusCode;
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
#[should_panic]
async fn limit_is_zero() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(0)
        .emission_interval(Duration::from_millis(1))
        .key_resolver(UniqueKeyResolver::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_zero() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(1)
        .emission_interval(Duration::from_millis(0))
        .key_resolver(UniqueKeyResolver::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_shorter_than_one_ms() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(1)
        .emission_interval(Duration::from_nanos(999))
        .key_resolver(UniqueKeyResolver::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_loner_than_u32_max() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(1)
        .emission_interval(Duration::from_millis(u32::MAX as u64 + 1))
        .key_resolver(UniqueKeyResolver::new())
        .build();
}

#[tokio::test]
async fn overwrite_conn() {
    let (container, conn) = helper::next_redis_conn().await;
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn overwrite_key_resolver() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(helper::rng())
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(FallibleKeyResolver::new(false))
        .key_resolver(FallibleKeyResolver::new(true))
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::IM_A_TEAPOT)
        .await
}

#[tokio::test]
async fn overwrite_limit() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(1)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
#[should_panic]
async fn overwrite_window() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .emission_interval(Duration::from_millis(0))
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn overwrite_fail_open_with_false() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .fail_open(true)
        .fail_open(false)
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_n_status(helper::rng(), StatusCode::INTERNAL_SERVER_ERROR)
        .await;
}

#[tokio::test]
async fn overwrite_timeout() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(u16::MAX)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .timeout(TIMEOUT)
        .timeout(TIMEOUT + Duration::from_secs(2))
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() + 1);
    client.assert_allowed_blocked(1, 0).await;
    helper::rm_container(container, conn).await;
}
