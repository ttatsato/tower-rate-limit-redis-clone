use http::{Request, Response};
use redis::ToRedisArgs;

/// Resolves a Redis key for each incoming request.
/// Requests with the same key are rate limited together.
pub trait KeyResolver: Clone {
    /// The type of the resolved key.
    ///
    /// If the `Vec<Vec<u8>>` returned by [`ToRedisArgs::to_redis_args`] has more than one element in the outer `Vec`,
    /// then only the first one is used.
    ///
    /// Redis will error if the outer `Vec` is empty,
    /// which you don't have to worry about if you use a [provided impl of `ToRedisArgs`](`ToRedisArgs#foreign-impls`).
    /// If you implement your own [`ToRedisArgs`], you should ensure the `Vec` is non-empty, to save a round-trip to Redis.
    type Key: ToRedisArgs + Clone + Send;

    /// The type of the response body when [`KeyResolver::key`] fails.
    /// Must match the response body type of the underlying service.
    type ErrorBody;

    /// Attempts to resolve a key given the request, returning a custom response if unsuccessful.
    fn key<T>(&self, req: &Request<T>) -> Result<Self::Key, Response<Self::ErrorBody>>;
}

#[cfg(feature = "tracing")]
pub(crate) fn record_key<K>(span: &tracing::Span, key: K)
where
    K: ToRedisArgs,
{
    let args = key.to_redis_args();
    if let Some(bytes) = args.into_iter().next() {
        match std::str::from_utf8(&bytes) {
            Ok(s) => span.record("key", s),
            Err(_) => span.record("key", &bytes[..]),
        };
    } else {
        span.record("key", &[][..]);
    }
}
