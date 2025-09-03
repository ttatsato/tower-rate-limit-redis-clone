use http::{Response, StatusCode};
use pin_project::pin_project;
use redis::{ErrorKind, RedisError, RedisFuture};
use std::{
    pin::Pin,
    task::{Context, Poll},
};

type QueryFuture = RedisFuture<'static, (Option<u16>, Option<u16>)>;
type IncrementFuture = RedisFuture<'static, ()>;

#[pin_project(project = ResponseFutureProj)]
pub enum ResponseFuture<F, ErrorBody> {
    Pending {
        #[pin]
        inner: F,
        #[pin]
        query_future: QueryFuture,
        #[pin]
        increment_future: Option<IncrementFuture>,
        limit: u16,
        prev_ratio: f64,
        fail_open: bool,
    },
    Ready(Option<Response<ErrorBody>>),
}

impl<F, ErrorBody> ResponseFuture<F, ErrorBody> {
    pub(crate) fn ready(inner: Response<ErrorBody>) -> Self {
        Self::Ready(Some(inner))
    }

    pub(crate) fn pending(
        inner: F,
        query_future: QueryFuture,
        increment_future: IncrementFuture,
        limit: u16,
        prev_ratio: f64,
        fail_open: bool,
    ) -> Self {
        Self::Pending {
            inner,
            query_future,
            increment_future: Some(increment_future),
            limit,
            prev_ratio,
            fail_open,
        }
    }
}

impl<F, B, E> Future for ResponseFuture<F, B>
where
    F: Future<Output = Result<Response<B>, E>>,
    B: Default,
{
    type Output = Result<Response<B>, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();

        match this {
            ResponseFutureProj::Ready(inner) => Poll::Ready(Ok(inner.take().unwrap())),
            ResponseFutureProj::Pending {
                inner,
                query_future,
                mut increment_future,
                limit,
                prev_ratio,
                fail_open,
            } => {
                if increment_future.is_some() {
                    match query_future.poll(cx) {
                        Poll::Ready(Ok((prev, curr))) => {
                            let prev = prev.unwrap_or(0);
                            let curr = curr.unwrap_or(0);
                            let count = (prev as f64 * *prev_ratio) as u16 + curr;
                            if count < *limit {
                                tokio::spawn(increment_future.take().unwrap());
                            } else {
                                let mut res = Response::new(B::default());
                                *res.status_mut() = StatusCode::TOO_MANY_REQUESTS;
                                return Poll::Ready(Ok(res));
                            }
                        }
                        Poll::Ready(Err(e)) => {
                            if *fail_open && should_fail_open(&e) {
                                tokio::spawn(increment_future.take().unwrap());
                            } else {
                                let mut res = Response::new(B::default());
                                *res.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                                return Poll::Ready(Ok(res));
                            }
                        }
                        Poll::Pending => return Poll::Pending,
                    }
                }

                inner.poll(cx)
            }
        }
    }
}

fn should_fail_open(err: &RedisError) -> bool {
    matches!(
        err.kind(),
        ErrorKind::IoError
            | ErrorKind::ClusterDown
            | ErrorKind::MasterDown
            | ErrorKind::BusyLoadingError
            | ErrorKind::ClusterConnectionNotFound
            | ErrorKind::NoValidReplicasFoundBySentinel
            | ErrorKind::MasterNameNotFoundBySentinel
            | ErrorKind::EmptySentinelList
            | ErrorKind::TryAgain
            | ErrorKind::Ask
            | ErrorKind::Moved
            | ErrorKind::ResponseError
            | ErrorKind::ParseError
    )
}
