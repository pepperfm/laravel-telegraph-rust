use laravel_telegraph::{AttachmentLimits, ChatId, Telegraph};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/attachments")
        .join(name)
}

#[test]
fn actual_image_dimensions_and_configurable_limits() {
    let limits = AttachmentLimits::default();
    let photo = fixture("photo.png");
    let thumbnail = fixture("thumbnail.jpg");
    assert!(limits.photo(&photo).is_ok());
    assert!(limits.thumbnail(&thumbnail).is_ok());
    assert!(limits.photo(fixture("narrow.png")).is_err());
    assert!(limits.photo(fixture("oversized.png")).is_err());
    assert!(limits.thumbnail(fixture("thumbnail-large.jpg")).is_err());
    assert!(limits.thumbnail(&photo).is_err());
    assert!(
        limits
            .photo(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .is_err()
    );
    assert!(limits.photo(fixture("missing.png")).is_err());
    assert!(limits.document(fixture("missing.pdf")).is_err());

    let mut custom = limits.clone();
    custom.thumbnail_max_bytes = 4;
    custom.document_max_bytes = 4;
    custom.photo_max_bytes = 4;
    assert!(custom.thumbnail(&thumbnail).is_err());
    assert!(custom.photo(&photo).is_err());
    assert!(custom.document(&photo).is_err());
    assert!(limits.document(&photo).is_ok());

    let mut custom = limits;
    custom.thumbnail_extensions.push("PNG".into());
    custom.photo_max_ratio = 21;
    custom.photo_max_dimension_sum = 10_001;
    assert!(custom.thumbnail(&photo).is_ok());
    assert!(custom.photo(fixture("narrow.png")).is_ok());
    assert!(custom.photo(fixture("oversized.png")).is_ok());
}

#[tokio::test]
async fn chat_local_upload_checks_use_configured_policy_before_http() {
    use teloxide_core::Bot;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path_regex},
    };
    let server = MockServer::start().await;
    let bot = Telegraph::from_bot(Bot::new("123:FIXTURE").set_api_url(server.uri().parse().unwrap()));
    let limits = AttachmentLimits {
        photo_max_bytes: 4,
        ..AttachmentLimits::default()
    };
    let restricted = bot.clone().with_attachment_limits(limits);
    assert!(restricted.chat(ChatId(123)).photo_file(fixture("photo.png")).is_err());
    assert!(bot.chat(ChatId(123)).photo_file(fixture("narrow.png")).is_err());
    assert!(server.received_requests().await.unwrap().is_empty());

    let bytes = std::fs::read(fixture("photo.png")).unwrap();
    Mock::given(method("POST")).and(path_regex("(?i)/bot123:FIXTURE/sendphoto$"))
        .and(move |request: &wiremock::Request| {
            request.body.windows(bytes.len()).any(|part| part == bytes.as_slice())
                && String::from_utf8_lossy(&request.body).contains("filename=\"photo.png\"")
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "ok":true,"result":{"message_id":42,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"Test"}}
        })))
        .expect(1).mount(&server).await;
    bot.chat(ChatId(123))
        .photo_file(fixture("photo.png"))
        .unwrap()
        .send()
        .await
        .unwrap();
}
