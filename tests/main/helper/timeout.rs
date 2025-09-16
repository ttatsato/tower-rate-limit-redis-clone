use redis::aio::MultiplexedConnection;
use std::time::Duration;

pub const TIMEOUT: Duration = Duration::from_secs(2);

pub fn redis_sleep(mut conn: MultiplexedConnection, t: u64) {
    tokio::spawn(async move {
        let _: () = redis::cmd("DEBUG")
            .arg("SLEEP")
            .arg(t)
            .query_async(&mut conn)
            .await
            .expect("Failed to make redis sleep");
    });
}
