use crate::{KeyResolver, config::Config, future::ResponseFuture};
use futures::FutureExt;
use http::{Request, Response};
use redis::Script;
#[cfg(feature = "smol")]
use smol_timeout::TimeoutExt;
use std::{
    sync::LazyLock,
    task::{Context, Poll},
};
#[cfg(feature = "tokio")]
use tokio::time::timeout;
use tower::Service;
#[cfg(feature = "tracing")]
use tracing::{field::Empty, info_span};

static RATE_LIMIT_SCRIPT: LazyLock<Script> = LazyLock::new(|| {
    Script::new(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/scripts/rate_limit.lua"
    )))
});

#[derive(Debug, Clone)]
pub struct RateLimit<S, K>
where
    K: KeyResolver,
{
    inner: S,
    config: Config<K>,
}

impl<S, K> RateLimit<S, K>
where
    K: KeyResolver,
{
    pub(crate) fn new(inner: S, config: Config<K>) -> Self {
        RateLimit { inner, config }
    }
}

impl<S, K, ReqBody, ResBody> Service<Request<ReqBody>> for RateLimit<S, K>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>>,
    K: KeyResolver<ErrorBody = ResBody>,
    for<'a> K::Key: 'a,
    ResBody: Default,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = ResponseFuture<S::Future, K::ErrorBody>;

    #[inline]
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<ReqBody>) -> Self::Future {
        #[cfg(feature = "tracing")]
        let key_span = info_span!("rate limit check", key = Empty);

        let key = {
            #[cfg(feature = "tracing")]
            let _key_span_guard = key_span.enter();
            match self.config.key_resolver.key(&req) {
                Ok(key) => key,
                Err(res) => return ResponseFuture::ready(res),
            }
        };

        #[cfg(feature = "tracing")]
        crate::record_key(&key_span, key.clone());

        let check_future = {
            let mut conn = self.config.conn.clone();
            let key = key.clone();
            let capacity = self.config.capacity;
            let emission_interval = self.config.emission_interval;

            let fut = async move {
                RATE_LIMIT_SCRIPT
                    .key(key)
                    .arg(capacity)
                    .arg(emission_interval)
                    .invoke_async(&mut conn)
                    .await
            };

            if let Some(duration) = self.config.timeout {
                #[cfg(feature = "tokio")]
                {
                    timeout(duration, fut).map(|res| res.ok()).boxed()
                }

                #[cfg(feature = "smol")]
                fut.timeout(duration).boxed()
            } else {
                fut.map(Some).boxed()
            }
        };

        #[cfg(not(feature = "tracing"))]
        return ResponseFuture::pending(self.inner.call(req), check_future, self.config.fail_open);

        #[cfg(feature = "tracing")]
        ResponseFuture::pending(
            self.inner.call(req),
            check_future,
            self.config.fail_open,
            key_span,
        )
    }
}
