use crate::{KeyResolver, config::Config, service::RateLimit};
use redis::aio::MultiplexedConnection;
use std::time::Duration;
use tower::Layer;

/// Enforces the number of requests the underlying service can handle over a period of time.
///
/// Construct using [`RateLimitLayerBuilder::build`], with the builder obtained from [`RateLimitLayer::builder`].
#[derive(Debug, Clone)]
pub struct RateLimitLayer<K>
where
    K: KeyResolver,
{
    config: Config<K>,
}

impl<S, K> Layer<S> for RateLimitLayer<K>
where
    K: KeyResolver,
{
    type Service = RateLimit<S, K>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimit::new(inner, self.config.clone())
    }
}

impl<K> RateLimitLayer<K>
where
    K: KeyResolver,
{
    /// Returns a new builder for configuring the layer.
    pub fn builder() -> RateLimitLayerBuilder<K, false, false, false, false> {
        RateLimitLayerBuilder {
            conn: None,
            key_resolver: None,
            limit: None,
            window: None,
            fail_open: false,
            timeout: None,
        }
    }
}

/// Builder for [`RateLimitLayer`].
///
/// Uses const generics to enforce these required fields are set at compile time:
/// - `conn`
/// - `key_resolver`
/// - `limit`
/// - `per`
///
/// Each method consumes `self` and returns a new builder.
/// Clone the builder first if you need to branch configurations.
#[derive(Debug, Clone)]
pub struct RateLimitLayerBuilder<
    K,
    const CONN: bool,
    const KEY_RESOLVER: bool,
    const LIMIT: bool,
    const PER: bool,
> where
    K: KeyResolver,
{
    conn: Option<MultiplexedConnection>,
    key_resolver: Option<K>,
    limit: Option<u16>,
    window: Option<u32>,
    fail_open: bool,
    timeout: Option<Duration>,
}

impl<K, const CONN: bool, const KEY_RESOLVER: bool, const LIMIT: bool, const PER: bool>
    RateLimitLayerBuilder<K, CONN, KEY_RESOLVER, LIMIT, PER>
where
    K: KeyResolver,
{
    /// Sets the Redis connection.
    pub fn conn(
        self,
        conn: MultiplexedConnection,
    ) -> RateLimitLayerBuilder<K, true, KEY_RESOLVER, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: Some(conn),
            key_resolver: self.key_resolver,
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    /// Sets the key resolver.
    pub fn key_resolver(self, key_resolver: K) -> RateLimitLayerBuilder<K, CONN, true, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_resolver: Some(key_resolver),
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    /// Sets the number of requests allowed in the time window.
    ///
    /// Panics if `limit == 0`.
    pub fn limit(self, limit: u16) -> RateLimitLayerBuilder<K, CONN, KEY_RESOLVER, true, PER> {
        assert!(limit > 0, "limit cannot be 0");
        RateLimitLayerBuilder {
            conn: self.conn,
            key_resolver: self.key_resolver,
            limit: Some(limit),
            window: self.window,
            fail_open: self.fail_open,
            timeout: self.timeout,
        }
    }

    /// Sets the duration of the rate-limit window.
    ///
    /// Panics if less than 1ms or greater than `u32::MAX` milliseconds.
    pub fn per(self, per: Duration) -> RateLimitLayerBuilder<K, CONN, KEY_RESOLVER, LIMIT, true> {
        let window = per.as_millis();
        assert!(
            window >= 1,
            "window cannot be shorter than 1 millisecond. Got {per:?}",
        );
        RateLimitLayerBuilder {
            conn: self.conn,
            key_resolver: self.key_resolver,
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

    /// Sets whether to allow requests if Redis is unavailable.
    ///
    /// Defaults to `false`.
    pub fn fail_open(
        self,
        fail_open: bool,
    ) -> RateLimitLayerBuilder<K, CONN, KEY_RESOLVER, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_resolver: self.key_resolver,
            limit: self.limit,
            window: self.window,
            fail_open,
            timeout: self.timeout,
        }
    }

    /// Sets a timeout to Redis operations.
    ///
    /// Defaults to no timeout.
    pub fn timeout(
        self,
        timeout: Duration,
    ) -> RateLimitLayerBuilder<K, CONN, KEY_RESOLVER, LIMIT, PER> {
        RateLimitLayerBuilder {
            conn: self.conn,
            key_resolver: self.key_resolver,
            limit: self.limit,
            window: self.window,
            fail_open: self.fail_open,
            timeout: Some(timeout),
        }
    }
}

impl<K> RateLimitLayerBuilder<K, true, true, true, true>
where
    K: KeyResolver,
{
    /// Builds the layer.
    pub fn build(self) -> RateLimitLayer<K> {
        RateLimitLayer {
            config: unsafe {
                Config {
                    conn: self.conn.unwrap_unchecked(),
                    key_resolver: self.key_resolver.unwrap_unchecked(),
                    limit: self.limit.unwrap_unchecked(),
                    window: self.window.unwrap_unchecked(),
                    fail_open: self.fail_open,
                    timeout: self.timeout,
                }
            },
        }
    }
}
