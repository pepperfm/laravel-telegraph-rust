use laravel_telegraph::{OperationError, Telegraph};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

pub fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(
        Telegraph::new("123:FIXTURE")
            .sdk()
            .clone()
            .set_api_url(server.uri().parse().unwrap()),
    )
}
pub async fn expect(server: &MockServer, endpoint: &str, body: Value, result: Value) {
    Mock::given(method("POST"))
        .and(path_regex(format!("(?i)/bot123:FIXTURE/{endpoint}$")))
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result})))
        .expect(1)
        .mount(server)
        .await;
}
pub fn invalid<T>(result: Result<T, OperationError>) -> bool {
    matches!(result, Err(OperationError::Invalid(_)))
}
