use crate::helper::{self, UniqueKeyExtractor};
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn fail_open_works() {
    let (container, conn) = helper::new_redis_conn(16379).await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(Duration::from_millis(100))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_allowed_blocked_failed(helper::rng(), 0, 0)
        .await;
}

#[tokio::test]
async fn fail_open_does_not_pass_if_redis_is_alive() {
    let (container, conn) = helper::new_redis_conn(16380).await;
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(limit)
        .per(Duration::from_millis(100))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked_failed(limit, extra, 0).await;
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn fail_close_works() {
    let (container, conn) = helper::new_redis_conn(16381).await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(Duration::from_millis(100))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(false)
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_allowed_blocked_failed(0, 0, helper::rng())
        .await;
}
