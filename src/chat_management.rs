use crate::{Chat, Error, InvalidRequest, OperationResult, PendingRequest};
use std::path::Path;
use teloxide_core::{
    payloads::*,
    requests::{HasPayload, JsonRequest, MultipartRequest, Requester},
    types::*,
};

fn length(text: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&text.chars().count())
}

fn valid_thread(thread: ThreadId) -> Result<(), InvalidRequest> {
    if thread.0.0 <= 0 {
        return Err(InvalidRequest::new("Forum thread ID must be positive"));
    }
    Ok(())
}

fn valid_invite(link: &str) -> Result<(), InvalidRequest> {
    if link.trim().is_empty() || link.chars().any(char::is_control) {
        return Err(InvalidRequest::new("Invalid invite link"));
    }
    Ok(())
}

fn invite_options(name: Option<&str>, limit: Option<u32>, join: Option<bool>) -> Result<(), InvalidRequest> {
    if name.is_some_and(|n| !length(n, 0, 32))
        || limit.is_some_and(|n| !(1..=99999).contains(&n))
        || (limit.is_some() && join == Some(true))
    {
        return Err(InvalidRequest::new(
            "Invalid invite name, member limit or join-request combination",
        ));
    }
    Ok(())
}

impl Chat {
    pub fn set_title(&self, title: impl Into<String>) -> PendingRequest<JsonRequest<SetChatTitle>> {
        PendingRequest::new(self.client.sdk().set_chat_title(self.id, title)).validate_with(|req| {
            if !length(&req.payload_ref().title, 1, 128) {
                return Err(InvalidRequest::new("Chat title must contain 1 to 128 characters"));
            }
            Ok(())
        })
    }

    pub fn set_description(&self, description: impl Into<String>) -> PendingRequest<JsonRequest<SetChatDescription>> {
        PendingRequest::new(self.client.sdk().set_chat_description(self.id).description(description)).validate_with(
            |req| {
                if req
                    .payload_ref()
                    .description
                    .as_ref()
                    .is_some_and(|text| !length(text, 0, 255))
                {
                    return Err(InvalidRequest::new(
                        "Chat description must contain at most 255 characters",
                    ));
                }
                Ok(())
            },
        )
    }

    /// The caller supplies an SDK upload; use set_photo_file for checked local paths.
    pub fn set_photo(&self, file: InputFile) -> PendingRequest<MultipartRequest<SetChatPhoto>> {
        PendingRequest::new(self.client.sdk().set_chat_photo(self.id, file))
    }

    pub fn set_photo_file(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<PendingRequest<MultipartRequest<SetChatPhoto>>, InvalidRequest> {
        Ok(self.set_photo(self.attachment_limits().photo(path)?))
    }

    /// SDK 0.13 expects String instead of a boolean result for this endpoint.
    /// Recover only an unambiguous successful boolean response, without retry.
    pub async fn delete_photo(&self) -> OperationResult<()> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Success {
            ok: bool,
            result: bool,
        }

        match self.client.sdk().delete_chat_photo(self.id).await {
            Err(teloxide_core::RequestError::InvalidJson { raw, .. }) => {
                if serde_json::from_str::<Success>(&raw).is_ok_and(|r| r.ok && r.result) {
                    Ok(())
                } else {
                    Err(Error::InvalidResponse.into())
                }
            }
            // A string result is not the documented Telegram success response.
            Ok(_) => Err(Error::InvalidResponse.into()),
            Err(error) => Err(Error::from(error).into()),
        }
    }

    pub fn leave(&self) -> PendingRequest<JsonRequest<LeaveChat>> {
        PendingRequest::new(self.client.sdk().leave_chat(self.id))
    }

    /// An empty list clears the bot's reaction. Telegram decides emoji availability.
    pub fn set_reaction(
        &self,
        id: MessageId,
        reactions: impl IntoIterator<Item = ReactionType>,
    ) -> PendingRequest<JsonRequest<SetMessageReaction>> {
        PendingRequest::new(self.client.sdk().set_message_reaction(self.id, id).reaction(reactions)).validate_with(
            |req| {
                let p = req.payload_ref();
                if p.message_id.0 <= 0
                    || p.reaction.as_ref().is_some_and(|rs| {
                        rs.len() > 1
                            || rs.iter().any(|r| match r {
                                ReactionType::Paid => true,
                                ReactionType::Emoji { emoji } => emoji.trim().is_empty(),
                                ReactionType::CustomEmoji { custom_emoji_id } => custom_emoji_id.0.trim().is_empty(),
                            })
                    })
                {
                    return Err(InvalidRequest::new("Invalid message ID or bot reaction"));
                }
                Ok(())
            },
        )
    }

