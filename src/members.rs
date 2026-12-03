use crate::{Chat, Error, InvalidRequest, OperationResult, PendingRequest};
use std::time::{SystemTime, UNIX_EPOCH};
use teloxide_core::{
    payloads::*,
    requests::{HasPayload, JsonRequest, Requester},
    types::*,
};

fn user_id(id: UserId) -> Result<(), InvalidRequest> {
    if id.0 == 0 {
        return Err(InvalidRequest::new("User ID must be positive"));
    }
    Ok(())
}

// Telegram treats a duration outside this interval as permanent.
fn until_date(timestamp: Option<i64>) -> Result<(), InvalidRequest> {
    let Some(timestamp) = timestamp else {
        return Ok(());
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| InvalidRequest::new("System clock is before Unix epoch"))?
        .as_secs();
    if !(30..=366 * 24 * 60 * 60).contains(&(i128::from(timestamp) - i128::from(now))) {
        return Err(InvalidRequest::new(
            "Temporary restriction must last 30 seconds to 366 days; omit until for permanent",
        ));
    }
    Ok(())
}

impl Chat {
    pub fn member(&self, user: UserId) -> PendingRequest<JsonRequest<GetChatMember>> {
        PendingRequest::new(self.client.sdk().get_chat_member(self.id, user))
            .validate_with(|req| user_id(req.payload_ref().user_id))
    }

    pub fn administrators(&self) -> PendingRequest<JsonRequest<GetChatAdministrators>> {
        PendingRequest::new(self.client.sdk().get_chat_administrators(self.id))
    }

    pub fn ban_member(&self, user: UserId) -> PendingRequest<JsonRequest<BanChatMember>> {
        PendingRequest::new(self.client.sdk().ban_chat_member(self.id, user)).validate_with(|req| {
            let p = req.payload_ref();
            user_id(p.user_id)?;
            until_date(p.until_date.map(|d| d.timestamp()))
        })
    }

    /// By default does not remove a current member who is not banned.
    pub fn unban_member(&self, user: UserId) -> PendingRequest<JsonRequest<UnbanChatMember>> {
        PendingRequest::new(self.client.sdk().unban_chat_member(self.id, user).only_if_banned(true))
            .validate_with(|req| user_id(req.payload_ref().user_id))
    }

    /// Complete permission set, not a patch. Independent permissions avoid implied grants.
    pub fn restrict_member(
        &self,
        user: UserId,
        permissions: ChatPermissions,
    ) -> PendingRequest<JsonRequest<RestrictChatMember>> {
        PendingRequest::new(
            self.client
                .sdk()
                .restrict_chat_member(self.id, user, permissions)
                .use_independent_chat_permissions(true),
        )
        .validate_with(|req| {
            let p = req.payload_ref();
            user_id(p.user_id)?;
            until_date(p.until_date.map(|d| d.timestamp()))
        })
    }

    /// Complete permission set, not a patch.
    pub fn set_permissions(&self, permissions: ChatPermissions) -> PendingRequest<JsonRequest<SetChatPermissions>> {
        PendingRequest::new(
            self.client
                .sdk()
                .set_chat_permissions(self.id, permissions)
                .use_independent_chat_permissions(true),
        )
    }

    pub fn promote_member(&self, user: UserId) -> PendingRequest<JsonRequest<PromoteChatMember>> {
        PendingRequest::new(self.client.sdk().promote_chat_member(self.id, user))
            .validate_with(|req| user_id(req.payload_ref().user_id))
    }

    /// Clear supported administrative flags and verify that the target is no
    /// longer an administrator or owner. A failed verification does not undo
    /// the first request. No retries; concurrent changes remain possible.
    pub async fn demote_member(&self, user: UserId) -> OperationResult<()> {
        self.promote_member(user)
            .is_anonymous(false)
            .can_manage_chat(false)
            .can_post_messages(false)
            .can_edit_messages(false)
            .can_delete_messages(false)
            .can_post_stories(false)
            .can_edit_stories(false)
            .can_delete_stories(false)
            .can_manage_video_chats(false)
            .can_restrict_members(false)
            .can_promote_members(false)
            .can_change_info(false)
            .can_invite_users(false)
            .can_pin_messages(false)
            .can_manage_topics(false)
            .send()
            .await?;
        let member = self.member(user).send().await?;
        if member.user.id != user || member.is_owner() || member.is_administrator() {
            return Err(Error::InvalidResponse.into());
        }
        Ok(())
    }

    pub fn approve_join_request(&self, user: UserId) -> PendingRequest<JsonRequest<ApproveChatJoinRequest>> {
        PendingRequest::new(self.client.sdk().approve_chat_join_request(self.id, user))
            .validate_with(|req| user_id(req.payload_ref().user_id))
    }

    pub fn decline_join_request(&self, user: UserId) -> PendingRequest<JsonRequest<DeclineChatJoinRequest>> {
        PendingRequest::new(self.client.sdk().decline_chat_join_request(self.id, user))
            .validate_with(|req| user_id(req.payload_ref().user_id))
    }
}
