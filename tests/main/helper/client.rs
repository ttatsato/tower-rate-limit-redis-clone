use futures::future;
use http::StatusCode;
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

    // Send n requests where n = passed + blocked,
    // then assert that {passed} number of requests passed, likewise for blocked
    pub async fn assert_allowed_blocked(&self, passed: u16, blocked: u16) {
        let futures = (0..passed + blocked).map(|_| {
            let client = self.clone();
            async move { client.get().await }
        });
        let resps = future::join_all(futures).await;

        let mut actual_passed = 0;
        let mut actual_blocked = 0;

        for resp in resps {
            match resp.status() {
                StatusCode::NO_CONTENT => actual_passed += 1,
                StatusCode::TOO_MANY_REQUESTS => actual_blocked += 1,
                _ => panic!("Unexpected status code: {}", resp.status()),
            }
        }
        assert_eq!((passed, blocked), (actual_passed, actual_blocked));
    }

    // Send n requests and assert they all returned status
    pub async fn assert_n_status(&self, n: u16, status: StatusCode) {
        let futures = (0..n).map(|_| {
            let client = self.clone();
            async move { client.get().await }
        });
        let resps = future::join_all(futures).await;

        for resp in resps {
            assert_eq!(resp.status(), status);
        }
    }

    pub async fn get_allowed(&self) -> Response {
        let resp = self.get().await;
        assert_eq!(resp.status(), StatusCode::NO_CONTENT);
        resp
    }

    pub async fn get_blocked(&self) -> Response {
        let resp = self.get().await;
        assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        resp
    }

    async fn get(&self) -> Response {
        self.client
            .get(format!("http://localhost:{}", self.port))
            .send()
            .await
            .expect("Failed to execute request")
    }
}
