use crate::{KeyExtractor, service::RateLimit};
use buildstructor::buildstructor;
use redis::aio::MultiplexedConnection;
use std::time::Duration;
use tower::Layer;

#[derive(Debug, Clone)]
pub struct RateLimitLayer<K>
where
    K: KeyExtractor,
{
    conn: MultiplexedConnection,
    limit: u16,
    window: u32,
    key_extractor: K,
    fail_open: bool,
    timeout: Option<Duration>,
}

#[buildstructor]
impl<K> RateLimitLayer<K>
where
    K: KeyExtractor,
{
    #[builder(visibility = "pub")]
    fn new(
        conn: MultiplexedConnection,
        limit: u16,
        per: Duration,
        key_extractor: K,
        fail_open: Option<bool>,
        timeout: Option<Duration>,
    ) -> Self {
        assert!(limit > 0, "limit cannot be 0");
        let window = per.as_millis();
        assert!(
            window >= 1,
            "window cannot be shorter than 1 millisecond. Got {per:?}",
        );

        Self {
            conn,
            limit,
            window: window.try_into().unwrap_or_else(|_| {
                panic!(
                    "per duration is too long. Max allowed is {:?}, got {per:?}",
                    Duration::from_millis(u32::MAX.into())
                )
            }),
            key_extractor,
            fail_open: fail_open.unwrap_or(true),
            timeout,
        }
    }
}

impl<S, K> Layer<S> for RateLimitLayer<K>
where
    K: KeyExtractor,
{
    type Service = RateLimit<S, K>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimit::new(
            inner,
            self.limit,
            self.window,
            self.conn.clone(),
            self.key_extractor.clone(),
            self.fail_open,
            self.timeout,
        )
    }
}
