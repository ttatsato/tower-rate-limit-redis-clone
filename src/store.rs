use redis::aio::MultiplexedConnection;
use redis::{RedisResult, Script, ToRedisArgs};
use std::fmt::Debug;

const LUA_SCRIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/scripts/rate_limit.lua"
));

#[derive(Debug, Clone)]
pub(crate) struct Store {
    conn: MultiplexedConnection,
}

// allowed, (remaining if allowed or retry_after otherwise)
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
        let script = Script::new(LUA_SCRIPT);
        script
            .key(key)
            .arg(limit)
            .arg(window)
            .invoke_async(&mut self.conn)
            .await
    }
}
