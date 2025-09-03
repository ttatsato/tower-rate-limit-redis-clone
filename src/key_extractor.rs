use http::{Request, Response};
use redis::ToRedisArgs;

pub trait KeyExtractor: Clone {
    type Key: ToRedisArgs + Clone + Send;
    type ErrorBody;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, Response<Self::ErrorBody>>;
}
