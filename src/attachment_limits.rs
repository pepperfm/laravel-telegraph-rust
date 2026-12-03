use std::{fs::File, io::Read, path::Path};

use crate::{InputFile, InvalidRequest};

/// Local-file checks corresponding to the original Telegraph limits.
/// Raw SDK InputFile values are opaque and are not inspected by this policy.
#[derive(Clone, Debug)]
pub struct AttachmentLimits {
    pub photo_max_bytes: u64,
    pub photo_max_dimension_sum: u64,
    pub photo_max_ratio: u32,
    pub thumbnail_max_bytes: u64,
    pub thumbnail_max_width: u32,
    pub thumbnail_max_height: u32,
    pub thumbnail_extensions: Vec<String>,
    pub animation_max_bytes: u64,
    pub audio_max_bytes: u64,
    pub video_max_bytes: u64,
    pub video_note_max_bytes: u64,
    pub document_max_bytes: u64,
    pub sticker_max_bytes: u64,
    pub voice_max_bytes: u64,
}

impl Default for AttachmentLimits {
    fn default() -> Self {
        const MB: u64 = 1024 * 1024;
        Self {
            photo_max_bytes: 10 * MB,
            photo_max_dimension_sum: 10_000,
            photo_max_ratio: 20,
            thumbnail_max_bytes: 200 * 1024,
            thumbnail_max_width: 320,
            thumbnail_max_height: 320,
            thumbnail_extensions: vec!["jpg".into()],
            animation_max_bytes: 50 * MB,
            audio_max_bytes: 50 * MB,
            video_max_bytes: 50 * MB,
            video_note_max_bytes: 50 * MB,
            document_max_bytes: 50 * MB,
            sticker_max_bytes: 50 * MB,
            voice_max_bytes: 50 * MB,
        }
    }
}

fn read_local(path: &Path, max_bytes: u64) -> Result<(Vec<u8>, String), InvalidRequest> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .ok_or(InvalidRequest("Invalid local attachment filename"))?
        .to_owned();
    // Reject special files before opening them (opening a FIFO can block).
    let metadata = std::fs::metadata(path).map_err(|_| InvalidRequest("Cannot inspect local attachment"))?;
    if !metadata.is_file() || metadata.len() > max_bytes {
        return Err(InvalidRequest(
            "Local attachment is not a regular file or exceeds its size limit",
        ));
    }
    let file = File::open(path).map_err(|_| InvalidRequest("Cannot open local attachment"))?;
    let metadata = file
        .metadata()
        .map_err(|_| InvalidRequest("Cannot inspect local attachment"))?;
    if !metadata.is_file() || metadata.len() > max_bytes {
        return Err(InvalidRequest(
            "Local attachment is not a regular file or exceeds its size limit",
        ));
    }
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| InvalidRequest("Cannot read local attachment"))?;
    if bytes.len() as u64 > max_bytes {
        return Err(InvalidRequest("Local attachment exceeds its size limit"));
    }
    Ok((bytes, name))
}

// Header probing is intentionally not full image decoding, matching upstream getimagesize.
fn image_dimensions(bytes: &[u8]) -> Result<imagesize::ImageSize, InvalidRequest> {
    imagesize::blob_size(bytes).map_err(|_| InvalidRequest("Cannot determine local image dimensions"))
}

fn checked_file(path: &Path, limit: u64) -> Result<InputFile, InvalidRequest> {
    let (bytes, name) = read_local(path, limit)?;
    Ok(InputFile::memory(bytes).file_name(name))
}

macro_rules! file_checks {
    ($($method:ident => $field:ident),* $(,)?) => {
        $(pub fn $method(&self, path: impl AsRef<Path>) -> Result<InputFile, InvalidRequest> {
            checked_file(path.as_ref(), self.$field)
        })*
    };
}

impl AttachmentLimits {
    /// Reads a bounded local file once and probes dimensions of the exact bytes to upload.
    /// This is synchronous local I/O; prepare files off async executor threads when necessary.
    pub fn photo(&self, path: impl AsRef<Path>) -> Result<InputFile, InvalidRequest> {
        let (bytes, name) = read_local(path.as_ref(), self.photo_max_bytes)?;
        let imagesize::ImageSize { width, height } = image_dimensions(&bytes)?;
        let min = width.min(height) as u128;
        let max = width.max(height) as u128;
        if min == 0
            || min + max > u128::from(self.photo_max_dimension_sum)
            || max > min * u128::from(self.photo_max_ratio)
        {
            return Err(InvalidRequest("Local photo dimensions or aspect ratio exceed limits"));
        }
        Ok(InputFile::memory(bytes).file_name(name))
    }

    /// Checks the filename extension, byte size and actual image dimensions.
    pub fn thumbnail(&self, path: impl AsRef<Path>) -> Result<InputFile, InvalidRequest> {
        let path = path.as_ref();
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
        if !self
            .thumbnail_extensions
            .iter()
            .any(|e| e.eq_ignore_ascii_case(extension))
        {
            return Err(InvalidRequest("Local thumbnail extension is not allowed"));
        }
        let (bytes, name) = read_local(path, self.thumbnail_max_bytes)?;
        let imagesize::ImageSize { width, height } = image_dimensions(&bytes)?;
        if width == 0
            || height == 0
            || width as u128 > u128::from(self.thumbnail_max_width)
            || height as u128 > u128::from(self.thumbnail_max_height)
        {
            return Err(InvalidRequest("Local thumbnail dimensions exceed limits"));
        }
        Ok(InputFile::memory(bytes).file_name(name))
    }

    file_checks!(
        animation => animation_max_bytes, audio => audio_max_bytes,
        video => video_max_bytes, video_note => video_note_max_bytes,
        document => document_max_bytes, sticker => sticker_max_bytes,
        voice => voice_max_bytes,
    );
}
