use crate::helper::{self, DEFAULT_DURATION, TIMEOUT, UniqueKeyResolver};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn naturally_not_timed_out() {
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(u16::MAX)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .timeout(TIMEOUT)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(1, 0).await;
}

#[tokio::test]
async fn simulation_works() {
    let (container, conn) = helper::next_redis_conn().await;
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .timeout(TIMEOUT)
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() - 1);
    client.assert_allowed_blocked(capacity, extra).await;
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn timed_out() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(u16::MAX)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .timeout(TIMEOUT)
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() + 1);
    client
        .assert_n_status(helper::rng(), StatusCode::INTERNAL_SERVER_ERROR)
        .await;
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn do_not_time_out_if_no_timeout_is_set() {
    let (container, conn) = helper::next_redis_conn().await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(u16::MAX)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::redis_sleep(conn.clone(), TIMEOUT.as_secs() + 1);
    client.assert_allowed_blocked(1, 0).await;
    helper::rm_container(container, conn).await;
}
