use futures::future::BoxFuture;
use http::{Response, StatusCode, header::RETRY_AFTER};
use pin_project::pin_project;
use redis::{ErrorKind, RedisError, RedisResult};
use std::{
    pin::Pin,
    task::{Context, Poll, ready},
};
#[cfg(feature = "tokio")]
use tokio::time::error::Elapsed;
#[cfg(feature = "tracing")]
use tracing::{Span, error, info};

type RateLimitStatus = (bool, u32); // allowed, retry_after
type TimeoutFuture = BoxFuture<'static, Result<RedisResult<RateLimitStatus>, Elapsed>>;

#[pin_project(project = ResponseFutureProj)]
pub enum ResponseFuture<F, ErrorBody> {
    Pending {
        #[pin]
        inner: F,
        #[pin]
        timeout_future: TimeoutFuture,
        check_result: Option<RateLimitStatus>,
        fail_open: bool,
        #[cfg(feature = "tracing")]
        key_span: Span,
    },
    Ready(Option<Response<ErrorBody>>),
}

impl<F, ErrorBody> ResponseFuture<F, ErrorBody> {
    pub(crate) fn ready(inner: Response<ErrorBody>) -> Self {
        Self::Ready(Some(inner))
    }

    pub(crate) fn pending(
        inner: F,
        timeout_future: TimeoutFuture,
        fail_open: bool,
        #[cfg(feature = "tracing")] key_span: Span,
    ) -> Self {
        Self::Pending {
            inner,
            timeout_future,
            check_result: None,
            fail_open,
            #[cfg(feature = "tracing")]
            key_span,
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
                timeout_future,
                check_result,
                fail_open,
                #[cfg(feature = "tracing")]
                key_span,
            } => {
                if check_result.is_none() {
                    match ready!(timeout_future.poll(cx)) {
                        Ok(Ok(res)) => {
                            *check_result = Some(res);
                        }
                        other => {
                            if match other {
                                Ok(Err(e)) => {
                                    #[cfg(feature = "tracing")]
                                    key_span.in_scope(
                                        || error!(error = %e, "failed to check rate limit status"),
                                    );
                                    *fail_open && should_fail_open(&e)
                                }
                                Err(_) => {
                                    #[cfg(feature = "tracing")]
                                    key_span.in_scope(|| error!("timed out"));
                                    *fail_open
                                }
                                _ => unreachable!(),
                            } {
                                #[cfg(feature = "tracing")]
                                key_span.in_scope(|| info!("failing open"));
                                *check_result = Some((true, 0))
                            } else {
                                return Poll::Ready(Ok(respond(StatusCode::INTERNAL_SERVER_ERROR)));
                            }
                        }
                    }
                }

                let (allowed, retry_after) =
                    check_result.expect("check_result is None after timeout_future completed");
                if allowed {
                    inner.poll(cx)
                } else {
                    #[cfg(feature = "tracing")]
                    key_span.in_scope(|| info!(retry_after, "rate limit exceeded"));
                    let mut resp = respond(StatusCode::TOO_MANY_REQUESTS);
                    resp.headers_mut().insert(RETRY_AFTER, retry_after.into());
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
