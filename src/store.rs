use redis::RedisResult;
use redis::aio::MultiplexedConnection;

#[derive(Debug, Clone)]
pub(crate) struct Store {
    conn: MultiplexedConnection,
}

impl Store {
    pub(crate) fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub(crate) async fn query(
        &mut self,
        key: String,
        prev: u128,
        curr: u128,
    ) -> RedisResult<(Option<u16>, Option<u16>)> {
        redis::cmd("HMGET")
            .arg(&key)
            .arg(&[prev, curr])
            .query_async(&mut self.conn)
            .await
    }

    pub(crate) async fn increment(
        &mut self,
        key: String,
        curr_window: u128,
        window_size: u32,
    ) -> RedisResult<()> {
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
