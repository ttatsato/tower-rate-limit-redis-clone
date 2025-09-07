use redis::aio::MultiplexedConnection;
use redis::{RedisResult, Script, ToRedisArgs};
use std::sync::LazyLock;

static RATE_LIMIT_SCRIPT: LazyLock<Script> = LazyLock::new(|| {
    Script::new(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/scripts/rate_limit.lua"
    )))
});

#[derive(Debug, Clone)]
pub(crate) struct Store {
    conn: MultiplexedConnection,
}

// allowed, retry_after
pub(crate) type RateLimitStatus = (bool, u32);

impl Store {
    pub(crate) fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub(crate) async fn check_and_increment<K>(
        &mut self,
        key: K,
        limit: u16,
        window: u32,
    ) -> RedisResult<RateLimitStatus>
    where
        K: ToRedisArgs,
    {
        RATE_LIMIT_SCRIPT
            .key(key)
            .arg(limit)
            .arg(window)
            .invoke_async(&mut self.conn)
            .await
    }
}
