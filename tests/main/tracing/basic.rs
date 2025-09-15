use crate::helper::{self, DEFAULT_DURATION, UniqueKeyExtractor, tracing::EVENT_RATE_LIMITED};
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn spans_are_entered_and_closed_when_passed() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, 0).await;
    tester.assert_n_spans(limit);
}

#[tokio::test]
async fn spans_are_entered_and_closed_when_blocked() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_n_spans(limit + extra);
}

#[tokio::test]
async fn emit_event_when_rate_limit_exceeded() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(UniqueKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_n_events(extra, EVENT_RATE_LIMITED);
}
