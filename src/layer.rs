use crate::{KeyExtractor, config::Config, service::RateLimit};
use redis::aio::MultiplexedConnection;
use std::time::Duration;
use tower::Layer;

#[derive(Debug, Clone)]
pub struct RateLimitLayer<K>
where
    K: KeyExtractor,
{
    config: Config<K>,
}

impl<S, K> Layer<S> for RateLimitLayer<K>
where
    K: KeyExtractor,
{
    type Service = RateLimit<S, K>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimit::new(inner, self.config.clone())
    }
}

impl<K> RateLimitLayer<K>
where
    K: KeyExtractor,
{
    pub fn builder() -> RateLimitLayerBuilder<K, false, false, false, false> {
        RateLimitLayerBuilder {
            conn: None,
            key_extractor: None,
            limit: None,
            window: None,
            fail_open: false,
            timeout: None,
        }
    }
}

pub struct RateLimitLayerBuilder<
    K,
    const CONN: bool,
    const KEY_EXTRACTOR: bool,
    const LIMIT: bool,
    const PER: bool,
> where
    K: KeyExtractor,
{
    conn: Option<MultiplexedConnection>,
    key_extractor: Option<K>,
    limit: Option<u16>,
    window: Option<u32>,
    fail_open: bool,
    timeout: Option<Duration>,
}

impl<K, const CONN: bool, const KEY_EXTRACTOR: bool, const LIMIT: bool, const PER: bool>
    RateLimitLayerBuilder<K, CONN, KEY_EXTRACTOR, LIMIT, PER>
where
    K: KeyExtractor,
{
    pub fn conn(
        self,
        conn: MultiplexedConnection,
    ) -> RateLimitLayerBuilder<K, true, KEY_EXTRACTOR, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: Some(conn),
            key_extractor: self.key_extractor,
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    pub fn key_extractor(
        self,
        key_extractor: K,
    ) -> RateLimitLayerBuilder<K, CONN, true, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_extractor: Some(key_extractor),
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    pub fn limit(self, limit: u16) -> RateLimitLayerBuilder<K, CONN, KEY_EXTRACTOR, true, PER> {
        assert!(limit > 0, "limit cannot be 0");
        RateLimitLayerBuilder {
            conn: self.conn,
            key_extractor: self.key_extractor,
            limit: Some(limit),
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    pub fn per(self, per: Duration) -> RateLimitLayerBuilder<K, CONN, KEY_EXTRACTOR, LIMIT, true> {
        let window = per.as_millis();
        assert!(
            window >= 1,
            "window cannot be shorter than 1 millisecond. Got {per:?}",
        );
        RateLimitLayerBuilder {
            conn: self.conn,
            key_extractor: self.key_extractor,
            limit: self.limit,
            window: Some(window.try_into().unwrap_or_else(|_| {
                panic!(
                    "per duration is too long. Max allowed is {:?}, got {per:?}",
                    Duration::from_millis(u32::MAX.into())
                )
            })),
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    pub fn fail_open(
        self,
        fail_open: bool,
    ) -> RateLimitLayerBuilder<K, CONN, KEY_EXTRACTOR, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_extractor: self.key_extractor,
            limit: self.limit,
            window: self.window,
            fail_open,
            timeout: self.timeout,
        }
    }

    pub fn timeout(
        self,
        timeout: Duration,
    ) -> RateLimitLayerBuilder<K, CONN, KEY_EXTRACTOR, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_extractor: self.key_extractor,
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: Some(timeout),
        }
    }
}

impl<K> RateLimitLayerBuilder<K, true, true, true, true>
where
    K: KeyExtractor,
{
    pub fn build(self) -> RateLimitLayer<K> {
        RateLimitLayer {
            config: unsafe {
                Config {
                    conn: self.conn.unwrap_unchecked(),
                    key_extractor: self.key_extractor.unwrap_unchecked(),
                    limit: self.limit.unwrap_unchecked(),
                    window: self.window.unwrap_unchecked(),
                    fail_open: self.fail_open,
                    timeout: self.timeout,
                }
            },
        }
    }
}
