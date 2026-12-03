use crate::{
    Chat, InvalidRequest, PendingRequest, ScopedChat, Telegraph,
    keyboard::{SpecialButton, validate_special_markup},
};
use std::collections::HashSet;
use teloxide_core::{
    payloads::*,
    requests::{JsonRequest, Requester},
    types::*,
};

impl Chat {
    pub fn invoice(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = LabeledPrice>,
    ) -> PendingRequest<JsonRequest<SendInvoice>> {
        PendingRequest::new(
            self.client
                .sdk()
                .send_invoice(self.id(), title, description, payload, currency, prices),
        )
        .validate_invoice()
    }

    pub fn game(&self, name: impl Into<String>) -> PendingRequest<JsonRequest<SendGame>> {
        ScopedChat::new(self.clone()).game(name)
    }

    // The pinned SDK accepts u32, not the full signed Telegram ChatId.
    pub fn set_game_score(
        &self,
        message: MessageId,
        user: UserId,
        score: u64,
    ) -> Result<PendingRequest<JsonRequest<SetGameScore>>, InvalidRequest> {
        let chat = u32::try_from(self.id().0)
            .map_err(|_| InvalidRequest::new("SDK game score endpoint requires a positive u32 chat ID"))?;
        if chat == 0 || message.0 <= 0 || user.0 == 0 {
            return Err(InvalidRequest::new(
                "Game score requires valid chat, message and user IDs",
            ));
        }
        Ok(PendingRequest::new(
            self.client.sdk().set_game_score(user, score, chat, message),
        ))
    }
}

impl ScopedChat {
    pub fn invoice(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = LabeledPrice>,
    ) -> Result<PendingRequest<JsonRequest<SendInvoice>>, InvalidRequest> {
        if self.business.is_some() {
            return Err(InvalidRequest::new("SendInvoice does not accept a business connection"));
        }
        let mut req = self
            .chat
            .client
            .sdk()
            .send_invoice(self.id(), title, description, payload, currency, prices);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        Ok(PendingRequest::new(req).validate_invoice())
    }

    pub fn game(&self, name: impl Into<String>) -> PendingRequest<JsonRequest<SendGame>> {
        let mut req = self.chat.client.sdk().send_game(self.id(), name);
        if let Some(thread) = self.thread {
            req = req.message_thread_id(thread);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        PendingRequest::new(req).validate_game()
    }
}

impl Telegraph {
    pub fn invoice_link(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = LabeledPrice>,
    ) -> PendingRequest<JsonRequest<CreateInvoiceLink>> {
        PendingRequest::new(
            self.sdk()
                .create_invoice_link(title, description, payload, currency, prices),
        )
        .validate_invoice_link()
    }

    pub fn answer_shipping(&self, id: ShippingQueryId, ok: bool) -> PendingRequest<JsonRequest<AnswerShippingQuery>> {
        PendingRequest::new(self.sdk().answer_shipping_query(id, ok)).validate_shipping()
    }

    /// The caller must authorize the refund and verify the original payment.
    pub fn refund_star_payment(
        &self,
        user: UserId,
        charge: TelegramTransactionId,
    ) -> Result<PendingRequest<JsonRequest<RefundStarPayment>>, InvalidRequest> {
        if user.0 == 0 || charge.0.trim().is_empty() {
            return Err(InvalidRequest::new("Refund requires a user and payment charge ID"));
        }
        Ok(PendingRequest::new(self.sdk().refund_star_payment(user, charge)))
    }

    pub fn set_inline_game_score(
        &self,
        id: impl Into<String>,
        user: UserId,
        score: u64,
    ) -> Result<PendingRequest<JsonRequest<SetGameScoreInline>>, InvalidRequest> {
        let id = id.into();
        if id.trim().is_empty() || user.0 == 0 {
            return Err(InvalidRequest::new("Inline game score requires a message and user ID"));
        }
        Ok(PendingRequest::new(self.sdk().set_game_score_inline(user, score, id)))
    }
}

fn total_price(prices: &[LabeledPrice]) -> Result<u64, InvalidRequest> {
    if prices.is_empty() || prices.iter().any(|price| price.label.trim().is_empty()) {
        return Err(InvalidRequest::new("Prices require non-empty labeled amounts"));
    }
    prices.iter().try_fold(0_u64, |sum, price| {
        sum.checked_add(u64::from(price.amount))
            .ok_or_else(|| InvalidRequest::new("Price total overflow"))
    })
}

fn validate_invoice_fields(
    title: &str,
    description: &str,
    payload: &str,
    currency: &str,
    prices: &[LabeledPrice],
    provider: Option<&str>,
) -> Result<(), InvalidRequest> {
    if !(1..=32).contains(&title.chars().count())
        || !(1..=255).contains(&description.chars().count())
        || !(1..=128).contains(&payload.len())
    {
        return Err(InvalidRequest::new(
            "Invoice title, description or payload length is invalid",
        ));
    }
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) || total_price(prices)? == 0 {
        return Err(InvalidRequest::new(
            "Invoice requires an uppercase currency code and a positive total",
        ));
    }
    if currency == "XTR" {
        if prices.len() != 1 || provider.is_some_and(|value| !value.is_empty()) {
            return Err(InvalidRequest::new(
                "Stars invoices require one price and no payment provider",
            ));
        }
    } else if provider.is_none_or(|value| value.trim().is_empty()) {
        return Err(InvalidRequest::new("Non-Stars invoices require a payment provider"));
    }
    Ok(())
}

