use http::{Response, StatusCode};
use pin_project::pin_project;
use redis::RedisFuture;
use std::{
    pin::Pin,
    task::{Context, Poll},
};

type QueryFuture = RedisFuture<'static, (Option<u16>, Option<u16>)>;
type IncrementFuture = RedisFuture<'static, ()>;

#[pin_project]
pub struct ResponseFuture<F> {
    #[pin]
    inner: F,
    #[pin]
    query_future: QueryFuture,
    #[pin]
    increment_future: Option<IncrementFuture>,
    limit: u16,
    prev_ratio: f64,
}

impl<R> ResponseFuture<R> {
    pub(crate) fn new(
        inner: R,
        query_future: QueryFuture,
        increment_future: IncrementFuture,
        limit: u16,
        prev_ratio: f64,
    ) -> Self {
        ResponseFuture {
            inner,
            query_future,
            increment_future: Some(increment_future),
            limit,
            prev_ratio,
        }
    }
}

impl<F, B, E> Future for ResponseFuture<F>
where
    F: Future<Output = Result<Response<B>, E>>,
    B: Default,
{
    type Output = Result<Response<B>, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut this = self.project();

        if this.increment_future.is_some() {
            match this.query_future.poll(cx) {
                Poll::Ready(Ok((prev, curr))) => {
                    let prev = prev.unwrap_or(0);
                    let curr = curr.unwrap_or(0);
                    let count = (prev as f64 * *this.prev_ratio) as u16 + curr;
                    if count < *this.limit {
                        tokio::spawn(this.increment_future.take().unwrap());
                    } else {
                        let mut res = Response::new(B::default());
                        *res.status_mut() = StatusCode::TOO_MANY_REQUESTS;
                        return Poll::Ready(Ok(res));
                    }
                }
                Poll::Ready(Err(_)) => {
                    let mut res = Response::new(B::default());
                    *res.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                    return Poll::Ready(Ok(res));
                }
                Poll::Pending => return Poll::Pending,
            }
        }

        this.inner.poll(cx)
    }
}
