use redis::aio::MultiplexedConnection;
use redis::{RedisResult, Script, ToRedisArgs};
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub(crate) struct Store {
    conn: MultiplexedConnection,
}

impl Store {
    pub(crate) fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub(crate) async fn check_and_increment<K>(
        &mut self,
        key: K,
        limit: u16,
        window: u32,
    ) -> RedisResult<bool>
    where
        K: ToRedisArgs,
    {
        let script = Script::new(
            r#"
            local now = redis.call("TIME")
            local now_ms = now[1] * 1000 + math.floor(now[2] / 1000)
            local limit = tonumber(ARGV[1])
            local window = tonumber(ARGV[2])
            local key = KEYS[1]

            local curr_window = math.floor(now_ms / window) * window
            local prev_window = curr_window - window
            local prev_ratio = 1 - (now_ms - curr_window) / window

            local prev = redis.call("HGET", key, tostring(prev_window))
            local curr = redis.call("HGET", key, tostring(curr_window))
            prev = tonumber(prev) or 0
            curr = tonumber(curr) or 0

            local count = prev * prev_ratio + curr

            if count < limit then
                redis.call("HINCRBY", key, curr_window, 1)
                redis.call("HPEXPIREAT", key, curr_window + 2 * window, "NX", "FIELDS", 1, curr_window)
                return 1
            else
                return 0
            end
            "#,
        );
        script
            .key(key)
            .arg(limit)
            .arg(window)
            .invoke_async(&mut self.conn)
            .await
    }
}