    pub fn react_with_emoji(
        &self,
        id: MessageId,
        emoji: impl Into<String>,
    ) -> PendingRequest<JsonRequest<SetMessageReaction>> {
        self.set_reaction(id, [ReactionType::Emoji { emoji: emoji.into() }])
    }

    pub fn react_with_custom_emoji(
        &self,
        id: MessageId,
        custom_emoji_id: CustomEmojiId,
    ) -> PendingRequest<JsonRequest<SetMessageReaction>> {
        self.set_reaction(id, [ReactionType::CustomEmoji { custom_emoji_id }])
    }

    pub fn create_forum_topic(&self, name: impl Into<String>) -> PendingRequest<JsonRequest<CreateForumTopic>> {
        PendingRequest::new(self.client.sdk().create_forum_topic(self.id, name)).validate_with(|req| {
            let p = req.payload_ref();
            if !length(&p.name, 1, 128)
                || p.icon_color
                    .is_some_and(|c| ![7322096, 16766590, 13338331, 9367192, 16749490, 16478047].contains(&c.to_u32()))
                || p.icon_custom_emoji_id.as_ref().is_some_and(|id| id.0.is_empty())
            {
                return Err(InvalidRequest::new("Invalid forum topic name, icon color or emoji"));
            }
            Ok(())
        })
    }

    pub fn edit_forum_topic(&self, thread: ThreadId) -> PendingRequest<JsonRequest<EditForumTopic>> {
        PendingRequest::new(self.client.sdk().edit_forum_topic(self.id, thread)).validate_with(|req| {
            let p = req.payload_ref();
            valid_thread(p.message_thread_id)?;
            if p.name.as_ref().is_some_and(|n| !length(n, 0, 128)) {
                return Err(InvalidRequest::new(
                    "Forum topic name must contain at most 128 characters",
                ));
            }
            Ok(())
        })
    }

    pub fn close_forum_topic(&self, thread: ThreadId) -> PendingRequest<JsonRequest<CloseForumTopic>> {
        PendingRequest::new(self.client.sdk().close_forum_topic(self.id, thread))
            .validate_with(|req| valid_thread(req.payload_ref().message_thread_id))
    }

    pub fn reopen_forum_topic(&self, thread: ThreadId) -> PendingRequest<JsonRequest<ReopenForumTopic>> {
        PendingRequest::new(self.client.sdk().reopen_forum_topic(self.id, thread))
            .validate_with(|req| valid_thread(req.payload_ref().message_thread_id))
    }

    pub fn delete_forum_topic(&self, thread: ThreadId) -> PendingRequest<JsonRequest<DeleteForumTopic>> {
        PendingRequest::new(self.client.sdk().delete_forum_topic(self.id, thread))
            .validate_with(|req| valid_thread(req.payload_ref().message_thread_id))
    }

    /// Replaces the bot's primary invite link, revoking the old primary link.
    pub fn export_invite_link(&self) -> PendingRequest<JsonRequest<ExportChatInviteLink>> {
        PendingRequest::new(self.client.sdk().export_chat_invite_link(self.id))
    }

    pub fn create_invite_link(&self) -> PendingRequest<JsonRequest<CreateChatInviteLink>> {
        PendingRequest::new(self.client.sdk().create_chat_invite_link(self.id)).validate_with(|req| {
            let p = req.payload_ref();
            invite_options(p.name.as_deref(), p.member_limit, p.creates_join_request)
        })
    }

    /// Edits an existing non-primary link. Primary status is enforced by Telegram.
    pub fn edit_invite_link(&self, link: impl Into<String>) -> PendingRequest<JsonRequest<EditChatInviteLink>> {
        PendingRequest::new(self.client.sdk().edit_chat_invite_link(self.id, link)).validate_with(|req| {
            let p = req.payload_ref();
            valid_invite(&p.invite_link)?;
            invite_options(p.name.as_deref(), p.member_limit, p.creates_join_request)
        })
    }

    pub fn revoke_invite_link(&self, link: impl Into<String>) -> PendingRequest<JsonRequest<RevokeChatInviteLink>> {
        PendingRequest::new(self.client.sdk().revoke_chat_invite_link(self.id, link))
            .validate_with(|req| valid_invite(&req.payload_ref().invite_link))
    }
}
