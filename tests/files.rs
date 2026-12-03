use laravel::{storage, testing::prelude::*};
use laravel_telegraph::{DownloadLimits, FileError, FileId, Telegraph, telegram_types::File};
use serde_json::json;
use std::time::Duration;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path_regex},
};

fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(
        Telegraph::new("123:FIXTURE")
            .sdk()
            .clone()
            .set_api_url(server.uri().parse().unwrap()),
    )
}
fn metadata(path: &str, size: u32) -> File {
    serde_json::from_value(json!({"file_id":"fixture","file_unique_id":"unique","file_path":path,"file_size":size}))
        .unwrap()
}
fn limits(max_bytes: usize) -> DownloadLimits {
    DownloadLimits {
        max_bytes,
        timeout: Duration::from_secs(2),
    }
}
async fn info(server: &MockServer, size: u32) {
    Mock::given(method("POST"))
        .and(path_regex("(?i)/getfile$"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":metadata("docs/report.txt", size)})),
        )
        .mount(server)
        .await;
}
async fn body(server: &MockServer, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path_regex("(?i)/file/bot123:FIXTURE/docs/report.txt$"))
        .respond_with(response)
        .mount(server)
        .await;
}

#[tokio::test]
async fn metadata_download_limits_and_sanitized_errors() {
    let server = MockServer::start().await;
    info(&server, 4).await;
    body(&server, ResponseTemplate::new(200).set_body_string("data")).await;
    let bot = client(&server);
    let id = FileId("fixture".into());
    let file = bot.file_info(id.clone()).await.unwrap();
    assert_eq!(file.path, "docs/report.txt");
    assert_eq!(bot.download_file(id, limits(4)).await.unwrap(), b"data");
    assert!(matches!(
        bot.download_file_path(&file, limits(3)).await,
        Err(FileError::TooLarge)
    ));
    assert!(matches!(
        bot.download_file_path(&metadata("docs/report.txt", u32::MAX), limits(3))
            .await,
        Err(FileError::TooLarge)
    ));
    assert!(matches!(
        bot.download_file_path(&metadata("docs/report.txt", 5), limits(5)).await,
        Err(FileError::SizeMismatch)
    ));
    for path in [
        "../secret",
        "/absolute",
        "docs/../secret",
        "a\\b",
        "docs/%2e%2e",
        "https://evil",
        "a//b",
    ] {
        assert!(matches!(
            bot.download_file_path(&metadata(path, 4), limits(4)).await,
            Err(FileError::InvalidPath)
        ));
    }
    server.reset().await;
    body(&server, ResponseTemplate::new(503).set_body_string("private")).await;
    let error = bot.download_file_path(&file, limits(4)).await.unwrap_err();
    assert!(matches!(error, FileError::Download));
    assert!(!format!("{error:?} {error}").contains("123:FIXTURE"));
    server.reset().await;
    body(
        &server,
        ResponseTemplate::new(200)
            .set_body_string("data")
            .set_delay(Duration::from_millis(300)),
    )
    .await;
    assert!(matches!(
        bot.download_file_path(
            &file,
            DownloadLimits {
                max_bytes: 4,
                timeout: Duration::from_millis(30)
            }
        )
        .await,
        Err(FileError::Timeout)
    ));
}

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

#[laravel::test(app = app)]
async fn disk_writes_only_complete_downloads(_app: Application) -> laravel::Result<()> {
    let server = MockServer::start().await;
    info(&server, 4).await;
    body(&server, ResponseTemplate::new(200).set_body_string("data")).await;
    let bot = client(&server);
    let _fake = storage::fake("local")?;
    let disk = storage::disk("local")?;
    let id = FileId("fixture".into());
    bot.store_file(id.clone(), &disk, "reports/file.txt", limits(4))
        .await
        .unwrap();
    assert_eq!(disk.get("reports/file.txt").await?, "data");
    assert!(matches!(
        bot.store_file(id.clone(), &disk, "../escape", limits(4)).await,
        Err(FileError::InvalidPath)
    ));
    assert!(matches!(
        bot.store_file(id.clone(), &disk, "reports/file.txt", limits(3)).await,
        Err(FileError::TooLarge)
    ));
    server.reset().await;
    info(&server, 4).await;
    body(&server, ResponseTemplate::new(200).set_body_string("bad")).await;
    assert!(matches!(
        bot.store_file(id, &disk, "reports/file.txt", limits(4)).await,
        Err(FileError::SizeMismatch)
    ));
    assert_eq!(disk.get("reports/file.txt").await?, "data");
    Ok(())
}

