use crate::helper::{
    self, DEFAULT_DURATION, TIMEOUT, UniqueKeyResolver,
    tracing::{EVENT_CHECK_FAILED, EVENT_FAILING_OPEN, EVENT_TIMED_OUT},
};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn emit_event_when_failed() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await;
    let sent = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_n_status(sent, StatusCode::INTERNAL_SERVER_ERROR)
        .await;
    tester.assert_n_events(sent, EVENT_CHECK_FAILED);
}

#[tokio::test]
async fn failed_events_have_error_field() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await;
    let sent = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client
        .assert_n_status(sent, StatusCode::INTERNAL_SERVER_ERROR)
        .await;
    tester.assert_events_have_field(EVENT_CHECK_FAILED, "error");
}

#[tokio::test]
async fn emit_event_when_failing_open() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await;
    let sent = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(1)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .fail_open(true)
        .build();
    let client = helper::start_app(layer).await;
    helper::rm_container(container, conn).await;
    client.assert_allowed_blocked(sent, 0).await;
    tester.assert_n_events(sent, EVENT_FAILING_OPEN);
}

#[tokio::test]
async fn emit_event_when_timed_out() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await;
    let sent = helper::rng();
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
        .assert_n_status(sent, StatusCode::INTERNAL_SERVER_ERROR)
        .await;
    tester.assert_n_events(sent, EVENT_TIMED_OUT);
    helper::rm_container(container, conn).await;
}
