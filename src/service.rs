use crate::{KeyExtractor, future::ResponseFuture};
use http::{Request, Response};
use redis::{Script, aio::MultiplexedConnection};
use std::{
    sync::LazyLock,
    task::{Context, Poll},
};
use tower::Service;

static RATE_LIMIT_SCRIPT: LazyLock<Script> = LazyLock::new(|| {
    Script::new(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/scripts/rate_limit.lua"
    )))
});

#[derive(Debug, Clone)]
pub struct RateLimit<S, K>
where
    K: KeyExtractor,
{
    inner: S,
    limit: u16,
    window: u32,
    conn: MultiplexedConnection,
    key_extractor: K,
    fail_open: bool,
}

impl<S, K> RateLimit<S, K>
where
    K: KeyExtractor,
{
    pub(crate) fn new(
        inner: S,
        limit: u16,
        window: u32,
        conn: MultiplexedConnection,
        key_extractor: K,
        fail_open: bool,
    ) -> Self {
        RateLimit {
            inner,
            limit,
            window,
            conn,
            key_extractor,
            fail_open,
        }
    }
}

impl<S, K, ReqBody, ResBody> Service<Request<ReqBody>> for RateLimit<S, K>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>>,
    K: KeyExtractor<ErrorBody = ResBody>,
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
        let key = match self.key_extractor.extract(&req) {
            Ok(key) => key,
            Err(res) => return ResponseFuture::ready(res),
        };

        let check_future = {
            let mut conn = self.conn.clone();
            let key = key.clone();
            let limit = self.limit;
            let window = self.window;
            Box::pin(async move {
                RATE_LIMIT_SCRIPT
                    .key(key)
                    .arg(limit)
                    .arg(window)
                    .invoke_async(&mut conn)
                    .await
            })
        };
        ResponseFuture::pending(self.inner.call(req), check_future, self.fail_open)
    }
}
