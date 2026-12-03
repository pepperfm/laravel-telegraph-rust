use crate::{Chat, InvalidRequest, PendingRequest, ScopedChat};
use teloxide_core::{
    payloads::*,
    requests::{JsonRequest, Requester},
    types::*,
};

impl Chat {
    pub fn poll(
        &self,
        question: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<InputPollOption>>,
    ) -> PendingRequest<JsonRequest<SendPoll>> {
        ScopedChat::new(self.clone()).poll(question, options)
    }

    pub fn stop_poll(&self, id: MessageId) -> PendingRequest<JsonRequest<StopPoll>> {
        PendingRequest::new(self.client.sdk().stop_poll(self.id, id)).validate_poll_stop()
    }
}

impl ScopedChat {
    pub fn poll(
        &self,
        question: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<InputPollOption>>,
    ) -> PendingRequest<JsonRequest<SendPoll>> {
        let mut req = self
            .chat
            .client
            .sdk()
            .send_poll(self.id(), question, options.into_iter().map(Into::into));
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        PendingRequest::new(req).validate_poll()
    }

    pub fn stop_poll(&self, id: MessageId) -> Result<PendingRequest<JsonRequest<StopPoll>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().stop_poll(self.id(), id);
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req).validate_poll_stop())
    }
}

fn validate_options(options: &[InputPollOption]) -> Result<(), InvalidRequest> {
    for option in options {
        if let Some(InputPollOptionFormatting::TextEntities(entities)) = &option.formatting {
            let mut boundaries = vec![0];
            let mut offset = 0;
            for ch in option.text.chars() {
                offset += ch.len_utf16();
                boundaries.push(offset);
            }
            for entity in entities {
                if !matches!(entity.kind, MessageEntityKind::CustomEmoji { .. })
                    || entity.length == 0
                    || !boundaries.contains(&entity.offset)
                    || entity
                        .offset
                        .checked_add(entity.length)
                        .is_none_or(|end| !boundaries.contains(&end))
                {
                    return Err(InvalidRequest::new(
                        "Poll option entities must be custom emoji with valid UTF-16 boundaries",
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_poll(p: &SendPoll) -> Result<(), InvalidRequest> {
    if !(1..=300).contains(&p.question.chars().count())
        || !(2..=12).contains(&p.options.len())
        || p.options
            .iter()
            .any(|option| !(1..=100).contains(&option.text.chars().count()))
    {
        return Err(InvalidRequest::new(
            "Poll requires a 1-300 character question and 2-12 options of 1-100 characters",
        ));
    }
    if p.type_ == Some(PollType::Quiz) {
        if p.correct_option_id.is_none_or(|id| usize::from(id) >= p.options.len())
            || p.allows_multiple_answers == Some(true)
        {
            return Err(InvalidRequest::new("Quiz requires exactly one valid correct option"));
        }
    } else if p.correct_option_id.is_some() || p.explanation.is_some() {
        return Err(InvalidRequest::new(
            "Only quiz polls support a correct option and explanation",
        ));
    }
    if p.explanation
        .as_ref()
        .is_some_and(|value| value.chars().count() > 200 || value.bytes().filter(|b| *b == b'\n').count() > 2)
    {
        return Err(InvalidRequest::new(
            "Quiz explanation exceeds 200 characters or two line feeds",
        ));
    }
    if p.open_period.is_some_and(|value| !(5..=600).contains(&value)) {
        return Err(InvalidRequest::new("Poll open period must be 5 to 600 seconds"));
    }
    if let Some(close_date) = p.close_date {
        if p.open_period.is_some() {
            return Err(InvalidRequest::new(
                "Poll close date and open period are mutually exclusive",
            ));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| InvalidRequest::new("System time is before the Unix epoch"))?
            .as_secs();
        let seconds =
            u64::try_from(close_date.timestamp()).map_err(|_| InvalidRequest::new("Invalid poll close date"))?;
        if !(5..=600).contains(&seconds.saturating_sub(now)) {
            return Err(InvalidRequest::new(
                "Poll close date must be 5 to 600 seconds in the future",
            ));
        }
    }
    validate_options(&p.options)?;
    let business = p.business_connection_id.is_some();
    if business && p.reply_markup.is_some() {
        return Err(InvalidRequest::new("Business polls do not support reply markup"));
    }
    crate::request::validate_business_reply(business, p.reply_parameters.as_ref())?;
    crate::keyboard::validate_markup(p.reply_markup.as_ref(), business)
}

pub(crate) fn validate_poll_stop(p: &StopPoll) -> Result<(), InvalidRequest> {
    if p.message_id.0 <= 0 {
        return Err(InvalidRequest::new("Stopping a poll requires a positive message ID"));
    }
    if let Some(markup) = &p.reply_markup {
        crate::keyboard::validate_inline_markup(markup, p.business_connection_id.is_some())?;
    }
    Ok(())
}
