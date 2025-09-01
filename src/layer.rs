use crate::{service::RateLimit, store::Store};
use buildstructor::buildstructor;
use redis::aio::MultiplexedConnection;
use std::time::Duration;
use tower::Layer;

#[derive(Debug, Clone)]
pub struct RateLimitLayer {
    store: Store,
    limit: u16,
    window: u32,
    key: String,
}

#[buildstructor]
impl RateLimitLayer {
    #[builder(visibility = "pub")]
    fn new(conn: MultiplexedConnection, limit: u16, per: Duration, key: String) -> Self {
        assert!(limit > 0, "limit cannot be 0");
        let window = per.as_millis();
        assert!(
            window >= 1,
            "window cannot be shorter than 1 millisecond. Got {per:?}",
        );

        Self {
            store: Store::new(conn),
            limit,
            window: window.try_into().unwrap_or_else(|_| {
                panic!(
                    "per duration is too long. Max allowed is {:?}, got {per:?}",
                    Duration::from_millis(u32::MAX.into())
                )
            }),
            key,
        }
    }
}

impl<S> Layer<S> for RateLimitLayer {
    type Service = RateLimit<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimit::new(
            inner,
            self.limit,
            self.window,
            self.store.clone(),
            self.key.clone(),
        )
    }
}
