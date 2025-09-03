use crate::helpers::{self, StrKeyExtractor};
use futures::future;
use http::StatusCode;
use nanoid::nanoid;
use std::{thread, time::Duration};
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn layer_works() {
    let layer = RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(u16::MAX)
        .per(Duration::from_millis(1))
        .key_extractor(StrKeyExtractor::new(nanoid!()))
        .build();
    let client = helpers::start_app(layer).await;
    let res = client.get().await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn too_many_requests() {
    let layer = RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(2)
        .per(Duration::from_millis(200))
        .key_extractor(StrKeyExtractor::new(nanoid!()))
        .build();
    let client = helpers::start_app(layer).await;

    let futures = (0..2).map(|_| {
        let client = client.clone();
        async move {
            let res = client.get().await;
            assert_eq!(res.status(), StatusCode::NO_CONTENT);
        }
    });

    future::join_all(futures).await;

    let res = client.get().await;
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn requests_refill() {
    let window = Duration::from_millis(200);
    let layer = RateLimitLayer::builder()
        .conn(helpers::new_redis_conn().await)
        .limit(2)
        .per(window)
        .key_extractor(StrKeyExtractor::new(nanoid!()))
        .build();
    let client = helpers::start_app(layer).await;

    let futures = (0..2).map(|_| {
        let client = client.clone();
        async move {
            let res = client.get().await;
            assert_eq!(res.status(), StatusCode::NO_CONTENT);
        }
    });

    future::join_all(futures).await;
    thread::sleep(window);

    let res = client.get().await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}
