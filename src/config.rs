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
    pub capacity: u16,
    pub emission_interval: u32,
    pub fail_open: bool,
    pub timeout: Option<Duration>,
}
