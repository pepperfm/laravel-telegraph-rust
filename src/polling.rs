use crate::{Error, InvalidRequest, OperationResult, PendingRequest, Telegraph};
use std::{
    future::{Future, IntoFuture, poll_fn},
    panic::{AssertUnwindSafe, catch_unwind},
    task::Poll,
    time::Duration,
};
use teloxide_core::{
    payloads::*,
    requests::{HasPayload, JsonRequest, MultipartRequest, Requester},
    types::{AllowedUpdate, PreCheckoutQueryId, Update},
};
use url::Url;

impl Telegraph {
    /// Build a webhook registration request. Dropping queued updates is opt-in.
    pub fn set_webhook(
        &self,
        url: Url,
        secret: &str,
    ) -> Result<PendingRequest<MultipartRequest<SetWebhook>>, InvalidRequest> {
        if url.scheme() != "https" || url.host_str().is_none() {
            return Err(InvalidRequest::new("Webhook URL must use HTTPS"));
        }
        if !crate::webhook::valid_secret(secret) {
            return Err(InvalidRequest::new("Invalid webhook secret"));
        }
        Ok(
            PendingRequest::new(self.sdk().set_webhook(url).secret_token(secret)).validate_with(|req| {
                if req
                    .payload_ref()
                    .max_connections
                    .is_some_and(|count| !(1..=100).contains(&count))
                {
                    return Err(InvalidRequest::new("Webhook max connections must be 1 to 100"));
                }
                Ok(())
            }),
        )
    }

    pub fn webhook_info(&self) -> PendingRequest<JsonRequest<GetWebhookInfo>> {
        PendingRequest::new(self.sdk().get_webhook_info())
    }

    pub fn delete_webhook_request(&self) -> PendingRequest<JsonRequest<DeleteWebhook>> {
        PendingRequest::new(self.sdk().delete_webhook())
    }

    /// A typed outbound API answer; not a synchronous webhook HTTP response.
    pub fn answer_pre_checkout(
        &self,
        id: PreCheckoutQueryId,
        ok: bool,
    ) -> PendingRequest<JsonRequest<AnswerPreCheckoutQuery>> {
        PendingRequest::new(self.sdk().answer_pre_checkout_query(id, ok)).validate_with(|req| {
            let p = req.payload_ref();
            if p.pre_checkout_query_id.0.is_empty()
                || (p.ok && p.error_message.is_some())
                || (!p.ok && p.error_message.as_ref().is_none_or(|m| m.trim().is_empty()))
            {
                return Err(InvalidRequest::new(
                    "Pre-checkout answer requires an ID and error text only when rejected",
                ));
            }
            Ok(())
        })
    }

    /// Declare the actual total HTTP timeout of a caller-configured Bot client.
    /// This does not change the SDK client or its timeout.
    pub fn with_polling_http_timeout(mut self, deadline: Duration) -> Self {
        self.polling_http_timeout = Some(deadline);
        self
    }

    /// Fetch one native batch. The caller owns offsets, retries and cancellation.
    pub fn poll_updates(&self) -> PollRequest {
        PollRequest {
            client: self.clone(),
            request: self.sdk().get_updates(),
        }
    }
}

/// A single polling request with an explicit webhook conflict preflight.
/// No automatic webhook deletion, durable offset, global worker or retry loop.
#[must_use]
pub struct PollRequest {
    client: Telegraph,
    request: JsonRequest<GetUpdates>,
}

impl PollRequest {
    /// Telegram treats negative offsets as discarding older queued updates.
    pub fn offset(mut self, offset: i32) -> Self {
        self.request = self.request.offset(offset);
        self
    }
    pub fn limit(mut self, count: u8) -> Self {
        self.request = self.request.limit(count);
        self
    }
    pub fn timeout(mut self, seconds: u32) -> Self {
        self.request = self.request.timeout(seconds);
        self
    }
    pub fn allowed_updates(mut self, updates: impl IntoIterator<Item = AllowedUpdate>) -> Self {
        self.request = self.request.allowed_updates(updates);
        self
    }
    pub async fn send(self) -> OperationResult<Vec<Update>> {
        let p = self.request.payload_ref();
        if p.limit.is_some_and(|count| !(1..=100).contains(&count)) {
            return Err(InvalidRequest::new("Polling limit must be 1 to 100").into());
        }
        if let Some(seconds) = p.timeout.filter(|seconds| *seconds > 0) {
            let required = Duration::from_secs(u64::from(seconds) + 5);
            if self
                .client
                .polling_http_timeout
                .is_none_or(|deadline| deadline < required)
            {
                return Err(InvalidRequest::new(
                    "Polling timeout requires a known HTTP deadline with five seconds of headroom",
                )
                .into());
            }
        }
        if self.client.webhook_info().send().await?.url.is_some() {
            return Err(InvalidRequest::new("Cannot poll while a webhook is configured").into());
        }
        // Telegram also rejects races where a webhook is installed after the preflight.
        // Contain SDK deserializer unwinds without spawning a detached task.
        // Cancellation still drops the underlying request future.
        let mut future = std::pin::pin!(self.request.into_future());
        let mut updates = poll_fn(|cx| match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx))) {
            Ok(result) => result.map(Ok),
            Err(_) => Poll::Ready(Err(Error::InvalidResponse)),
        })
        .await?
        .map_err(Error::from)?;
        updates.iter_mut().for_each(crate::inbound::normalize_polled_update);
        if updates.iter().any(|update| {
            matches!(&update.kind, teloxide_core::types::UpdateKind::Error(_))
                && !crate::inbound::is_unknown_sdk_error(update)
        }) {
            return Err(Error::InvalidResponse.into());
        }
        Ok(updates)
    }
}
