use crate::helper::{self, DEFAULT_DURATION, TIMEOUT, UniqueKeyResolver};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn fail_open_works_for_connection_closed() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client.assert_allowed_blocked(helper::rng(), 0).await;
}

#[tokio::test]
async fn fail_open_works_for_redis_timeout() {
    let (container, conn) = helper::next_redis_conn().await;
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .timeout(TIMEOUT)
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() + 1);
    client.assert_allowed_blocked(capacity + extra, 0).await;
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn fail_open_does_not_pass_if_redis_is_alive() {
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
}

#[tokio::test]
async fn fail_close_works() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_n_status(helper::rng(), StatusCode::INTERNAL_SERVER_ERROR)
        .await;
}
