use http::{Request, Response};
use redis::ToRedisArgs;

pub trait KeyExtractor: Clone {
    type Key: ToRedisArgs + Clone + Send;
    type ErrorBody;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, Response<Self::ErrorBody>>;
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