fn validate_tips(max: Option<u32>, suggested: Option<&[u32]>) -> Result<(), InvalidRequest> {
    if let Some(values) = suggested
        && (values.len() > 4
            || values.iter().any(|v| *v == 0 || *v > max.unwrap_or(0))
            || values.windows(2).any(|pair| pair[0] >= pair[1]))
    {
        return Err(InvalidRequest::new(
            "Suggested tips must be positive, increasing and within the maximum",
        ));
    }
    Ok(())
}

macro_rules! invoice_common {
    ($p:ident) => {{
        validate_invoice_fields(
            &$p.title,
            &$p.description,
            &$p.payload,
            &$p.currency,
            &$p.prices,
            $p.provider_token.as_deref(),
        )?;
        validate_tips($p.max_tip_amount, $p.suggested_tip_amounts.as_deref())?;
        if $p.currency == "XTR"
            && ($p.max_tip_amount.is_some_and(|v| v > 0)
                || $p.suggested_tip_amounts.as_ref().is_some_and(|v| !v.is_empty())
                || [
                    $p.need_name,
                    $p.need_phone_number,
                    $p.need_email,
                    $p.need_shipping_address,
                    $p.send_phone_number_to_provider,
                    $p.send_email_to_provider,
                    $p.is_flexible,
                ]
                .contains(&Some(true)))
        {
            return Err(InvalidRequest::new(
                "Stars invoices do not support tips, contact details or shipping",
            ));
        }
    }};
}

pub(crate) fn validate_inline_invoice(p: &InputMessageContentInvoice) -> Result<(), InvalidRequest> {
    invoice_common!(p);
    Ok(())
}

pub(crate) fn validate_invoice(p: &SendInvoice) -> Result<(), InvalidRequest> {
    invoice_common!(p);
    crate::request::validate_business_reply(false, p.reply_parameters.as_ref())?;
    if let Some(markup) = &p.reply_markup {
        validate_special_markup(markup, SpecialButton::Pay)?;
    }
    Ok(())
}

pub(crate) fn validate_invoice_link(p: &CreateInvoiceLink) -> Result<(), InvalidRequest> {
    invoice_common!(p);
    if p.business_connection_id.is_some() && p.currency != "XTR" {
        return Err(InvalidRequest::new("Business invoice links require Stars"));
    }
    if p.subscription_period
        .is_some_and(|period| period.seconds() != 2_592_000 || p.currency != "XTR" || p.prices[0].amount > 10_000)
    {
        return Err(InvalidRequest::new(
            "Stars subscription requires 30 days and at most 10000 Stars",
        ));
    }
    Ok(())
}

pub(crate) fn validate_game(p: &SendGame) -> Result<(), InvalidRequest> {
    if p.game_short_name.trim().is_empty() {
        return Err(InvalidRequest::new("Game short name cannot be empty"));
    }
    let business = p.business_connection_id.is_some();
    crate::request::validate_business_reply(business, p.reply_parameters.as_ref())?;
    match &p.reply_markup {
        None => Ok(()),
        Some(ReplyMarkup::InlineKeyboard(markup)) if !business => validate_special_markup(markup, SpecialButton::Game),
        _ => Err(InvalidRequest::new(
            "Game requires inline markup and no markup for business messages",
        )),
    }
}

pub(crate) fn validate_shipping(p: &AnswerShippingQuery) -> Result<(), InvalidRequest> {
    if p.shipping_query_id.0.is_empty() {
        return Err(InvalidRequest::new("Shipping query ID cannot be empty"));
    }
    if !p.ok {
        if p.shipping_options.is_some() || p.error_message.as_ref().is_none_or(|m| m.trim().is_empty()) {
            return Err(InvalidRequest::new(
                "Rejected shipping requires error text and no options",
            ));
        }
        return Ok(());
    }
    let Some(options) = &p.shipping_options else {
        return Err(InvalidRequest::new("Accepted shipping requires options"));
    };
    if p.error_message.is_some() || options.is_empty() {
        return Err(InvalidRequest::new(
            "Accepted shipping requires options and no error text",
        ));
    }
    let mut ids = HashSet::new();
    for option in options {
        if option.id.trim().is_empty() || option.title.trim().is_empty() || !ids.insert(&option.id) {
            return Err(InvalidRequest::new("Shipping options require unique IDs and titles"));
        }
        total_price(&option.prices)?;
    }
    Ok(())
}
