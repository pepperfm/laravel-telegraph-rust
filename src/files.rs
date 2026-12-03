use crate::{Error, FileId, Telegraph};
use laravel::storage::Disk;
use reqwest::{StatusCode, header::CONTENT_RANGE};
use std::time::Duration;
use teloxide_core::{requests::Requester, types::File};

#[derive(Clone, Copy, Debug)]
pub struct DownloadLimits {
    pub max_bytes: usize,
    pub timeout: Duration,
}
impl Default for DownloadLimits {
    fn default() -> Self {
        Self {
            max_bytes: 20 * 1024 * 1024,
            timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error(transparent)]
    Telegram(#[from] Error),
    #[error("Invalid Telegram file path or storage destination")]
    InvalidPath,
    #[error("Telegram file exceeds the download limit")]
    TooLarge,
    #[error("Telegram file download timed out")]
    Timeout,
    #[error("Telegram file download failed")]
    Download,
    #[error("Telegram file size does not match its metadata")]
    SizeMismatch,
    #[error("Could not store downloaded Telegram file")]
    Storage,
}

fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && !segment
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\\' | ':' | '%' | '?' | '#'))
        })
}

fn download_error(error: reqwest::Error) -> FileError {
    if error.is_timeout() {
        FileError::Timeout
    } else {
        FileError::Download
    }
}

impl Telegraph {
    pub async fn file_info(&self, id: FileId) -> Result<File, FileError> {
        self.validate_file_endpoint()?;
        tokio::time::timeout(DownloadLimits::default().timeout, self.sdk().get_file(id))
            .await
            .map_err(|_| FileError::Timeout)?
            .map_err(|error| FileError::Telegram(error.into()))
    }

    /// Resolve a file ID and download it within a single size and time budget.
    pub async fn download_file(&self, id: FileId, limits: DownloadLimits) -> Result<Vec<u8>, FileError> {
        self.validate_file_endpoint()?;
        tokio::time::timeout(limits.timeout, async {
            let file = self.sdk().get_file(id).await.map_err(Error::from)?;
            self.download_checked(&file, limits.max_bytes).await
        })
        .await
        .map_err(|_| FileError::Timeout)?
    }

    /// Download metadata previously returned by Telegram for this bot.
    pub async fn download_file_path(&self, file: &File, limits: DownloadLimits) -> Result<Vec<u8>, FileError> {
        tokio::time::timeout(limits.timeout, self.download_checked(file, limits.max_bytes))
            .await
            .map_err(|_| FileError::Timeout)?
    }

    fn validate_file_endpoint(&self) -> Result<(), FileError> {
        let endpoint = self.sdk().api_url();
        if !matches!(endpoint.scheme(), "http" | "https") || endpoint.host_str().is_none() {
            return Err(FileError::InvalidPath);
        }
        Ok(())
    }

    async fn download_checked(&self, file: &File, max_bytes: usize) -> Result<Vec<u8>, FileError> {
        self.validate_file_endpoint()?;
        if !safe_path(&file.path) {
            return Err(FileError::InvalidPath);
        }
        let known_size = (file.size != u32::MAX).then_some(file.size as usize);
        if known_size.is_some_and(|size| size > max_bytes) {
            return Err(FileError::TooLarge);
        }
        // The SDK download helper discards HTTP status and accepts partial and redirect responses.
        // Reuse its configured HTTP client, inspecting the response before buffering any bytes.
        let mut url = self.sdk().api_url().clone();
        url.path_segments_mut()
            .map_err(|_| FileError::InvalidPath)?
            .pop_if_empty()
            .push("file")
            .push(&format!("bot{}", self.sdk().token()))
            .extend(file.path.split('/'));
        let mut response = self
            .sdk()
            .client()
            .get(url.clone())
            .send()
            .await
            .map_err(download_error)?;
        if response.status() != StatusCode::OK
            || response.headers().contains_key(CONTENT_RANGE)
            || response.url() != &url
        {
            return Err(FileError::Download);
        }
        if response.content_length().is_some_and(|size| size > max_bytes as u64) {
            return Err(FileError::TooLarge);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(download_error)? {
            if chunk.len() > max_bytes.saturating_sub(bytes.len()) {
                return Err(FileError::TooLarge);
            }
            bytes.extend_from_slice(&chunk);
        }
        if known_size.is_some_and(|size| size != bytes.len()) {
            return Err(FileError::SizeMismatch);
        }
        Ok(bytes)
    }

    /// Download completely before writing. The Laravel disk owns path confinement and replacement.
    /// The caller must authorize the destination; existing files are replaced.
    pub async fn store_file(
        &self,
        id: FileId,
        disk: &Disk,
        destination: &str,
        limits: DownloadLimits,
    ) -> Result<(), FileError> {
        if !safe_path(destination) {
            return Err(FileError::InvalidPath);
        }
        let bytes = self.download_file(id, limits).await?;
        disk.put(destination, bytes).await.map_err(|_| FileError::Storage)?;
        Ok(())
    }
}
