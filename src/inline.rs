use crate::{InvalidRequest, PendingRequest, Telegraph, keyboard::SpecialButton};
use std::collections::HashSet;
use teloxide_core::{
    payloads::AnswerInlineQuery,
    requests::{JsonRequest, Requester},
    types::*,
};

impl Telegraph {
    pub fn answer_inline_query(
        &self,
        id: InlineQueryId,
        results: impl IntoIterator<Item = InlineQueryResult>,
    ) -> PendingRequest<JsonRequest<AnswerInlineQuery>> {
        PendingRequest::new(self.sdk().answer_inline_query(id, results)).validate_inline_answer()
    }
}

pub(crate) fn validate_answer(payload: &AnswerInlineQuery) -> Result<(), InvalidRequest> {
    if payload.inline_query_id.0.is_empty() || payload.results.len() > 50 {
        return Err(InvalidRequest::new(
            "Inline answers require a query ID and at most 50 results",
        ));
    }
    if payload.next_offset.as_ref().is_some_and(|offset| offset.len() > 64) {
        return Err(InvalidRequest::new("Inline offset cannot exceed 64 bytes"));
    }
    if let Some(button) = &payload.button {
        if button.text.trim().is_empty() {
            return Err(InvalidRequest::new("Inline result button label cannot be empty"));
        }
        match &button.kind {
            InlineQueryResultsButtonKind::StartParameter(value)
                if !(1..=64).contains(&value.len())
                    || !value
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')) =>
            {
                return Err(InvalidRequest::new("Invalid inline start parameter"));
            }
            InlineQueryResultsButtonKind::WebApp(info)
                if info.url.scheme() != "https" || info.url.host_str().is_none() =>
            {
                return Err(InvalidRequest::new("Inline Web App requires HTTPS"));
            }
            _ => {}
        }
    }
    let mut ids = HashSet::new();
    for result in &payload.results {
        let (id, markup, content) = result_fields(result);
        if !(1..=64).contains(&id.len()) || !ids.insert(id) {
            return Err(InvalidRequest::new(
                "Inline result IDs must be unique and contain 1 to 64 bytes",
            ));
        }
        let special = match content {
            Some(InputMessageContent::Invoice(invoice)) => {
                crate::payment::validate_inline_invoice(invoice)?;
                Some(SpecialButton::Pay)
            }
            _ if matches!(result, InlineQueryResult::Game(_)) => Some(SpecialButton::Game),
            _ => None,
        };
        if let Some(markup) = markup {
            if let Some(special) = special {
                crate::keyboard::validate_special_markup(markup, special)?;
            } else {
                crate::keyboard::validate_inline_markup(markup, false)?;
            }
            if markup
                .inline_keyboard
                .iter()
                .flatten()
                .any(|button| matches!(button.kind, InlineKeyboardButtonKind::WebApp(_)))
            {
                return Err(InvalidRequest::new(
                    "Web App keyboard buttons are not supported in inline results",
                ));
            }
        }
        if let InlineQueryResult::Game(game) = result
            && game.game_short_name.trim().is_empty()
        {
            return Err(InvalidRequest::new("Game short name cannot be empty"));
        }
    }
    Ok(())
}

fn result_fields(result: &InlineQueryResult) -> (&str, Option<&InlineKeyboardMarkup>, Option<&InputMessageContent>) {
    macro_rules! fields {
        ($($variant:ident),+ $(,)?) => {
            match result {
                InlineQueryResult::Article(value) => (&value.id, value.reply_markup.as_ref(), Some(&value.input_message_content)),
                InlineQueryResult::Game(value) => (&value.id, value.reply_markup.as_ref(), None),
                $(InlineQueryResult::$variant(value) => (&value.id, value.reply_markup.as_ref(), value.input_message_content.as_ref()),)+
            }
        }
    }
    fields!(
        Audio,
        CachedAudio,
        Contact,
        Document,
        CachedDocument,
        Gif,
        CachedGif,
        Location,
        Mpeg4Gif,
        CachedMpeg4Gif,
        Photo,
        CachedPhoto,
        CachedSticker,
        Venue,
        Video,
        CachedVideo,
        Voice,
        CachedVoice
    )
}
