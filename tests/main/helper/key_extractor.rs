use axum::body::Body;
use http::Request;
use nanoid::nanoid;
use tower_rate_limit_redis::KeyExtractor;

#[derive(Clone)]
pub struct UniqueKeyExtractor {
    key: String,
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
