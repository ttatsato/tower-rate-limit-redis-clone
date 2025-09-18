use axum::body::Body;
use http::{Request, Response, StatusCode};
use nanoid::nanoid;
use tower_rate_limit_redis::KeyExtractor;

#[derive(Clone)]
pub struct UniqueKeyExtractor {
    pub key: String,
}

impl UniqueKeyExtractor {
    pub fn new() -> Self {
        Self { key: nanoid!() }
    }
}

impl KeyExtractor for UniqueKeyExtractor {
    type Key = String;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct NonUtf8KeyExtractor {
    pub key: Vec<u8>,
}

impl NonUtf8KeyExtractor {
    pub fn new() -> Self {
        Self {
            key: vec![0xff, 0xfe, 0xfd, 0],
        }
    }
}

impl KeyExtractor for NonUtf8KeyExtractor {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct FailingKeyExtractor {}

impl KeyExtractor for FailingKeyExtractor {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        let mut res = Response::new(Body::from(()));
        *res.status_mut() = StatusCode::IM_A_TEAPOT;
        Err(res)
    }
}

#[derive(Clone)]
pub struct EmptyKeyExtractor {}

impl KeyExtractor for EmptyKeyExtractor {
    type Key = Vec<u8>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(vec![])
    }
}

#[derive(Clone)]
pub struct MultiKeyExtractor {
    pub key: Vec<String>,
}

impl MultiKeyExtractor {
    pub fn new() -> Self {
        Self {
            key: vec![nanoid!(), nanoid!()],
        }
    }
}

impl KeyExtractor for MultiKeyExtractor {
    type Key = Vec<String>;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
        Ok(self.key.clone())
    }
}

#[derive(Clone)]
pub struct FallibleKeyExtractor {
    key: Option<String>,
}

impl FallibleKeyExtractor {
    pub fn new(should_fail: bool) -> Self {
        Self {
            key: if should_fail { None } else { Some(nanoid!()) },
        }
    }
}

impl KeyExtractor for FallibleKeyExtractor {
    type Key = String;
    type ErrorBody = Body;

    fn extract<T>(&self, _req: &Request<T>) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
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
    pub struct TracingKeyExtractor {
        key: String,
    }

    impl TracingKeyExtractor {
        pub fn new() -> Self {
            Self { key: nanoid!() }
        }
    }

    impl KeyExtractor for TracingKeyExtractor {
        type Key = String;
        type ErrorBody = Body;

        fn extract<T>(
            &self,
            _req: &Request<T>,
        ) -> Result<Self::Key, http::Response<Self::ErrorBody>> {
            event!(EVENT_PARSING.1, "{}", EVENT_PARSING.0);
            Ok(self.key.clone())
        }
    }
}
