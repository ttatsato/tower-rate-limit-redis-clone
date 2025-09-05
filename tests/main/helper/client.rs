use reqwest::{Client, Response};

#[derive(Clone)]
pub struct TestClient {
    port: u16,
    client: Client,
}

impl TestClient {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            client: Client::default(),
        }
    }

    pub async fn get(&self) -> Response {
        self.client
            .get(format!("http://localhost:{}", self.port))
            .send()
            .await
            .expect("Failed to execute request")
    }
}
