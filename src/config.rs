use crate::KeyResolver;
use redis::aio::MultiplexedConnection;
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) struct Config<K>
where
    K: KeyResolver,
{
    pub conn: MultiplexedConnection,
    pub key_resolver: K,
    pub limit: u16,
    pub window: u32,
    pub fail_open: bool,
    pub timeout: Option<Duration>,
}
