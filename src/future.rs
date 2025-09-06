use http::{Response, StatusCode};
use pin_project::pin_project;
use redis::{ErrorKind, RedisError, RedisFuture};
use std::{
    pin::Pin,
    task::{Context, Poll},
};

type CheckFuture = RedisFuture<'static, bool>;

#[pin_project(project = ResponseFutureProj)]
pub enum ResponseFuture<F, ErrorBody> {
    Pending {
        #[pin]
        inner: F,
        #[pin]
        check_future: CheckFuture,
        fail_open: bool,
    },
    Ready(Option<Response<ErrorBody>>),
}

impl<F, ErrorBody> ResponseFuture<F, ErrorBody> {
    pub(crate) fn ready(inner: Response<ErrorBody>) -> Self {
        Self::Ready(Some(inner))
    }

    pub(crate) fn pending(inner: F, check_future: CheckFuture, fail_open: bool) -> Self {
        Self::Pending {
            inner,
            check_future,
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
            ResponseFutureProj::Ready(inner) => Poll::Ready(Ok(inner
                .take()
                .expect("Completed future should not be polled again"))),
            ResponseFutureProj::Pending {
                inner,
                check_future,
                fail_open,
            } => match check_future.poll(cx) {
                Poll::Ready(Ok(allowed)) => {
                    if allowed {
                        inner.poll(cx)
                    } else {
                        let mut res = Response::new(B::default());
                        *res.status_mut() = StatusCode::TOO_MANY_REQUESTS;
                        Poll::Ready(Ok(res))
                    }
                }
                Poll::Ready(Err(e)) => {
                    if *fail_open && should_fail_open(&e) {
                        inner.poll(cx)
                    } else {
                        let mut res = Response::new(B::default());
                        *res.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                        Poll::Ready(Ok(res))
                    }
                }
                Poll::Pending => Poll::Pending,
            },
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
