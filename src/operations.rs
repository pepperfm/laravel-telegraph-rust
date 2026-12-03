use teloxide_core::{
    payloads::*,
    requests::{JsonRequest, Requester},
    types::*,
};

use crate::{Chat, InvalidRequest, PendingRequest, ScopedChat, Telegraph};

impl Chat {
    pub fn text(&self, text: impl Into<String>) -> PendingRequest<JsonRequest<SendMessage>> {
        ScopedChat::new(self.clone()).text(text)
    }
}

impl ScopedChat {
    /// Text-only request: link preview options cannot be combined with photo sending.
    pub fn text(&self, text: impl Into<String>) -> PendingRequest<JsonRequest<SendMessage>> {
        let mut req = self.chat.client.sdk().send_message(self.chat.id, text);
        if let Some(mode) = self.chat.client.parse_mode {
            req = req.parse_mode(mode);
        }
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        PendingRequest::new(req).validate_reply()
    }

    pub(crate) fn edit_scope(&self) -> Result<(), InvalidRequest> {
        if self.thread.is_some() {
            return Err(InvalidRequest(
                "Message edits do not accept a thread ID; use the chat/message target",
            ));
        }
        Ok(())
    }

    fn forward_scope(&self) -> Result<(), InvalidRequest> {
        if self.business.is_some() {
            return Err(InvalidRequest(
                "Forward/copy requests do not accept a business connection ID",
            ));
        }
        Ok(())
    }
}

fn validate_batch(ids: &[MessageId], ordered: bool) -> Result<(), InvalidRequest> {
    if !(1..=100).contains(&ids.len()) || ids.iter().any(|id| id.0 <= 0) {
        return Err(InvalidRequest("Message batch requires 1 to 100 positive message IDs"));
    }
    if ordered && ids.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(InvalidRequest("Forward/copy message IDs must be strictly increasing"));
    }
    Ok(())
}

impl Chat {
    pub fn delete_messages(
        &self,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<DeleteMessages>>, InvalidRequest> {
        validate_batch(&ids, false)?;
        Ok(PendingRequest::new(self.client.sdk().delete_messages(self.id, ids)))
    }
    pub fn pin_message(&self, id: MessageId) -> PendingRequest<JsonRequest<PinChatMessage>> {
        PendingRequest::new(self.client.sdk().pin_chat_message(self.id, id))
    }
    pub fn unpin_message(&self, id: MessageId) -> PendingRequest<JsonRequest<UnpinChatMessage>> {
        PendingRequest::new(self.client.sdk().unpin_chat_message(self.id).message_id(id))
    }
    pub fn unpin_all_messages(&self) -> PendingRequest<JsonRequest<UnpinAllChatMessages>> {
        PendingRequest::new(self.client.sdk().unpin_all_chat_messages(self.id))
    }
    pub fn forward_from(&self, source: ChatId, id: MessageId) -> PendingRequest<JsonRequest<ForwardMessage>> {
        PendingRequest::new(self.client.sdk().forward_message(self.id, source, id))
    }
    pub fn copy_from(&self, source: ChatId, id: MessageId) -> PendingRequest<JsonRequest<CopyMessage>> {
        PendingRequest::new(self.client.sdk().copy_message(self.id, source, id)).validate_copy_reply()
    }
    pub fn forward_messages_from(
        &self,
        source: ChatId,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<ForwardMessages>>, InvalidRequest> {
        validate_batch(&ids, true)?;
        Ok(PendingRequest::new(
            self.client.sdk().forward_messages(self.id, source, ids),
        ))
    }
    pub fn copy_messages_from(
        &self,
        source: ChatId,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<CopyMessages>>, InvalidRequest> {
        validate_batch(&ids, true)?;
        Ok(PendingRequest::new(
            self.client.sdk().copy_messages(self.id, source, ids),
        ))
    }
}

impl ScopedChat {
    pub fn forward_from(
        &self,
        source: ChatId,
        id: MessageId,
    ) -> Result<PendingRequest<JsonRequest<ForwardMessage>>, InvalidRequest> {
        self.forward_scope()?;
        let mut req = self.chat.client.sdk().forward_message(self.chat.id, source, id);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        Ok(PendingRequest::new(req))
    }
    pub fn copy_from(
        &self,
        source: ChatId,
        id: MessageId,
    ) -> Result<PendingRequest<JsonRequest<CopyMessage>>, InvalidRequest> {
        self.forward_scope()?;
        let mut req = self.chat.client.sdk().copy_message(self.chat.id, source, id);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        Ok(PendingRequest::new(req).validate_copy_reply())
    }
    pub fn forward_messages_from(
        &self,
        source: ChatId,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<ForwardMessages>>, InvalidRequest> {
        self.forward_scope()?;
        validate_batch(&ids, true)?;
        let mut req = self.chat.client.sdk().forward_messages(self.chat.id, source, ids);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        Ok(PendingRequest::new(req))
    }
    pub fn copy_messages_from(
        &self,
        source: ChatId,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<CopyMessages>>, InvalidRequest> {
        self.forward_scope()?;
        validate_batch(&ids, true)?;
        let mut req = self.chat.client.sdk().copy_messages(self.chat.id, source, ids);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        Ok(PendingRequest::new(req))
    }
    pub fn pin_message(&self, id: MessageId) -> Result<PendingRequest<JsonRequest<PinChatMessage>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().pin_chat_message(self.chat.id, id);
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req))
    }
    pub fn unpin_message(
        &self,
        id: MessageId,
    ) -> Result<PendingRequest<JsonRequest<UnpinChatMessage>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().unpin_chat_message(self.chat.id).message_id(id);
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req))
    }
}

impl Telegraph {
    pub fn business_connection(
        &self,
        connection: BusinessConnectionId,
    ) -> Result<PendingRequest<JsonRequest<GetBusinessConnection>>, InvalidRequest> {
        if connection.0.trim().is_empty() {
            return Err(InvalidRequest::new("Business connection ID cannot be empty"));
        }
        Ok(PendingRequest::new(self.sdk().get_business_connection(connection)))
    }

    pub fn read_business_message(
        &self,
        connection: BusinessConnectionId,
        chat: ChatId,
        id: MessageId,
    ) -> PendingRequest<JsonRequest<ReadBusinessMessage>> {
        PendingRequest::new(self.sdk().read_business_message(connection, chat, id))
    }
    pub fn delete_business_messages(
        &self,
        connection: BusinessConnectionId,
        ids: Vec<MessageId>,
    ) -> Result<PendingRequest<JsonRequest<DeleteBusinessMessages>>, InvalidRequest> {
        validate_batch(&ids, false)?;
        Ok(PendingRequest::new(
            self.sdk().delete_business_messages(connection, ids),
        ))
    }
}
