use crate::helper::{self, DEFAULT_DURATION, UniqueKeyResolver, tracing::EVENT_RATE_LIMITED};
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn spans_are_entered_and_closed_when_passed() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, 0).await;
    tester.assert_n_spans(capacity);
}

#[tokio::test]
async fn spans_are_entered_and_closed_when_blocked() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_n_spans(capacity + extra);
}

#[tokio::test]
async fn emit_event_when_rate_limit_exceeded() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(UniqueKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_n_events(extra, EVENT_RATE_LIMITED);
}
