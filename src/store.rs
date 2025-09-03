use redis::aio::MultiplexedConnection;
use redis::{RedisResult, ToRedisArgs};
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub(crate) struct Store {
    conn: MultiplexedConnection,
}

impl Store {
    pub(crate) fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub(crate) async fn query<K>(
        &mut self,
        key: K,
        prev: u128,
        curr: u128,
    ) -> RedisResult<(Option<u16>, Option<u16>)>
    where
        K: ToRedisArgs,
    {
        redis::cmd("HMGET")
            .arg(&key)
            .arg(&[prev, curr])
            .query_async(&mut self.conn)
            .await
    }

    pub(crate) async fn increment<K>(
        &mut self,
        key: K,
        curr_window: u128,
        window_size: u32,
    ) -> RedisResult<()>
    where
        K: ToRedisArgs,
    {
        redis::pipe()
            .cmd("HINCRBY")
            .arg(&key)
            .arg(curr_window)
            .arg(1)
            .cmd("HPEXPIREAT")
            .arg(&key)
            .arg(curr_window + 2 * window_size as u128)
            .arg("NX")
            .arg("FIELDS")
            .arg(1)
            .arg(curr_window)
            .exec_async(&mut self.conn)
            .await
    }
}