#[cfg(unix)]
#[laravel::test(app = app)]
async fn local_disk_does_not_follow_external_symlinks(_app: Application) -> laravel::Result<()> {
    use laravel::config::filesystems::LocalDisk;
    use std::{fs, os::unix::fs::symlink, path::PathBuf};

    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            if let Err(error) = fs::remove_dir_all(&self.0) {
                eprintln!("Could not clean test directory: {error}");
            }
        }
    }

    let server = MockServer::start().await;
    let base = std::env::temp_dir().join(format!(
        "telegraph-file-test-{}-{}",
        std::process::id(),
        server.address().port()
    ));
    fs::create_dir(&base).unwrap();
    let _cleanup = Cleanup(base.clone());
    let root = base.join("disk");
    let outside = base.join("outside");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("file.txt"), "untouched").unwrap();
    symlink(&outside, root.join("escape")).unwrap();
    symlink(outside.join("file.txt"), root.join("file.txt")).unwrap();
    let disk = storage::build(LocalDisk::new(&root))?;
    info(&server, 4).await;
    body(&server, ResponseTemplate::new(200).set_body_string("data")).await;
    let bot = client(&server);
    assert!(matches!(
        bot.store_file(FileId("fixture".into()), &disk, "escape/file.txt", limits(4))
            .await,
        Err(FileError::Storage)
    ));
    // A final-component symlink is atomically replaced, not followed.
    bot.store_file(FileId("fixture".into()), &disk, "file.txt", limits(4))
        .await
        .unwrap();
    assert!(
        !fs::symlink_metadata(root.join("file.txt"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(root.join("file.txt")).unwrap(), "data");
    assert_eq!(fs::read_to_string(outside.join("file.txt")).unwrap(), "untouched");
    Ok(())
}

#[tokio::test]
async fn default_sdk_rejects_file_redirect_without_disclosing_credentials() {
    let source = MockServer::start().await;
    let destination = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("data"))
        .expect(0)
        .mount(&destination)
        .await;
    body(
        &source,
        ResponseTemplate::new(302).insert_header("location", format!("{}/capture", destination.uri()).as_str()),
    )
    .await;
    let default = Telegraph::new("123:FIXTURE");
    let bot = Telegraph::from_bot(default.sdk().clone().set_api_url(source.uri().parse().unwrap()));
    let result = bot.download_file_path(&metadata("docs/report.txt", 4), limits(4)).await;
    assert!(matches!(result, Err(FileError::Download)));
    destination.verify().await;
}

#[laravel::test(app = app)]
async fn non_200_file_responses_never_replace_existing_file(_app: Application) -> laravel::Result<()> {
    let server = MockServer::start().await;
    let bot = client(&server);
    let _fake = storage::fake("local")?;
    let disk = storage::disk("local")?;
    let destination = "reports/file.txt";
    disk.put(destination, b"original".to_vec()).await?;
    for (status, size) in [
        (206, u32::MAX),
        (302, u32::MAX),
        (304, u32::MAX),
        (204, 0),
        (206, 4),
        (302, 4),
    ] {
        server.reset().await;
        info(&server, size).await;
        let response = ResponseTemplate::new(status);
        let response = if matches!(status, 204 | 304) {
            response
        } else {
            response.set_body_string("data")
        };
        body(&server, response).await;
        let downloaded = bot
            .download_file_path(&metadata("docs/report.txt", size), limits(8))
            .await;
        assert!(
            matches!(downloaded, Err(FileError::Download)),
            "unexpected HTTP status {status} accepted"
        );
        assert!(matches!(
            bot.store_file(FileId("fixture".into()), &disk, destination, limits(8))
                .await,
            Err(FileError::Download)
        ));
        assert_eq!(disk.get(destination).await?, "original");
    }
    server.reset().await;
    info(&server, u32::MAX).await;
    body(
        &server,
        ResponseTemplate::new(200)
            .insert_header("content-range", "bytes 0-3/8")
            .set_body_string("data"),
    )
    .await;
    assert!(matches!(
        bot.store_file(FileId("fixture".into()), &disk, destination, limits(8))
            .await,
        Err(FileError::Download)
    ));
    assert_eq!(disk.get(destination).await?, "original");
    server.reset().await;
    info(&server, 0).await;
    body(&server, ResponseTemplate::new(200)).await;
    bot.store_file(FileId("fixture".into()), &disk, destination, limits(8))
        .await
        .unwrap();
    assert!(disk.get(destination).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn file_download_preserves_endpoint_prefix_and_encodes_path_segments() {
    let server = MockServer::start().await;
    let endpoint = format!("{}/custom/", server.uri()).parse().unwrap();
    let bot = Telegraph::from_bot(Telegraph::new("123:FIXTURE").sdk().clone().set_api_url(endpoint));
    Mock::given(method("GET"))
        .and(path_regex("(?i)^/custom/file/bot123:FIXTURE/docs/report%20one.txt$"))
        .respond_with(ResponseTemplate::new(200).set_body_string("data"))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        bot.download_file_path(&metadata("docs/report one.txt", 4), limits(4))
            .await
            .unwrap(),
        b"data"
    );
    server.verify().await;
}
