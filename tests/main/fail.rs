use crate::helpers::{self, UniqueKeyExtractor};
use futures::future;
use http::StatusCode;
use std::time::Duration;
use tower_rate_limit_redis::RateLimitLayer;

#[tokio::test]
async fn fail_open_works() {
    let (container, conn) = helpers::new_redis_conn(16379).await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(Duration::from_millis(200))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(true)
        .build();
    let client = helpers::start_app(layer).await;
    helpers::rm_container(container, conn).await;
    let futures = (0..5).map(|_| {
        let client = client.clone();
        async move {
            let res = client.get().await;
            assert_eq!(res.status(), StatusCode::NO_CONTENT);
        }
    });
    future::join_all(futures).await;
}

#[tokio::test]
async fn fail_open_does_not_pass_if_redis_is_alive() {
    let (container, conn) = helpers::new_redis_conn(16380).await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(Duration::from_millis(200))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(true)
        .build();
    let client = helpers::start_app(layer).await;
    let res = client.get().await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let futures = (0..5).map(|_| {
        let client = client.clone();
        async move {
            let res = client.get().await;
            assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        }
    });
    future::join_all(futures).await;
    helpers::rm_container(container, conn).await;
}

#[tokio::test]
async fn fail_close_works() {
    let (container, conn) = helpers::new_redis_conn(16381).await;
    let layer = RateLimitLayer::builder()
        .conn(conn.clone())
        .limit(1)
        .per(Duration::from_millis(200))
        .key_extractor(UniqueKeyExtractor::new())
        .fail_open(false)
        .build();
    let client = helpers::start_app(layer).await;
    helpers::rm_container(container, conn).await;
    let futures = (0..5).map(|_| {
        let client = client.clone();
        async move {
            let res = client.get().await;
            assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }
    });
    future::join_all(futures).await;
}
