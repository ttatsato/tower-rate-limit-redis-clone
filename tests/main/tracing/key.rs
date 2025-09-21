use crate::helper::{
    self, DEFAULT_DURATION, EmptyKeyResolver, MultiKeyResolver, NoKeyResolver, NonUtf8KeyResolver,
    TracingKeyResolver, UniqueKeyResolver, tracing::EVENT_PARSING,
};
use http::StatusCode;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn spans_have_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let extra = helper::rng();
    let key_resolver = UniqueKeyResolver::new();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(key_resolver.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_spans_have_field("key", &key_resolver.key);
}

#[tokio::test]
async fn non_utf8_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await; // key not unique
    let capacity = helper::rng();
    let extra = helper::rng();
    let key_resolver = NonUtf8KeyResolver::new();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(key_resolver.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_spans_have_field("key", &helper::tracing::format_bytes(&key_resolver.key));
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn custom_key_resolve_events_in_span() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(TracingKeyResolver::new())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_n_events(capacity + extra, EVENT_PARSING);
}

#[tokio::test]
async fn empty_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await; // key not unique
    let capacity = helper::rng();
    let extra = helper::rng();
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(EmptyKeyResolver)
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_spans_have_field("key", "");
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn no_key() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let (container, conn) = helper::next_redis_conn().await; // key not unique
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .capacity(helper::rng())
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(NoKeyResolver)
        .build();
    let client = helper::start_app(layer).await;
    client
        .assert_n_status(helper::rng(), StatusCode::INTERNAL_SERVER_ERROR)
        .await;
    tester.assert_spans_have_field("key", &helper::tracing::format_bytes(&[][..]));
    helper::rm_container(container, conn).await;
}

#[tokio::test]
async fn multiple_keys() {
    let (tester, _guard) = helper::tracing::set_subscriber();
    let capacity = helper::rng();
    let extra = helper::rng();
    let key_resolver = MultiKeyResolver::new();
    let layer = RateLimitLayer::builder()
        .conn(helper::default_redis_conn().await)
        .capacity(capacity)
        .emission_interval(DEFAULT_DURATION)
        .key_resolver(key_resolver.clone())
        .build();
    let client = helper::start_app(layer).await;
    client.assert_allowed_blocked(capacity, extra).await;
    tester.assert_spans_have_field("key", &key_resolver.key[0]);
}
