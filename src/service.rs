use crate::{KeyExtractor, future::ResponseFuture, store::Store};
use http::{Request, Response};
use std::{
    task::{Context, Poll},
    time::{SystemTime, UNIX_EPOCH},
};
use tower::Service;

#[derive(Debug, Clone)]
pub struct RateLimit<S, K>
where
    K: KeyExtractor,
{
    inner: S,
    limit: u16,
    window: u32,
    store: Store,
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
        store: Store,
        key_extractor: K,
        fail_open: bool,
    ) -> Self {
        RateLimit {
            inner,
            limit,
            window,
            store,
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

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("now is earlier than UNIX_EPOCH??")
            .as_millis();
        let window = self.window as u128;
        let curr_window = (now / window) * window;
        let prev_window = (now / window - 1) * window;
        let prev_ratio = 1.0 - (now - curr_window) as f64 / self.window as f64;
        let query_future = {
            let mut store = self.store.clone();
            let key = key.clone();
            Box::pin(async move { store.query(key, prev_window, curr_window).await })
        };
        let increment_future = {
            let mut store = self.store.clone();
            let window = self.window;
            let key = key.clone();
            Box::pin(async move { store.increment(key, curr_window, window).await })
        };
        ResponseFuture::pending(
            self.inner.call(req),
            query_future,
            increment_future,
            self.limit,
            prev_ratio,
            self.fail_open,
        )
    }
}
