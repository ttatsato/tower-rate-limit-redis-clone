use crate::helper::{
    self, DEFAULT_DURATION, EmptyKeyExtractor, MultiKeyExtractor, NonUtf8KeyExtractor,
    TracingKeyExtractor, UniqueKeyExtractor, tracing::EVENT_PARSING,
};
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn spans_have_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let extra = helper::rng();
    let key_extractor = UniqueKeyExtractor::new();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(key_extractor.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_spans_have_field("key", &key_extractor.key);
}

#[tokio::test]
async fn non_utf8_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await; // key not unique
    let limit = helper::rng();
    let extra = helper::rng();
    let key_extractor = NonUtf8KeyExtractor::new();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(key_extractor.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_spans_have_field("key", &helper::tracing::format_bytes(&key_extractor.key));
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn custom_key_extraction_events_in_span() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(TracingKeyExtractor::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_n_events(limit + extra, EVENT_PARSING);
}

#[tokio::test]
async fn empty_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await; // key not unique
    let limit = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(EmptyKeyExtractor {})
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_spans_have_field("key", "");
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn multiple_keys() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let limit = helper::rng();
    let extra = helper::rng();
    let key_extractor = MultiKeyExtractor::new();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .limit(limit)
        .per(DEFAULT_DURATION)
        .key_extractor(key_extractor.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(limit, extra).await;
    tester.assert_spans_have_field("key", &key_extractor.key[0]);
}
