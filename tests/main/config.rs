use crate::helpers::{self, StrKeyExtractor};
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
#[should_panic]
async fn limit_is_zero() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(0)
        .per(Duration::from_millis(1))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_zero() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(0))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_shorter_than_one_ms() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(1)
        .per(Duration::from_nanos(999))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .build();
}

#[tokio::test]
#[should_panic]
async fn window_is_loner_than_u32_max() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(u32::MAX as u64 + 1))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .build();
}

#[tokio::test]
async fn can_set_fail_open() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(100))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .fail_open(true)
        .build();
}

#[tokio::test]
async fn can_set_fail_close() {
    RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(1)
        .per(Duration::from_millis(100))
        .key_extractor(StrKeyExtractor::new("".to_string()))
        .fail_open(false)
        .build();
}
