use teloxide_core::{
    payloads::*,
    requests::{JsonRequest, MultipartRequest, Requester},
    types::*,
};

use crate::{Chat, InvalidRequest, PendingRequest, ScopedChat};

macro_rules! file_sender {
    ($name:ident, $sdk:ident, $payload:ident) => {
        impl Chat {
            pub fn $name(&self, file: InputFile) -> PendingRequest<MultipartRequest<$payload>> {
                ScopedChat::new(self.clone()).$name(file)
            }
        }
        impl ScopedChat {
            pub fn $name(&self, file: InputFile) -> PendingRequest<MultipartRequest<$payload>> {
                let mut req = self.chat.client.sdk().$sdk(self.chat.id, file);
                if let Some(thread) = self.thread {
                    req = req.message_thread_id(thread);
                }
                if let Some(business) = &self.business {
                    req = req.business_connection_id(business.clone());
                }
                PendingRequest::new(req).validate_reply()
            }
        }
    };
}

file_sender!(photo, send_photo, SendPhoto);
file_sender!(document_request, send_document, SendDocument);
file_sender!(sticker_request, send_sticker, SendSticker);
file_sender!(audio, send_audio, SendAudio);
file_sender!(voice, send_voice, SendVoice);
file_sender!(video, send_video, SendVideo);
file_sender!(video_note, send_video_note, SendVideoNote);
file_sender!(animation, send_animation, SendAnimation);

// Checked local paths use the configured limits; SDK InputFile methods remain
// available for existing file IDs, URLs, streams and caller-managed uploads.
macro_rules! local_file_sender {
    ($method:ident, $limit:ident, $send:ident, $payload:ident) => {
        impl Chat {
            pub fn $method(
                &self,
                path: impl AsRef<std::path::Path>,
            ) -> Result<PendingRequest<MultipartRequest<$payload>>, InvalidRequest> {
                let file = self.client.attachment_limits().$limit(path)?;
                Ok(self.$send(file))
            }
        }
        impl ScopedChat {
            pub fn $method(
                &self,
                path: impl AsRef<std::path::Path>,
            ) -> Result<PendingRequest<MultipartRequest<$payload>>, InvalidRequest> {
                let file = self.chat.client.attachment_limits().$limit(path)?;
                Ok(self.$send(file))
            }
        }
    };
}

local_file_sender!(photo_file, photo, photo, SendPhoto);
local_file_sender!(document_file, document, document_request, SendDocument);
local_file_sender!(sticker_file, sticker, sticker_request, SendSticker);
local_file_sender!(audio_file, audio, audio, SendAudio);
local_file_sender!(voice_file, voice, voice, SendVoice);
local_file_sender!(video_file, video, video, SendVideo);
local_file_sender!(video_note_file, video_note, video_note, SendVideoNote);
local_file_sender!(animation_file, animation, animation, SendAnimation);

impl Chat {
    pub fn attachment_limits(&self) -> &crate::AttachmentLimits {
        self.client.attachment_limits()
    }
}

impl ScopedChat {
    pub fn attachment_limits(&self) -> &crate::AttachmentLimits {
        self.chat.attachment_limits()
    }
}

macro_rules! scoped_sender {
    ($name:ident, $sdk:ident, $payload:ident; $($arg:ident: $ty:ty),* $(,)?) => {
        impl Chat {
            pub fn $name(&self, $($arg: $ty),*) -> PendingRequest<JsonRequest<$payload>> {
                ScopedChat::new(self.clone()).$name($($arg),*)
            }
        }
        impl ScopedChat {
            pub fn $name(&self, $($arg: $ty),*) -> PendingRequest<JsonRequest<$payload>> {
                let mut req = self.chat.client.sdk().$sdk(self.chat.id, $($arg),*);
                if let Some(thread) = self.thread {
                    req = req.message_thread_id(thread);
                }
                if let Some(business) = &self.business {
                    req = req.business_connection_id(business.clone());
                }
                PendingRequest::new(req).validate_reply()
            }
        }
    };
}

scoped_sender!(location, send_location, SendLocation; latitude: f64, longitude: f64);
scoped_sender!(contact, send_contact, SendContact; phone: impl Into<String>, first_name: impl Into<String>);
scoped_sender!(venue, send_venue, SendVenue; latitude: f64, longitude: f64, title: impl Into<String>, address: impl Into<String>);
scoped_sender!(dice, send_dice, SendDice;);

fn validate_album(media: &[InputMedia]) -> Result<(), InvalidRequest> {
    if !(2..=10).contains(&media.len()) {
        return Err(InvalidRequest("An album requires 2 to 10 media items"));
    }
    let valid = media.iter().all(|item| matches!(item, InputMedia::Audio(_)))
        || media.iter().all(|item| matches!(item, InputMedia::Document(_)))
        || media
            .iter()
            .all(|item| matches!(item, InputMedia::Photo(_) | InputMedia::Video(_)));
    if !valid {
        return Err(InvalidRequest(
            "Albums require photo/video items, audio only, or documents only",
        ));
    }
    Ok(())
}

impl Chat {
    pub fn media_group(
        &self,
        media: Vec<InputMedia>,
    ) -> Result<PendingRequest<MultipartRequest<SendMediaGroup>>, InvalidRequest> {
        ScopedChat::new(self.clone()).media_group(media)
    }
}

impl ScopedChat {
    pub fn media_group(
        &self,
        media: Vec<InputMedia>,
    ) -> Result<PendingRequest<MultipartRequest<SendMediaGroup>>, InvalidRequest> {
        validate_album(&media)?;
        let mut req = self.chat.client.sdk().send_media_group(self.chat.id, media);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req).validate_reply())
    }
}
