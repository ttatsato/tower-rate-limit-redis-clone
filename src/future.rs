use crate::store::RateLimitStatus;
use http::{Response, StatusCode, header::RETRY_AFTER};
use pin_project::pin_project;
use redis::{ErrorKind, RedisError, RedisFuture};
use std::{
    pin::Pin,
    task::{Context, Poll, ready},
};

const HEADER_REMAINING: &str = "x-ratelimit-remaining";

type CheckFuture = RedisFuture<'static, RateLimitStatus>;

#[pin_project(project = ResponseFutureProj)]
pub enum ResponseFuture<F, ErrorBody> {
    Pending {
        #[pin]
        inner: F,
        #[pin]
        check_future: CheckFuture,
        check_result: Option<RateLimitStatus>,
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
            check_result: None,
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
                check_result,
                fail_open,
            } => {
                if check_result.is_none() {
                    match ready!(check_future.poll(cx)) {
                        Ok(res) => {
                            *check_result = Some(res);
                        }
                        Err(e) => {
                            if *fail_open && should_fail_open(&e) {
                                *check_result = Some((true, 0))
                            } else {
                                return Poll::Ready(Ok(respond(StatusCode::INTERNAL_SERVER_ERROR)));
                            }
                        }
                    }
                }

                let (allowed, rora) =
                    check_result.expect("check_result is None after check_future completed");
                if allowed {
                    let mut resp = ready!(inner.poll(cx))?;
                    resp.headers_mut().insert(HEADER_REMAINING, rora.into());
                    Poll::Ready(Ok(resp))
                } else {
                    let mut resp = respond(StatusCode::TOO_MANY_REQUESTS);
                    resp.headers_mut().insert(RETRY_AFTER, rora.into());
                    Poll::Ready(Ok(resp))
                }
            }
        }
    }
}

fn respond<B>(status_code: StatusCode) -> Response<B>
where
    B: Default,
{
    let mut res = Response::new(B::default());
    *res.status_mut() = status_code;
    res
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
