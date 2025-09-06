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

    // Send n requests where n = passed + blocked + failed,
    // then assert that {passed} number of requests passed, likewise for blocked and failed.
    pub async fn assert_allowed_blocked_failed(&self, passed: u16, blocked: u16, failed: u16) {
        let futures = (0..passed + blocked + failed).map(|_| {
            let client = self.clone();
            async move { client.get().await }
        });
        let resps = future::join_all(futures).await;

        let mut actual_passed = 0;
        let mut actual_blocked = 0;
        let mut actual_failed = 0;

        for resp in resps {
            match resp.status() {
                StatusCode::NO_CONTENT => actual_passed += 1,
                StatusCode::TOO_MANY_REQUESTS => actual_blocked += 1,
                StatusCode::INTERNAL_SERVER_ERROR => actual_failed += 1,
                _ => panic!("Unexpected status code: {}", resp.status()),
            }
        }
        assert_eq!(
            (passed, blocked, failed),
            (actual_passed, actual_blocked, actual_failed)
        );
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
