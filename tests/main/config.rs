use crate::helper::{self, DEFAULT_DURATION, FallibleKeyExtractor, TIMEOUT, UniqueKeyExtractor};
use http::StatusCode;
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
#[should_panic]
async fn limit_is_zero() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(0)
        .per(Duration::from_millis(1))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_zero() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(0))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_shorter_than_one_ms() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(1)
        .per(Duration::from_nanos(999))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_loner_than_u32_max() {
    RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(u32::MAX as u64 + 1))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
}

#[tokio::test]
async fn overwrite_conn() {
    let (container, conn) = helper::next_redis_conn().await;
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client.assert_allowed_blocked(limit, extra).await;
}

#[tokio::test]
async fn overwrite_key_extractor() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(helper::rng())
        .per(DEFAULT_DURATION)
        .key_extractor(FallibleKeyExtractor::new(false))
        .key_extractor(FallibleKeyExtractor::new(true))
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::IM_A_TEAPOT)
        .await
}

#[tokio::test]
async fn overwrite_limit() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(1)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
}

#[tokio::test]
#[should_panic]
async fn overwrite_window() {
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .per(Duration::from_millis(0))
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
}

#[tokio::test]
async fn overwrite_fail_open_with_false() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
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
        .limit(u16::MAX)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .timeout(TIMEOUT)
        .timeout(TIMEOUT + Duration::from_secs(2))
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() + 1);
    client.assert_allowed_blocked(1, 0).await;
    helper::rm_container(container, conn).await;
}
