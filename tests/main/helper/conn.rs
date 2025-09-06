use crate::helper::container::KvContainer;
use redis::{AsyncTypedCommands, Client, aio::MultiplexedConnection};
use std::time::Duration;
use tokio::sync::OnceCell;

static REDIS_CLIENT: OnceCell<Client> = OnceCell::const_new();
pub const DEFAULT_REDIS_PORT: u16 = 16379;

pub async fn default_redis_conn() -> MultiplexedConnection {
    let client = REDIS_CLIENT
        .get_or_init(|| async { new_redis_client(DEFAULT_REDIS_PORT).await.1 })
        .await;
    return get_conn(client).await;
}

pub async fn new_redis_conn(port: u16) -> (KvContainer, MultiplexedConnection) {
    let (container, client) = new_redis_client(port).await;
    let conn = get_conn(&client).await;
    (container, conn)
}

async fn new_redis_client(port: u16) -> (KvContainer, Client) {
    let container = KvContainer::new(port);
    container.start().unwrap();
    let client =
        Client::open(format!("valkey://localhost:{port}")).expect("Failed to create Redis client");
    tokio::time::sleep(Duration::from_millis(100)).await;
    (container, client)
}

pub async fn rm_container(container: KvContainer, mut conn: MultiplexedConnection) {
    container.remove().unwrap();
    loop {
        let res = conn.ping().await;
        if res.is_err() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn get_conn(client: &Client) -> MultiplexedConnection {
    client
        .get_multiplexed_async_connection()
        .await
        .expect("Failed to connect to Redis")
}
