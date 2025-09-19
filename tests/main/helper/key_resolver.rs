use axum::body::Body;
use http::{Request, Response, StatusCode};
use nanoid::nanoid;
use redis::{RedisWrite, ToRedisArgs};
use tower_rate_limit_redis::KeyResolver;

#[derive(Clone)]
pub struct UniqueKeyResolver {
    pub key: String,
}

impl UniqueKeyResolver {
    pub fn new() -> Self {
        Self { key: nanoid!() }
    }
}

impl KeyResolver for UniqueKeyResolver {
    type Key = String;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct NonUtf8KeyResolver {
    pub key: Vec<u8>,
}

impl NonUtf8KeyResolver {
    pub fn new() -> Self {
        Self {
            key: vec![0xff, 0xfe, 0xfd, 0],
        }
    }
}

impl KeyResolver for NonUtf8KeyResolver {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct FailingKeyResolver {}

impl KeyResolver for FailingKeyResolver {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        let mut res = Response::new(Body::from(()));
        *res.status_mut() = StatusCode::IM_A_TEAPOT;
        Err(res)
    }
}

#[derive(Clone)]
pub struct EmptyKeyResolver {}

impl KeyResolver for EmptyKeyResolver {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(vec![]) // .to_redis_args() -> [[]]
    }
}

#[derive(Clone)]
pub struct EmptyRedisArgs {}

impl ToRedisArgs for EmptyRedisArgs {
    fn write_redis_args<W>(&self, _out: &mut W)
    where
        W: ?Sized + RedisWrite,
    {
    }
}

#[derive(Clone)]
pub struct NoKeyResolver {}

impl KeyResolver for NoKeyResolver {
    type Key = EmptyRedisArgs;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(EmptyRedisArgs {}) // .to_redis_args() -> []
    }
}

#[derive(Clone)]
pub struct MultiKeyResolver {
    pub key: Vec<String>,
}

impl MultiKeyResolver {
    pub fn new() -> Self {
        Self {
            key: vec![nanoid!(), nanoid!()],
        }
    }
}

impl KeyResolver for MultiKeyResolver {
    type Key = Vec<String>;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct FallibleKeyResolver {
    key: Option<String>,
}

impl FallibleKeyResolver {
    pub fn new(should_fail: bool) -> Self {
        Self {
            key: if should_fail { None } else { Some(nanoid!()) },
        }
    }
}

impl KeyResolver for FallibleKeyResolver {
    type Key = String;
    type ErrorBody = Body;

    fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        self.key.clone().ok_or_else(|| {
            let mut res = Response::new(Body::from(()));
            *res.status_mut() = StatusCode::IM_A_TEAPOT;
            res
        })
    }
}

#[cfg(feature = "tracing")]
pub mod tracing {
    use super::*;
    use crate::helper::tracing::EVENT_PARSING;
    use ::tracing::event;

    #[derive(Clone)]
    pub struct TracingKeyResolver {
        key: String,
    }

    impl TracingKeyResolver {
        pub fn new() -> Self {
            Self { key: nanoid!() }
        }
    }

    impl KeyResolver for TracingKeyResolver {
        type Key = String;
        type ErrorBody = Body;

        fn key<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
            event!(EVENT_PARSING.1, "{}", EVENT_PARSING.0);
            Ok(self.key.clone())
        }
    }
}
