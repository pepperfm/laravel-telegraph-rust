# Implementation inventory and SDK capability notes

[Previous: Upgrade](upgrade.md) · [Back to README](../README.md)

**Current contract:** [capability scope](capabilities.md) supersedes historical pending/blocked labels below. SDK gaps are approved release exclusions as of 2026-12-03. The inventory is retained as research and implementation evidence, not an obligation to clone PHP or Telegram itself.

## Framework compatibility (Telegraph 1.3.0, 2026-12-27)

Tested with Laravel Rust and Queue 0.7.0, Rust/Cargo 1.100.1, teloxide-core 0.13.0 and reqwest 0.12.28. Local tests cover PostgreSQL, database and Redis workers, the consumer CLI and simulated Telegram responses. Live Telegram and mixed-version deployments remain unverified.

## Framework compatibility (Telegraph 1.2.0, 2026-12-11)

Laravel Rust and Queue 0.3.0, Rust/Cargo 1.100.1 (aarch64-apple-darwin), teloxide-core 0.13.0 and reqwest 0.12.28. Full local gate passed on the updated dependency graph before the package version bump: fmt, check, strict Clippy, isolated PostgreSQL and Redis integration, independent consumer and CLI, doctests and build. The opt-in migration changes only the transaction type. No existing mixed-version queues, SQS runtime, live Telegram or production deployment were verified.

## Framework compatibility (Telegraph 1.1.0 candidate, 2026-12-04)

This matrix supersedes framework-version statements in the historical milestone inventory below. Manifest requirements are not a claim that every patch release has been tested.

| Telegraph | Laravel Rust / Queue | Result |
|---|---|---|
| 1.0.1 | 0.1.4 / 0.1.4 | Historical release baseline; local fmt/check/strict Clippy and disposable PostgreSQL/Redis suite rerun successfully |
| 1.0.1 (registry archive) | 0.1.6 / 0.1.6 | Independent provider-registration compile probe passed; runtime suite not rerun at 0.1.6 |
| 1.0.1 (registry archive) | 0.2.0 consumer, 0.1.6 adapter | Incompatible: E0277 reproduced; distinct framework/core/queue identities |
| 1.1.0 (candidate) | 0.2.0 / 0.2.0 | Full local gates, PostgreSQL and Redis queue integration, independent consumer and CLI |
| 1.1.0 (candidate) | 0.2.0 with PostgreSQL, Redis, SQS | Independent provider-registration compile-only probe passed; no SQS runtime claim |

The root and independent consumer lockfiles resolve a single identity for every Laravel Rust component, including the core, database, queue and macro crates. The regression guard rejects the actual split graph from the negative probe, checks the host-target resolved graph before services start, and permits the intentional reqwest 0.12.28 and 0.13.5 pair. Laravel 0.2 also changes its transitive multer dependency to 4.0.0-rc.1; the SDK remains teloxide-core 0.13.0. Rust/Cargo 1.100.1, aarch64-apple-darwin; declared MSRV 1.99 is not an exact-toolchain test.

The only runtime-source change is module-level declaration of the opt-in package migrations in provider.rs. Migration names, SQL, Telegraph-owned public signatures, native notification delivery semantics, explicit writer reads, SDK transport and security contracts are retained. Public types tied to Laravel change identity with the framework; this is a breaking dependency change. Pin older consumers to the previous release. New native queue tables use the composite (queue, id) index; the test fixture exercises native migration twice and a real disposable database worker. Existing manual queue schema remains supported by the legacy test with both database and Redis workers.

The upstream queue payload source, notification source and notification macro implementation have no differences between 0.1.6 and 0.2.0 in the inspected registry sources. That is source evidence, not proof of safe live mixed-version workers or old in-flight job consumption. Drain queues before an unverified upgrade. Physical read replicas, exact MSRV compiler, live Telegram, production applications, and SQS runtime are not verified. See [installation](installation.md) and [upgrade](upgrade.md).

Historical research reference: DefStudio Telegraph v1.73.0, revision `805168482dd754126d89eefb2ee4c397aaa3a63b` (Composer lock and installed source checked). This is a pinned comparison baseline, not a claim about the latest version. Rust baseline: 0.1.0, teloxide-core 0.13.0, Laravel Rust and laravel-rust-queue 0.1.4.

Historical implementation evidence, not a public compatibility contract. The latest entries supersede earlier milestone statuses.

## Status and evidence

- **Baseline equivalent:** an existing Rust entry point covers the listed basic scenario, not necessarily every option or PHP alias. Existing HTTP tests: `tests/telegram.rs`; model/webhook/queue fixtures: `tests/laravel.rs`, `tests/sp_compat.rs`.
- **Pending:** listed for implementation or semantic-equivalence review, not claimed supported. DTO and PHP-specific helpers are assessed against native SDK types or documented exclusions; no duplicate SDK.
- **Blocked candidate:** rich messages and button styles are not present in the inspected SDK version. Confirm and obtain a decision before implementing or excluding. No dependency upgrade is authorized by this inventory.
- **SDK-only:** native SDK operations are available through `Telegraph::sdk()`; this alone does not count as a Telegraph wrapper.

## Baseline Rust entry points

| Capability | Existing API | Evidence |
|---|---|---|
| Message and photo | Chat::message/html/markdown, MessageRequest::photo/parse_mode/reply_to/remove_reply_keyboard/send | tests/telegram.rs |
| Direct media and actions | Chat::document/sticker/delete_message/chat_action | tests/telegram.rs |
| Bot/chat Mini App menu | Telegraph::set_menu_button, Chat::set_menu_button, MenuRequest::web_app | tests/telegram.rs |
| Authenticated webhook and commands | Telegraph::register_webhook/delete_webhook, WebhookContext, parse_command, receive_webhook, TelegraphServiceProvider::with_webhook | tests/telegram.rs; tests/laravel.rs |
| Model metadata, registration and credentials | TelegraphBot::register/client, TelegraphChat::client, opt-in migrations | tests/laravel.rs; tests/sp_compat.rs |
| Notification channel | TelegraphRoute, TelegraphMessage, TelegraphChannel, DeliveryFailure | tests/sp_compat.rs; src/notification.rs unit tests |

## Source inventory

Each file is listed once; public methods and protected handler hooks are inventoried. Pending symbols include DTO accessors and aliases, which may be native equivalents rather than new wrapper methods. Exact behavior, native type and tests are reconciled during the indicated milestone.

| Upstream source | Milestone | Public/protected handler symbols | Baseline equivalent (partial unless stated) |
|---|---|---|---|
| `Client/TelegraphResponse.php` | M1/M8 | `fromResponse`, `telegraphOk`, `telegraphError`, `telegraphMessageId`, `dump`, `dd` | Pending review |
| `Commands/CreateNewBotCommand.php` | M7 | `handle` | Pending review |
| `Commands/CreateNewChatCommand.php` | M7 | `handle` | Pending review |
| `Commands/GetTelegramWebhookDebugInfoCommand.php` | M7 | `handle` | Pending review |
| `Commands/SetTelegramWebhookCommand.php` | M7 | `handle` | Pending review |
| `Commands/UnsetTelegramWebhookCommand.php` | M7 | `handle` | Pending review |
| `Concerns/AnswersInlineQueries.php` | M6 | `answerInlineQuery`, `cache`, `personal`, `nextOffset`, `offertToSwitchToPrivateMessage` | Pending review |
| `Concerns/BuildsFromTelegraphClass.php` | M8 | `makeFrom` | Pending review |
| `Concerns/CallTraitsMethods.php` | M8 | (type, constants, or inherited API) | Pending review |
| `Concerns/ComposesMessages.php` | M1 | `message`, `html`, `markdown`, `markdownV2`, `reply`, `protected`, `silent`, `withoutPreview`, `edit`, `deleteMessage`, `deleteMessages`, `readBusinessMessage`, `deleteBusinessMessages`, `pinMessage`, `unpinMessage`, `unpinAllMessages`, `forwardMessage`, `copyMessage` | `message` → `Chat::message`; `html` → `Chat::html`; `markdown` → `Chat::markdown`; `reply` → `MessageRequest::reply_to`; `deleteMessage` → `Chat::delete_message` |
| `Concerns/CreatesScopedPayloads.php` | M6 | `poll`, `quiz`, `invoice`, `game`, `richMessage` | Pending review |
| `Concerns/FakesRequests.php` | M7 | `reset`, `__construct`, `getStatusCode`, `getProtocolVersion`, `withProtocolVersion`, `getHeaders`, `hasHeader`, `getHeader`, `getHeaderLine`, `withHeader`, `withAddedHeader`, `withoutHeader`, `getBody`, `withBody`, `store`, `dumpSentData`, `assertSentData`, `assertNotSentData` | Pending review |
| `Concerns/HasBotsAndChats.php` | M3/M4 | `bot`, `chat`, `leaveChat`, `createForumTopic`, `editForumTopic`, `closeForumTopic`, `reopenForumTopic`, `deleteForumTopic`, `botInfo`, `botUpdates`, `chatAction`, `setTitle`, `setDescription`, `setChatPhoto`, `setMessageReaction`, `reactWithEmoji`, `reactWithCustomEmoji`, `deleteChatPhoto`, `chatInfo`, `setChatMenuButton`, `chatMenuButton`, `generateChatPrimaryInviteLink`, `createChatInviteLink`, `expire`, `name`, `memberLimit`, `withJoinRequest`, `editChatInviteLink`, `revokeChatInviteLink`, `chatMemberCount`, `chatMember`, `chatAdministrators`, `setChatPermissions`, `banChatMember`, `until`, `andRevokeMessages`, `unbanChatMember`, `restrictChatMember`, `promoteChatMember`, `demoteChatMember`, `approveChatJoinRequest`, `declineChatJoinRequest` | `chat` → `Telegraph::chat`; `chatAction` → `Chat::chat_action` |
| `Concerns/HasEndpoints.php` | M8 | (type, constants, or inherited API) | Pending review |
| `Concerns/HasStorage.php` | M5 | `storage` | Pending review |
| `Concerns/InteractWithPrivileges.php` | M4 | `privilegesFromArray`, `canBeEdited`, `canChangeInfo`, `canInviteUsers`, `canManageChat`, `canManageTopics`, `canManageVideoChats`, `canManageVoiceChats`, `canManageDirectMessages`, `canRestrictMembers`, `canPromoteMembers`, `canPostMessages`, `canEditMessages`, `canDeleteMessages`, `canPinMessages`, `canPostStories`, `canEditStories`, `canDeleteStories`, `canSendMessages`, `canSendMediaMessages`, `canSendAudios`, `canSendDocuments`, `canSendPhotos`, `canSendVideos`, `canSendVideoNotes`, `canSendVoiceNotes`, `canSendPolls`, `canSendOtherMessages`, `canAddWebPagePreviews`, `privilegesToArray` | Pending review |
| `Concerns/InteractWithUsers.php` | M4 | `userProfilePhotos` | Pending review |
| `Concerns/InteractsWithCommands.php` | M4 | `getRegisteredCommands`, `registerBotCommands`, `unregisterBotCommands` | Pending review |
| `Concerns/InteractsWithPayments.php` | M6 | `refundStarPayment` | Pending review |
| `Concerns/InteractsWithTelegram.php` | M7 | `setUrl`, `setBaseUrl`, `setHttpProxy`, `getUrl`, `getFilesUrl`, `getApiUrl`, `toArray` | Pending review |
| `Concerns/InteractsWithWebhooks.php` | M3/M6 | `registerWebhook`, `unregisterWebhook`, `getWebhookDebugInfo`, `replyWebhook`, `answerPreCheckoutQuery` | `registerWebhook` → `Telegraph::register_webhook (basic options)`; `unregisterWebhook` → `Telegraph::delete_webhook` |
| `Concerns/ManagesKeyboards.php` | M2 | `keyboard`, `replyKeyboard`, `forceReply`, `removeReplyKeyboard`, `replaceKeyboard`, `deleteKeyboard` | `removeReplyKeyboard` → `MessageRequest::remove_reply_keyboard` |
| `Concerns/SendsAttachments.php` | M1 | `preprocessDataSendsAttachments`, `editCaption`, `editMedia`, `location`, `contact`, `voice`, `animation`, `video`, `videoNote`, `audio`, `document`, `withoutContentTypeDetection`, `thumbnail`, `photo`, `mediaGroup`, `dice`, `sticker`, `venue` | `photo` → `MessageRequest::photo`; `document` → `Chat::document`; `sticker` → `Chat::sticker` |
| `Concerns/SendsPolls.php` | M6 | `option`, `options`, `disableAnonymous`, `validUntil` | Pending review |
| `Concerns/StoresFiles.php` | M5 | `getFileInfo`, `store` | Pending review |
| `Contracts/Downloadable.php` | M5/M6 | `id` | Pending review |
| `Contracts/RichBlockItem.php` | M5/M6 | `fromArray`, `type` | Pending review |
| `Contracts/RichTextItem.php` | M5/M6 | `fromData`, `type`, `build` | Pending review |
| `Contracts/Storable.php` | M5/M6 | `storage`, `storageKey` | Pending review |
| `Contracts/StorageDriver.php` | M5/M6 | `__construct`, `set`, `get`, `forget` | Pending review |
| `Controllers/WebhookController.php` | M3 | `handle` | Pending review |
| `DTO/Animation.php` | M1/M3/M5 | `fromArray`, `id`, `width`, `height`, `duration`, `filesize`, `filename`, `mimeType`, `toArray` | Pending review |
| `DTO/Attachment.php` | M1/M3/M5 | `__construct`, `path`, `local`, `contents`, `filename`, `toArray` | Pending review |
| `DTO/Audio.php` | M1/M3/M5 | `fromArray`, `id`, `duration`, `title`, `filename`, `mimeType`, `filesize`, `toArray` | Pending review |
| `DTO/CallbackQuery.php` | M3/M4 | `fromArray`, `id`, `from`, `message`, `data`, `toArray` | Pending review |
| `DTO/Chat.php` | M1/M3/M5 | `fromArray`, `id`, `type`, `title`, `username`, `firstName`, `lastName`, `isForum`, `isDirectMessages`, `toArray` | Pending review |
| `DTO/ChatInviteLink.php` | M1/M3/M5 | `fromArray`, `inviteLink`, `creator`, `createsJoinRequest`, `isPrimary`, `isRevoked`, `name`, `expireDate`, `memberLimit`, `pendingJoinRequestsCount`, `subscriptionPeriod`, `subscriptionPrice`, `toArray` | Pending review |
| `DTO/ChatJoinRequest.php` | M3/M4 | `fromArray`, `userChatId`, `date`, `bio`, `inviteLink`, `chat`, `from`, `toArray` | Pending review |
| `DTO/ChatMember.php` | M3/M4 | `fromArray`, `status`, `user`, `isAnonymous`, `isMember`, `customTitle`, `untilDate`, `is_member`, `custom_title`, `until_date`, `toArray` | Pending review |
| `DTO/ChatMemberUpdate.php` | M3/M4 | `fromArray`, `date`, `chat`, `from`, `previous`, `new`, `inviteLink`, `viaJoinRequest`, `viaChatFolderInviteLink`, `toArray` | Pending review |
| `DTO/Contact.php` | M1/M3/M5 | `fromArray`, `phoneNumber`, `firstName`, `lastName`, `userId`, `vcard`, `toArray` | Pending review |
| `DTO/Document.php` | M1/M3/M5 | `fromArray`, `id`, `filename`, `mimeType`, `filesize`, `toArray` | Pending review |
| `DTO/Entity.php` | M1/M3/M5 | `fromArray`, `type`, `offset`, `length`, `url`, `user`, `language`, `customEmojiId`, `toArray` | Pending review |
| `DTO/Factories/RichBlockFactory.php` | M6 | `fromArray` | Pending review |
| `DTO/Factories/RichTextFactory.php` | M6 | `fromData` | Pending review |
| `DTO/Game.php` | M6 | `fromArray`, `title`, `description`, `text`, `animation`, `photos`, `entities`, `toArray` | Pending review |
| `DTO/Giveaway.php` | M1/M3/M5 | `fromArray`, `chats`, `winnersSelectionDate`, `winnerCount`, `onlyNewMembers`, `hasPublicWinners`, `prizeDescription`, `countryCodes`, `prizeStarCount`, `premiumSubscriptionMonthCount`, `toArray` | Pending review |
| `DTO/InlineQuery.php` | M6 | `fromArray`, `id`, `query`, `from`, `offset`, `chatType`, `location`, `toArray` | Pending review |
| `DTO/InlineQueryResult.php` | M6 | `keyboard`, `toArray` | Pending review |
| `DTO/InlineQueryResultArticle.php` | M6 | `make`, `url`, `description`, `thumbUrl`, `thumbWidth`, `thumbHeight`, `hideUrl`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultAudio.php` | M6 | `make`, `caption`, `performer`, `duration`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultContact.php` | M6 | `make`, `thumbWidth`, `thumbHeight`, `lastName`, `vcard`, `thumbUrl`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultDocument.php` | M6 | `make`, `caption`, `description`, `thumbUrl`, `thumbWidth`, `thumbHeight`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultGif.php` | M6 | `make`, `width`, `height`, `duration`, `title`, `caption`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultLocation.php` | M6 | `make`, `thumbUrl`, `livePeriod`, `heading`, `proximityAlertRadius`, `thumbWidth`, `thumbHeight`, `horizontalAccuracy`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultMpeg4Gif.php` | M6 | `make`, `mpeg4Width`, `mpeg4Height`, `mpeg4Duration`, `thumbMimeType`, `title`, `caption`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultPhoto.php` | M6 | `make`, `width`, `height`, `title`, `caption`, `description`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultVenue.php` | M6 | `make`, `thumbUrl`, `thumbWidth`, `thumbHeight`, `foursquareId`, `foursquareType`, `googlePlaceId`, `googlePlaceType`, `data` | Pending review |
| `DTO/InlineQueryResultVideo.php` | M6 | `make`, `caption`, `description`, `width`, `height`, `duration`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/InlineQueryResultVoice.php` | M6 | `make`, `caption`, `duration`, `html`, `markdown`, `markdownV2`, `data` | Pending review |
| `DTO/Invoice.php` | M6 | `__construct`, `fromArray`, `title`, `description`, `startParameter`, `currency`, `totalAmount`, `toArray` | Pending review |
| `DTO/Location.php` | M1/M3/M5 | `fromArray`, `latitude`, `longitude`, `accuracy`, `toArray` | Pending review |
| `DTO/Message.php` | M1/M3/M5 | `fromArray`, `id`, `messageThreadId`, `businessConnectionId`, `mediaGroupId`, `date`, `editDate`, `text`, `protected`, `from`, `forwardFrom`, `chat`, `keyboard`, `replyToMessage`, `photos`, `richMessage`, `animation`, `giveaway`, `audio`, `document`, `video`, `videoNote`, `location`, `contact`, `voice`, `sticker`, `poll`, `venue`, `invoice`, `game`, `quote`, `successfulPayment`, `refundedPayment`, `newChatMembers`, `leftChatMember`, `webAppData`, `writeAccessAllowed`, `migrateToChatId`, `entities`, `toArray` | Pending review |
| `DTO/OrderInfo.php` | M6 | `fromArray`, `name`, `phoneNumber`, `email`, `shippingAddress`, `toArray` | Pending review |
| `DTO/Photo.php` | M1/M3/M5 | `fromArray`, `id`, `width`, `height`, `filesize`, `toArray` | Pending review |
| `DTO/Poll.php` | M6 | `fromArray`, `id`, `question`, `questionEntities`, `options`, `totalVoterCount`, `isClosed`, `isAnonymous`, `type`, `allowsMultipleAnswers`, `toArray` | Pending review |
| `DTO/PollAnswer.php` | M6 | `fromArray`, `pollId`, `user`, `voterChat`, `optionIds`, `toArray` | Pending review |
| `DTO/PollOption.php` | M6 | `fromArray`, `text`, `textEntities`, `voterCount`, `toArray` | Pending review |
| `DTO/PreCheckoutQuery.php` | M6 | `fromArray`, `id`, `from`, `currency`, `totalAmount`, `invoicePayload`, `shippingOptionId`, `orderInfo`, `toArray` | Pending review |
| `DTO/Reaction.php` | M3/M4 | `fromArray`, `id`, `chat`, `actorChat`, `from`, `oldReaction`, `newReaction`, `date`, `toArray` | Pending review |
| `DTO/ReactionType.php` | M3/M4 | `fromArray`, `type`, `emoji`, `customEmojiId`, `toArray` | Pending review |
| `DTO/RefundedPayment.php` | M6 | `fromArray`, `currency`, `totalAmount`, `invoicePayload`, `telegramPaymentChargeId`, `providerPaymentChargeId`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockAnchor.php` | M6 | `fromArray`, `type`, `name`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockAnimation.php` | M6 | `fromArray`, `type`, `animation`, `hasSpoiler`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockAudio.php` | M6 | `fromArray`, `type`, `audio`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockBlockQuotation.php` | M6 | `__construct`, `fromArray`, `type`, `blocks`, `credit`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockCollage.php` | M6 | `__construct`, `fromArray`, `type`, `blocks`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockDetails.php` | M6 | `__construct`, `fromArray`, `type`, `blocks`, `summary`, `isOpen`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockDivider.php` | M6 | `fromArray`, `type`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockElements/RichBlockCaption.php` | M6 | `__construct`, `fromArray`, `text`, `credit`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockElements/RichBlockListItem.php` | M6 | `__construct`, `fromArray`, `label`, `blocks`, `hasCheckbox`, `isChecked`, `value`, `type`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockElements/RichBlockTableCell.php` | M6 | `__construct`, `fromArray`, `text`, `isHeader`, `colspan`, `rowspan`, `align`, `valign`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockFooter.php` | M6 | `fromArray`, `type`, `text`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockList.php` | M6 | `fromArray`, `type`, `items`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockMap.php` | M6 | `fromArray`, `type`, `location`, `zoom`, `width`, `height`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockMathematicalExpression.php` | M6 | `fromArray`, `type`, `expression`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockParagraph.php` | M6 | `fromArray`, `type`, `text`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockPhoto.php` | M6 | `fromArray`, `type`, `photos`, `hasSpoiler`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockPreformatted.php` | M6 | `fromArray`, `type`, `text`, `language`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockPullQuotation.php` | M6 | `__construct`, `fromArray`, `type`, `text`, `credit`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockSectionHeading.php` | M6 | `fromArray`, `type`, `text`, `size`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockSlideshow.php` | M6 | `fromArray`, `type`, `blocks`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockTable.php` | M6 | `__construct`, `fromArray`, `type`, `cells`, `isBordered`, `isStriped`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockThinking.php` | M6 | `fromArray`, `type`, `text`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockVideo.php` | M6 | `fromArray`, `type`, `video`, `hasSpoiler`, `caption`, `toArray` | Pending review |
| `DTO/RichBlock/RichBlockVoiceNote.php` | M6 | `fromArray`, `type`, `voiceNote`, `caption`, `toArray` | Pending review |
| `DTO/RichMessage.php` | M6 | `fromArray`, `blocks`, `isRtl`, `toArray` | Pending review |
| `DTO/RichText/RichTextAnchor.php` | M6 | `fromData`, `type`, `name`, `build` | Pending review |
| `DTO/RichText/RichTextAnchorLink.php` | M6 | `__construct`, `fromData`, `type`, `text`, `anchorName`, `build` | Pending review |
| `DTO/RichText/RichTextBankCardNumber.php` | M6 | `__construct`, `fromData`, `type`, `text`, `bankCardNumber`, `build` | Pending review |
| `DTO/RichText/RichTextBold.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextBotCommand.php` | M6 | `__construct`, `fromData`, `type`, `text`, `botCommand`, `build` | Pending review |
| `DTO/RichText/RichTextCashtag.php` | M6 | `__construct`, `fromData`, `type`, `text`, `cashtag`, `build` | Pending review |
| `DTO/RichText/RichTextCode.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextCustomEmoji.php` | M6 | `fromData`, `type`, `customEmojiId`, `alternativeText`, `build` | Pending review |
| `DTO/RichText/RichTextDateTime.php` | M6 | `__construct`, `fromData`, `type`, `text`, `unixTime`, `dateTimeFormat`, `build` | Pending review |
| `DTO/RichText/RichTextEmailAddress.php` | M6 | `__construct`, `fromData`, `type`, `text`, `emailAddress`, `build` | Pending review |
| `DTO/RichText/RichTextHashtag.php` | M6 | `__construct`, `fromData`, `type`, `text`, `hashtag`, `build` | Pending review |
| `DTO/RichText/RichTextItalic.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextMarked.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextMathematicalExpression.php` | M6 | `fromData`, `type`, `expression`, `build` | Pending review |
| `DTO/RichText/RichTextMention.php` | M6 | `__construct`, `fromData`, `type`, `text`, `username`, `build` | Pending review |
| `DTO/RichText/RichTextPhoneNumber.php` | M6 | `__construct`, `fromData`, `type`, `text`, `phoneNumber`, `build` | Pending review |
| `DTO/RichText/RichTextReference.php` | M6 | `__construct`, `fromData`, `type`, `text`, `name`, `build` | Pending review |
| `DTO/RichText/RichTextReferenceLink.php` | M6 | `__construct`, `fromData`, `type`, `text`, `referenceName`, `build` | Pending review |
| `DTO/RichText/RichTextSpoiler.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextStrikethrough.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextString.php` | M6 | `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextSubscript.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextSuperscript.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextTextMention.php` | M6 | `__construct`, `fromData`, `type`, `text`, `user`, `build` | Pending review |
| `DTO/RichText/RichTextUnderline.php` | M6 | `__construct`, `fromData`, `type`, `text`, `build` | Pending review |
| `DTO/RichText/RichTextUrl.php` | M6 | `__construct`, `fromData`, `type`, `text`, `url`, `build` | Pending review |
| `DTO/ShippingAddress.php` | M6 | `fromArray`, `countryCode`, `state`, `city`, `streetLine1`, `streetLine2`, `postCode`, `toArray` | Pending review |
| `DTO/Sticker.php` | M1/M3/M5 | `fromArray`, `id`, `width`, `height`, `type`, `isAnimated`, `isVideo`, `emoji`, `filesize`, `thumbnail`, `toArray` | Pending review |
| `DTO/SuccessfulPayment.php` | M6 | `fromArray`, `currency`, `totalAmount`, `invoicePayload`, `subscriptionExpirationDate`, `isRecurring`, `isFirstRecurring`, `shippingOptionId`, `orderInfo`, `telegramPaymentChargeId`, `providerPaymentChargeId`, `toArray` | Pending review |
| `DTO/TelegramUpdate.php` | M3/M4 | `fromArray`, `id`, `message`, `messageReaction`, `pollAnswer`, `poll`, `callbackQuery`, `preCheckoutQuery`, `chatMemberUpdate`, `botStatusChange`, `inlineQuery`, `toArray` | Pending review |
| `DTO/TextQuote.php` | M1/M3/M5 | `fromArray`, `text`, `entities`, `position`, `isManual`, `toArray` | Pending review |
| `DTO/User.php` | M1/M3/M5 | `fromArray`, `storageKey`, `id`, `isBot`, `firstName`, `lastName`, `username`, `languageCode`, `isPremium`, `toArray` | Pending review |
| `DTO/Venue.php` | M1/M3/M5 | `fromArray`, `location`, `title`, `address`, `foursquareId`, `foursquareType`, `googlePlaceId`, `googlePlaceType`, `toArray` | Pending review |
| `DTO/Video.php` | M1/M3/M5 | `fromArray`, `id`, `width`, `height`, `duration`, `filename`, `mimeType`, `filesize`, `thumbnail`, `toArray` | Pending review |
| `DTO/VideoNote.php` | M1/M3/M5 | `fromArray`, `id`, `length`, `duration`, `filesize`, `thumbnail`, `toArray` | Pending review |
| `DTO/Voice.php` | M1/M3/M5 | `fromArray`, `id`, `duration`, `mimeType`, `filesize`, `toArray` | Pending review |
| `DTO/WriteAccessAllowed.php` | M1/M3/M5 | `fromArray`, `fromRequest`, `fromWebApp`, `webAppName`, `fromAttachmentMenu`, `isAllowed`, `toArray` | Pending review |
| `Enums/ButtonStyle.php` | M1/M2/M4 | (type, constants, or inherited API) | Pending review |
| `Enums/ChatActions.php` | M1/M2/M4 | `available_actions` | Pending review |
| `Enums/ChatAdminPermissions.php` | M1/M2/M4 | `available_permissions` | Pending review |
| `Enums/ChatPermissions.php` | M1/M2/M4 | `available_permissions` | Pending review |
| `Enums/Emojis.php` | M1/M2/M4 | (type, constants, or inherited API) | Pending review |
| `Enums/ReplyButtonType.php` | M1/M2/M4 | (type, constants, or inherited API) | Pending review |
| `Exceptions/BotCommandException.php` | M1–M7 | `tooManyCommands`, `invalidCommand`, `longCommand`, `longDescription` | Pending review |
| `Exceptions/ChatSettingsException.php` | M1–M7 | `titleMaxLengthExceeded`, `emptyTitle`, `descriptionMaxLengthExceeded` | Pending review |
| `Exceptions/ChatThreadException.php` | M1–M7 | `emptyThreadId` | Pending review |
| `Exceptions/FileException.php` | M1–M7 | `documentSizeExceeded`, `thumbnailSizeExceeded`, `thumbnailHeightExceeded`, `thumbnailWidthExceeded`, `invalidThumbnailExtension`, `fileNotFound`, `photoSizeExceeded`, `invalidPhotoSize`, `invalidPhotoRatio`, `failedToRetreiveFileInfo`, `unableToDownloadFile` | Pending review |
| `Exceptions/InlineQueryException.php` | M1–M7 | `invalidSwitchToPmParameter` | Pending review |
| `Exceptions/InvoiceException.php` | M1–M7 | `validationError` | Pending review |
| `Exceptions/KeyboardException.php` | M1–M7 | `undefinedMethod`, `maxPlaceholderLengthExcedeed` | Pending review |
| `Exceptions/RichBlockException.php` | M1–M7 | `structureMismatch` | Pending review |
| `Exceptions/RichBlockFactoryException.php` | M1–M7 | `missingType`, `invalidType` | Pending review |
| `Exceptions/RichTextException.php` | M1–M7 | `structureMismatch` | Pending review |
| `Exceptions/RichTextFactoryException.php` | M1–M7 | `invalidType`, `structureMismatch` | Pending review |
| `Exceptions/StorageException.php` | M1–M7 | `noDefaultDriver`, `driverNotFound` | Pending review |
| `Exceptions/TelegramUpdatesException.php` | M1–M7 | `webhookExist`, `pollingError` | Pending review |
| `Exceptions/TelegramWebhookException.php` | M1–M7 | `invalidAction`, `invalidCommand`, `invalidData`, `invalidScheme` | Pending review |
| `Exceptions/TelegraphException.php` | M1–M7 | `missingBot`, `missingChat`, `noEndpoint`, `failedToRetrieveBotInfo`, `failedToRetrieveChatInfo`, `invalidChatAction` | Pending review |
| `Exceptions/TelegraphPollException.php` | M1–M7 | `tooManyOptions`, `optionMaxLengthExceeded`, `explanationMaxLengthExceeded`, `onlyOneCorrectAnswerAllowed`, `durationTooShort`, `durationTooLong` | Pending review |
| `Facades/Telegraph.php` | M7/M8 | `fake`, `getFacadeRoot` | Pending review |
| `Games/TelegraphGamePayload.php` | M6 | `game`, `businessConnectionId`, `messageThreadId`, `messageEffectId`, `disableNotification`, `protectContent`, `allowPaidBroadcast` | Pending review |
| `Handlers/EmptyWebhookHandler.php` | M3 | (type, constants, or inherited API) | Pending review |
| `Handlers/WebhookHandler.php` | M3 | `__construct`, `handle`, `onFailure`, `setupChat`, `extractTelegramChat`, `allowUnknownChat`, `createChat`, `getChatName`, `handleMessage`, `extractMessageData`, `isCommand`, `commandPrefixes`, `handleCommand`, `parseCommand`, `canHandle`, `handleUnknownCommand`, `handleCallbackQuery`, `extractCallbackQueryData`, `handleReaction`, `extractReactionData`, `handlePreCheckoutQuery`, `handleSuccessfulPayment`, `handleInlineQuery`, `handlePollStateUpdate`, `handlePollAnswer`, `handleChatMessage`, `handleBusinessChatMessage`, `handleChatJoinRequest`, `handleChatMemberJoined`, `handleChatMemberLeft`, `handleChatMemberUpdate`, `handleBotChatStatusUpdate`, `handleChatReaction`, `handleMigrateToChat`, `replaceKeyboard`, `deleteKeyboard`, `reply`, `chatid` | Pending review |
| `Jobs/SendRequestToTelegramJob.php` | M7 | `__construct`, `handle` | Pending review |
| `Keyboard/Button.php` | M2 | `make`, `width`, `action`, `param`, `url`, `webApp`, `style`, `loginUrl`, `switchInlineQuery`, `currentChat`, `copyText`, `label`, `get_width`, `has_width`, `toArray` | Pending review |
| `Keyboard/Keyboard.php` | M2 | `__construct`, `make`, `rightToLeft`, `fromArray`, `row`, `chunk`, `buttons`, `replaceButton`, `deleteButton`, `button`, `flatten`, `isEmpty`, `isFilled`, `toArray` | Pending review |
| `Keyboard/ReplyButton.php` | M2 | `make`, `width`, `webApp`, `requestContact`, `requestLocation`, `style`, `requestPoll`, `requestQuiz`, `toArray`, `label`, `get_width`, `has_width` | Pending review |
| `Keyboard/ReplyKeyboard.php` | M2 | `__construct`, `make`, `rightToLeft`, `fromArray`, `persistent`, `resize`, `selective`, `inputPlaceholder`, `oneTime`, `row`, `chunk`, `buttons`, `replaceButton`, `deleteButton`, `button`, `flatten`, `isEmpty`, `isFilled`, `toArray`, `options` | Pending review |
| `Models/Concerns/HasCustomUrl.php` | M5 | `getUrl`, `getFilesUrl` | Pending review |
| `Models/TelegraphBot.php` | M5 | `booted`, `storageKey`, `getRouteKeyName`, `fromId`, `fromToken`, `chats`, `withEndpoint`, `withData`, `registerWebhook`, `unregisterWebhook`, `getWebhookDebugInfo`, `replyWebhook`, `answerPreCheckoutQuery`, `refundStarPayment`, `answerInlineQuery`, `registerCommands`, `getRegisteredCommands`, `unregisterCommands`, `info`, `getFileInfo`, `store`, `url`, `updates`, `setUrl`, `setBaseUrl`, `setHttpProxy` | `registerWebhook` → `Telegraph::register_webhook (basic options)`; `unregisterWebhook` → `Telegraph::delete_webhook` |
| `Models/TelegraphChat.php` | M5 | `booted`, `storageKey`, `bot`, `info`, `memberCount`, `memberInfo`, `withEndpoint`, `withData`, `inThread`, `inBusiness`, `message`, `html`, `markdown`, `markdownV2`, `reply`, `replaceKeyboard`, `deleteKeyboard`, `edit`, `editCaption`, `editMedia`, `deleteMessage`, `deleteMessages`, `readBusinessMessage`, `deleteBusinessMessages`, `pinMessage`, `unpinMessage`, `unpinAllMessages`, `leave`, `action`, `document`, `location`, `photo`, `mediaGroup`, `sticker`, `venue`, `animation`, `video`, `videoNote`, `audio`, `voice`, `contact`, `setUrl`, `setBaseUrl`, `setHttpProxy`, `setTitle`, `setDescription`, `setChatPhoto`, `setMessageReaction`, `reactWithEmoji`, `reactWithCustomEmoji`, `deleteChatPhoto`, `generatePrimaryInviteLink`, `createInviteLink`, `editInviteLink`, `revokeInviteLink`, `setPermissions`, `banMember`, `unbanMember`, `restrictMember`, `promoteMember`, `demoteMember`, `approveJoinRequest`, `declineJoinRequest`, `poll`, `quiz`, `invoice`, `game`, `richMessage`, `dice`, `forwardMessage`, `menuButton`, `setMenuButton`, `createForumTopic`, `editForumTopic`, `closeForumTopic`, `reopenForumTopic`, `deleteForumTopic`, `copyMessage` | `message` → `Chat::message`; `html` → `Chat::html`; `markdown` → `Chat::markdown`; `reply` → `MessageRequest::reply_to`; `deleteMessage` → `Chat::delete_message`; `action` → `Chat::chat_action`; `photo` → `MessageRequest::photo`; `document` → `Chat::document`; `sticker` → `Chat::sticker`; `setMenuButton` → `Chat::set_menu_button (Web App only)` |
| `Notifications/TelegraphChannel.php` | M7 | `send` | Pending review |
| `Notifications/TelegraphMessage.php` | M7 | `__construct`, `make`, `content`, `html`, `markdown`, `markdownV2`, `bot`, `chat`, `inThread`, `silent`, `protectContent`, `withoutPreview`, `toTelegraph`, `send` | Pending review |
| `Notifications/TelegraphRoute.php` | M7 | `forNotifiable`, `apply` | Pending review |
| `Payments/TelegraphInvoicePayload.php` | M6 | `invoice`, `link`, `description`, `payload`, `currency`, `providerToken`, `addItem`, `maxTip`, `suggestedTips`, `startParameter`, `providerData`, `image`, `needName`, `needPhoneNumber`, `needEmail`, `needShippingAddress`, `flexible` | Pending review |
| `Proxies/KeyboardButtonProxy.php` | M7 | `__construct`, `__call` | Pending review |
| `Proxies/ReplyKeyboardButtonProxy.php` | M7 | `__construct`, `__call` | Pending review |
| `RichMessages/TelegraphRichMessagePayload.php` | M6 | `richMessage`, `asMarkdown`, `businessConnectionId`, `messageThreadId`, `directMessageTopicId`, `disableNotification`, `protectContent`, `allowPaidBroadcast`, `messageEffectId`, `suggestedPostParameters` | Pending review |
| `ScopedPayloads/SetChatMenuButtonPayload.php` | M1/M4/M6 | `default`, `commands`, `webApp` | Pending review |
| `ScopedPayloads/TelegraphEditMediaPayload.php` | M1/M4/M6 | `photo`, `document`, `animation`, `video`, `videoNote`, `audio` | Pending review |
| `ScopedPayloads/TelegraphPollPayload.php` | M1/M4/M6 | `poll`, `allowMultipleAnswers` | Pending review |
| `ScopedPayloads/TelegraphQuizPayload.php` | M1/M4/M6 | `quiz`, `option`, `options`, `explanation` | Pending review |
| `Storage/CacheStorageDriver.php` | M5 | `__construct`, `storeData`, `retrieveData`, `forget` | Pending review |
| `Storage/FileStorageDriver.php` | M5 | `__construct`, `storeData`, `retrieveData`, `forget` | Pending review |
| `Storage/StorageDriver.php` | M5 | `set`, `get` | Pending review |
| `Support/Testing/Fakes/TelegraphEditMediaFake.php` | M7 | `__construct`, `assertSentEditMedia` | Pending review |
| `Support/Testing/Fakes/TelegraphFake.php` | M7 | `__construct`, `prepareForNewRequest`, `editMedia`, `poll`, `setChatMenuButton`, `quiz`, `assertSentFiles`, `assertStoredFile`, `assertSent`, `assertNotSent`, `assertNothingSent`, `assertRegisteredWebhook`, `assertUnregisteredWebhook`, `assertRequestedWebhookDebugInfo`, `assertRepliedWebhook`, `assertRepliedWebhookIsAlert`, `assertChatJoinRequestApproved` | Pending review |
| `Support/Testing/Fakes/TelegraphPollFake.php` | M7 | `__construct`, `assertSentPoll` | Pending review |
| `Support/Testing/Fakes/TelegraphQuizFake.php` | M7 | `__construct`, `assertSentQuiz` | Pending review |
| `Support/Testing/Fakes/TelegraphSetChatMenuButtonFake.php` | M7 | `__construct`, `assertChangedMenuButton` | Pending review |
| `Telegraph.php` | M1/M7 | `__construct`, `send`, `dispatch`, `dd`, `dump`, `withEndpoint`, `withData`, `inThread`, `inBusiness` | `send` → `MessageRequest::send (text/photo only)` |
| `TelegraphServiceProvider.php` | M7 | `configurePackage`, `packageBooted` | Pending review |

## SDK endpoint and option matrix (pinned 0.13.0)

These are **SDK capabilities**, not implemented wrapper methods. Required fields and option types are defined by the cited SDK payload; the wrapper must not silently discard unsupported options. Chat/thread/business scope and inline message targets are distinct. Message/caption entities use UTF-16 offsets; markup and parse modes must follow the actual endpoint contract.

| SDK payload | Scope and relevant fields |
|---|---|
| `src/payloads/send_message.rs` | `chat_id: Recipient [into]`, `text: String [into]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `parse_mode: ParseMode`, `entities: Vec<MessageEntity> [collect]`, `link_preview_options: LinkPreviewOptions`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_photo.rs` | `chat_id: Recipient [into]`, `photo: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `show_caption_above_media: bool`, `has_spoiler: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_document.rs` | `chat_id: Recipient [into]`, `document: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `thumbnail: InputFile`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `disable_content_type_detection: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_sticker.rs` | `chat_id: Recipient [into]`, `sticker: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `emoji: String [into]`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_animation.rs` | `chat_id: Recipient [into]`, `animation: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `duration: u32`, `width: u32`, `height: u32`, `thumbnail: InputFile`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `show_caption_above_media: bool`, `has_spoiler: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_audio.rs` | `chat_id: Recipient [into]`, `audio: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `duration: u32`, `performer: String [into]`, `title: String [into]`, `thumbnail: InputFile`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_video.rs` | `chat_id: Recipient [into]`, `video: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `duration: u32`, `width: u32`, `height: u32`, `thumbnail: InputFile`, `cover: InputFile`, `start_timestamp: Seconds`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `show_caption_above_media: bool`, `has_spoiler: bool`, `supports_streaming: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_video_note.rs` | `chat_id: Recipient [into]`, `video_note: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `duration: u32`, `length: u32`, `thumbnail: InputFile`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_voice.rs` | `chat_id: Recipient [into]`, `voice: InputFile`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `duration: u32`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_media_group.rs` | `chat_id: Recipient [into]`, `media: Vec<InputMedia> [collect]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters` |
| `src/payloads/send_location.rs` | `chat_id: Recipient [into]`, `latitude: f64`, `longitude: f64`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `horizontal_accuracy: f64`, `live_period: LivePeriod`, `heading: u16`, `proximity_alert_radius: u32`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_contact.rs` | `chat_id: Recipient [into]`, `phone_number: String [into]`, `first_name: String [into]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `last_name: String [into]`, `vcard: String [into]`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_venue.rs` | `chat_id: Recipient [into]`, `latitude: f64`, `longitude: f64`, `title: String [into]`, `address: String [into]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `foursquare_id: String [into]`, `foursquare_type: String [into]`, `google_place_id: String [into]`, `google_place_type: String [into]`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_dice.rs` | `chat_id: Recipient [into]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `emoji: DiceEmoji`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/edit_message_text.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `text: String [into]`, `business_connection_id: BusinessConnectionId`, `parse_mode: ParseMode`, `entities: Vec<MessageEntity> [collect]`, `link_preview_options: LinkPreviewOptions`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_text_inline.rs` | `inline_message_id: String [into]`, `text: String [into]`, `business_connection_id: BusinessConnectionId`, `parse_mode: ParseMode`, `entities: Vec<MessageEntity> [collect]`, `disable_web_page_preview: bool`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_caption.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `business_connection_id: BusinessConnectionId`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `show_caption_above_media: bool`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_caption_inline.rs` | `inline_message_id: String [into]`, `business_connection_id: BusinessConnectionId`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_media.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `media: InputMedia`, `business_connection_id: BusinessConnectionId`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_media_inline.rs` | `inline_message_id: String [into]`, `media: InputMedia`, `business_connection_id: BusinessConnectionId`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_reply_markup.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `business_connection_id: BusinessConnectionId`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/edit_message_reply_markup_inline.rs` | `inline_message_id: String [into]`, `business_connection_id: BusinessConnectionId`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/delete_message.rs` | `chat_id: Recipient [into]`, `message_id: MessageId` |
| `src/payloads/delete_messages.rs` | `chat_id: Recipient [into]`, `message_ids: Vec<MessageId> [collect]` |
| `src/payloads/forward_message.rs` | `chat_id: Recipient [into]`, `from_chat_id: Recipient [into]`, `message_id: MessageId`, `message_thread_id: ThreadId`, `video_start_timestamp: Seconds`, `disable_notification: bool`, `protect_content: bool` |
| `src/payloads/forward_messages.rs` | `chat_id: Recipient [into]`, `from_chat_id: Recipient [into]`, `message_ids: Vec<MessageId> [collect]`, `message_thread_id: ThreadId`, `disable_notification: bool`, `protect_content: bool` |
| `src/payloads/copy_message.rs` | `chat_id: Recipient [into]`, `from_chat_id: Recipient [into]`, `message_id: MessageId`, `message_thread_id: ThreadId`, `video_start_timestamp: Seconds`, `caption: String [into]`, `parse_mode: ParseMode`, `caption_entities: Vec<MessageEntity> [collect]`, `show_caption_above_media: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/copy_messages.rs` | `chat_id: Recipient [into]`, `from_chat_id: Recipient [into]`, `message_ids: Vec<MessageId> [collect]`, `message_thread_id: ThreadId`, `disable_notification: bool`, `protect_content: bool`, `remove_caption: bool` |
| `src/payloads/pin_chat_message.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `disable_notification: bool`, `business_connection_id: BusinessConnectionId` |
| `src/payloads/unpin_chat_message.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `business_connection_id: BusinessConnectionId` |
| `src/payloads/unpin_all_chat_messages.rs` | `chat_id: Recipient [into]` |
| `src/payloads/read_business_message.rs` | `business_connection_id: BusinessConnectionId`, `chat_id: ChatId [into]`, `message_id: MessageId` |
| `src/payloads/delete_business_messages.rs` | `business_connection_id: BusinessConnectionId`, `message_ids: Vec<MessageId> [collect]` |
| `src/payloads/send_chat_action.rs` | `chat_id: Recipient [into]`, `action: ChatAction`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId` |
| `src/payloads/answer_callback_query.rs` | `callback_query_id: CallbackQueryId`, `text: String [into]`, `show_alert: bool`, `url: Url`, `cache_time: u32` |
| `src/payloads/set_webhook.rs` | `url: Url`, `certificate: InputFile`, `ip_address: String [into]`, `max_connections: u8`, `allowed_updates: Vec<AllowedUpdate> [collect]`, `drop_pending_updates: bool`, `secret_token: String [into]` |
| `src/payloads/delete_webhook.rs` | `drop_pending_updates: bool` |
| `src/payloads/get_webhook_info.rs` |  |
| `src/payloads/get_updates.rs` | `offset: i32`, `limit: u8`, `timeout: u32`, `allowed_updates: Vec<AllowedUpdate> [collect]` |
| `src/payloads/get_me.rs` |  |
| `src/payloads/get_chat.rs` | `chat_id: Recipient [into]` |
| `src/payloads/get_chat_member.rs` | `chat_id: Recipient [into]`, `user_id: UserId` |
| `src/payloads/get_chat_member_count.rs` | `chat_id: Recipient [into]` |
| `src/payloads/get_chat_administrators.rs` | `chat_id: Recipient [into]` |
| `src/payloads/get_user_profile_photos.rs` | `user_id: UserId`, `offset: u32`, `limit: u8` |
| `src/payloads/get_my_commands.rs` | `scope: BotCommandScope`, `language_code: String [into]` |
| `src/payloads/set_my_commands.rs` | `commands: Vec<BotCommand> [collect]`, `scope: BotCommandScope`, `language_code: String [into]` |
| `src/payloads/delete_my_commands.rs` | `scope: BotCommandScope`, `language_code: String [into]` |
| `src/payloads/get_chat_menu_button.rs` | `chat_id: ChatId [into]` |
| `src/payloads/set_chat_menu_button.rs` | `chat_id: ChatId [into]`, `menu_button: MenuButton` |
| `src/payloads/set_chat_title.rs` | `chat_id: Recipient [into]`, `title: String [into]` |
| `src/payloads/set_chat_description.rs` | `chat_id: Recipient [into]`, `description: String [into]` |
| `src/payloads/set_chat_photo.rs` | `chat_id: Recipient [into]`, `photo: InputFile` |
| `src/payloads/delete_chat_photo.rs` | `chat_id: Recipient [into]` |
| `src/payloads/leave_chat.rs` | `chat_id: Recipient [into]` |
| `src/payloads/set_message_reaction.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `reaction: Vec<ReactionType> [collect]`, `is_big: bool` |
| `src/payloads/create_forum_topic.rs` | `chat_id: Recipient [into]`, `name: String [into]`, `icon_color: Rgb`, `icon_custom_emoji_id: CustomEmojiId` |
| `src/payloads/edit_forum_topic.rs` | `chat_id: Recipient [into]`, `message_thread_id: ThreadId`, `name: String [into]`, `icon_custom_emoji_id: CustomEmojiId` |
| `src/payloads/close_forum_topic.rs` | `chat_id: Recipient [into]`, `message_thread_id: ThreadId` |
| `src/payloads/reopen_forum_topic.rs` | `chat_id: Recipient [into]`, `message_thread_id: ThreadId` |
| `src/payloads/delete_forum_topic.rs` | `chat_id: Recipient [into]`, `message_thread_id: ThreadId` |
| `src/payloads/export_chat_invite_link.rs` | `chat_id: Recipient [into]` |
| `src/payloads/create_chat_invite_link.rs` | `chat_id: Recipient [into]`, `name: String [into]`, `expire_date: DateTime<Utc> [into]`, `member_limit: u32`, `creates_join_request: bool` |
| `src/payloads/edit_chat_invite_link.rs` | `chat_id: Recipient [into]`, `invite_link: String [into]`, `name: String [into]`, `expire_date: DateTime<Utc> [into]`, `member_limit: u32`, `creates_join_request: bool` |
| `src/payloads/revoke_chat_invite_link.rs` | `chat_id: Recipient [into]`, `invite_link: String [into]` |
| `src/payloads/set_chat_permissions.rs` | `chat_id: Recipient [into]`, `permissions: ChatPermissions`, `use_independent_chat_permissions: bool` |
| `src/payloads/ban_chat_member.rs` | `chat_id: Recipient [into]`, `user_id: UserId`, `until_date: DateTime<Utc> [into]`, `revoke_messages: bool` |
| `src/payloads/unban_chat_member.rs` | `chat_id: Recipient [into]`, `user_id: UserId`, `only_if_banned: bool` |
| `src/payloads/restrict_chat_member.rs` | `chat_id: Recipient [into]`, `user_id: UserId`, `permissions: ChatPermissions`, `use_independent_chat_permissions: bool`, `until_date: DateTime<Utc> [into]` |
| `src/payloads/promote_chat_member.rs` | `chat_id: Recipient [into]`, `user_id: UserId`, `is_anonymous: bool`, `can_manage_chat: bool`, `can_post_messages: bool`, `can_edit_messages: bool`, `can_delete_messages: bool`, `can_post_stories: bool`, `can_edit_stories: bool`, `can_delete_stories: bool`, `can_manage_video_chats: bool`, `can_restrict_members: bool`, `can_promote_members: bool`, `can_change_info: bool`, `can_invite_users: bool`, `can_pin_messages: bool`, `can_manage_topics: bool` |
| `src/payloads/approve_chat_join_request.rs` | `chat_id: Recipient [into]`, `user_id: UserId` |
| `src/payloads/decline_chat_join_request.rs` | `chat_id: Recipient [into]`, `user_id: UserId` |
| `src/payloads/get_file.rs` | `file_id: FileId` |
| `src/payloads/send_poll.rs` | `chat_id: Recipient [into]`, `question: String [into]`, `options: Vec<InputPollOption> [collect]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `question_parse_mode: ParseMode`, `question_entities: Vec<MessageEntity> [collect]`, `is_anonymous: bool`, `type_: PollType`, `allows_multiple_answers: bool`, `correct_option_id: u8`, `explanation: String [into]`, `explanation_parse_mode: ParseMode`, `explanation_entities: Vec<MessageEntity> [collect]`, `open_period: u16`, `close_date: DateTime<Utc> [into]`, `is_closed: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/stop_poll.rs` | `chat_id: Recipient [into]`, `message_id: MessageId`, `business_connection_id: BusinessConnectionId`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/answer_inline_query.rs` | `inline_query_id: InlineQueryId`, `results: Vec<InlineQueryResult> [collect]`, `cache_time: u32`, `is_personal: bool`, `next_offset: String [into]`, `button: InlineQueryResultsButton` |
| `src/payloads/send_game.rs` | `chat_id: ChatId [into]`, `game_short_name: String [into]`, `business_connection_id: BusinessConnectionId`, `message_thread_id: ThreadId`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: ReplyMarkup [into]` |
| `src/payloads/send_invoice.rs` | `chat_id: Recipient [into]`, `title: String [into]`, `description: String [into]`, `payload: String [into]`, `currency: String [into]`, `prices: Vec<LabeledPrice> [collect]`, `message_thread_id: ThreadId`, `provider_token: String [into]`, `max_tip_amount: u32`, `suggested_tip_amounts: Vec<u32> [collect]`, `start_parameter: String [into]`, `provider_data: String [into]`, `photo_url: Url`, `photo_size: u32`, `photo_width: u32`, `photo_height: u32`, `need_name: bool`, `need_phone_number: bool`, `need_email: bool`, `need_shipping_address: bool`, `send_phone_number_to_provider: bool`, `send_email_to_provider: bool`, `is_flexible: bool`, `disable_notification: bool`, `protect_content: bool`, `allow_paid_broadcast: bool`, `message_effect_id: EffectId`, `reply_parameters: ReplyParameters`, `reply_markup: InlineKeyboardMarkup` |
| `src/payloads/answer_pre_checkout_query.rs` | `pre_checkout_query_id: PreCheckoutQueryId`, `ok: bool`, `error_message: String [into]` |
| `src/payloads/answer_shipping_query.rs` | `shipping_query_id: ShippingQueryId`, `ok: bool`, `shipping_options: Vec<ShippingOption> [collect]`, `error_message: String [into]` |
| `src/payloads/refund_star_payment.rs` | `user_id: UserId`, `telegram_payment_charge_id: TelegramTransactionId` |

## Early capability gate

| Gap / decision | Evidence | Next action |
|---|---|---|
| Rich message payload and RichBlock/RichText types | No matching payload/type module in pinned SDK | M6 blocked candidate; inspect newer SDK release before proposing an upgrade |
| Button styles | InlineKeyboardButton and KeyboardButton have no style field in pinned SDK | M2 style capability blocked candidate; independent keyboards can proceed |
| New permissions | SDK native ChatPermissions/ChatAdministratorRights are authoritative for available fields; compare all upstream flags in M4 | Do not invent missing fields |
| Long polling | SDK net.rs default 17 s request / 5 s connect timeout; timeout_hint unused in net/request.rs | M3 must verify native client timeout configuration |
| Framework version | Release 0.1.0 uses exact =0.1.4 pins; current working tree independently relaxes both to 0.1. Both lockfiles resolve 0.1.4 | Consumer fixture verifies this baseline; broader support requires version/feature testing and approval |
| SDK upgrade | Public SDK type re-exports make SDK changes potentially breaking; MSRV 1.99, framework compatibility and feature graph must be checked | No upgrade without explicit approval; do not make unsupported capability look implemented |

## Scope exclusions pending review

PHP-specific reflection/magic methods, debug dump/dd, Facade singletons, raw endpoint/data overrides and duplicated DTOs/drivers are candidates for native equivalents or explicit documented exclusions. No exclusion is approved merely by listing it here.

## Baseline verification (2026-12-03)

- Local Rustfmt, Cargo check, Clippy -D warnings, additional unwrap/expect/panic lint pass, build: PASS. No additional lint warnings observed.
- 19 normal tests and 2 isolated PostgreSQL integration tests: PASS (21 total).
- Independent consumer crate: `CARGO_TARGET_DIR=target cargo check --offline --locked --manifest-path tests/fixtures/consumer/Cargo.toml`: PASS. Both lockfiles resolve Laravel Rust/queue 0.1.4 and teloxide-core 0.13.0; cargo tree -d shows no duplicate Laravel crates. Other Laravel versions have not been verified.
- Inventory covers 189 PHP source files and 81 SDK payload definitions. Remaining rows are pending capability-by-capability verification; no upstream exclusions or dependency upgrades approved.

## M1 scoped message requests

- `Chat::in_thread(ThreadId)` and `Chat::in_business(BusinessConnectionId)` return a separate `ScopedChat`; the original `Chat` stays unmodified. Thread and business identifiers are independent SDK types, not raw interchangeable integers.
- Text and photo requests send the applicable scope fields; Wiremock tests verify separate and combined field serialization, not Telegram acceptance of every scope combination. Unsupported operations are not exposed on the scoped type. Scoped edit/forward contracts will be covered with their own implementation tasks.
- Evidence: `scoped_messages_keep_thread_and_business_ids_separate_from_chat`, `scoped_photo_uses_typed_scope_in_multipart` and the scoped deletion compile-fail example.

Local verification: 23 regular/integration tests plus 1 compile-fail doctest passed; the consumer check is now part of scripts/test-local.py.

## M1 implementation evidence

The following rows supersede pending M1 entries in the initial source inventory. SDK-native return values and payload options are preserved. The adapter exposes checked local-file methods and configurable AttachmentLimits, using imagesize for automatic dimension probing equivalent to upstream getimagesize. Raw SDK InputFile remains available for caller-managed uploads and cannot be inspected automatically. New typed caption builders deliberately use plain captions until formatting is explicitly selected; the existing message/photo API still uses the configured default (HTML by default).

| Upstream capability | Rust entry point | Verification |
|---|---|---|
| message/html/markdown/markdownV2, silent/protected, reply, withoutPreview | Chat/ScopedChat message/html/markdown/markdown_v2, MessageRequest options, text().without_preview(), native reply parameters/entities | tests/telegram.rs m1_text_options, existing HTML/photo tests |
| edit, editCaption, editMedia | Chat/ScopedChat edit/edit_caption/edit_media, InlineMessage variants; RemoteMedia restricts inline upload sources | tests/m1.rs edits_captions_media_and_business_scope; compile-fail doctest |
| deleteMessage/deleteMessages, pin/unpin/unpinAll, forward/copy | Chat delete_message/delete_messages/pin_message/unpin_message/unpin_all_messages/forward_from/copy_from; native forward/copy batches; scoped thread destination and scoped business pin/unpin | tests/m1.rs message_operations_use_native_batch_and_business_endpoints; tests/telegram.rs m1_edit_and_forward |
| readBusinessMessage/deleteBusinessMessages | Telegraph read_business_message/delete_business_messages with explicit BusinessConnectionId; delete is connection scoped, no chat ID | tests/m1.rs message_operations_use_native_batch_and_business_endpoints |
| voice/animation/video/videoNote/audio/document/photo/sticker, thumbnail, withoutContentTypeDetection | Typed Chat/ScopedChat file senders and PendingRequest endpoint-specific setters; native InputFile sources | tests/m1.rs individual_media_requests_and_file_sources; tests/telegram.rs m1_media_and_batch_validation |
| mediaGroup, location, contact, venue, dice | Chat/ScopedChat media_group/location/contact/venue/dice; native InputMedia and typed result | tests/m1.rs albums_preserve_order_and_reject_invalid_types, non_file_media_payloads |
| inThread/inBusiness | ScopedChat and native ThreadId/BusinessConnectionId, only supported fields passed | existing scoped text/photo tests and new edit/forward tests |

Keyboard builders and complete markup integration remain M2. Rich messages and button styles are SDK gaps tracked independently; they are not claimed as M1 functionality. HTTP fixtures verify wire contracts, not actual Telegram authorization or server-side acceptance. No live Telegram call has been made.


M1 local gate: 31 regular/integration tests and 2 compile-fail doctests passed. Separate locked consumer compile, fmt/check/clippy, extra lint pass and build passed. No live Telegram or Redis verification.

## M1 review fixes

- Business messages validate incompatible reply options before HTTP; scoped legacy-style builders also reject reply-keyboard removal. Existing unscoped 0.1.0 method signatures are unchanged. `OperationError` unifies validation and sanitized Telegram failures for new operations.
- `AttachmentLimits` implements configurable byte limits, photo dimension sum/aspect ratio, thumbnail size/dimensions/extensions, and bounded local snapshot preparation. The initial inspector-based API was replaced before publication by automatic dimension probing (imagesize 0.15.0, explicitly approved). Raw SDK `InputFile` remains opaque, so checked local-file APIs are separate. Tests use actual generated PNG/JPEG fixtures and verify rejection before HTTP plus exact uploaded bytes. Header probing is not full image decoding. Local-path policy has native equivalents; raw SDK bypass is documented.
- `src/attachments.rs`, `src/edit.rs`, and `src/operations.rs` separate existing responsibilities; string setters accept Into<String>.
- The consumer locked to 0.1.4 and a fresh unlocked dependency resolution (Laravel Rust/queue 0.1.5, teloxide-core 0.13.0) compile successfully. This does not certify every future 0.1 release or runtime behavior under 0.1.5.

Latest M1 verification: 34 regular/integration tests (including both isolated PostgreSQL tests), 2 compile-fail doctests, locked consumer 0.1.4 and fresh consumer 0.1.5, Rustfmt, check, strict/additional Clippy and build passed. Only imagesize 0.15.0 added to the main lockfile. No live Telegram or Redis verification.

Final M1 minor fixes: CheckedMessageRequest validates advanced reply parameters for scoped and unscoped messages/photos before HTTP, preserving the published reply_to and send signatures. Repository-only test gate fails clearly when the consumer fixture is absent. Full gate: 35 unit/integration tests and 2 compile-fail doctests passed.

## M2 supported keyboard implementation

| Upstream capability | Rust entry point | Evidence |
|---|---|---|
| Button action/param and callback decode | CallbackData, Button::action/param/raw_callback | tests/keyboards.rs legacy_callback_codec_preserves_order_and_php_trim; exact legacy bytes, duplicates, malformed and Unicode boundaries |
| Inline button URL/Web App/login/inline switch/copy text | Button native constructors, from_native | tests/keyboards.rs native_inline_layout_and_button_types, additional_inline_button_kinds_and_weighted_layout |
| Keyboard row/chunk/buttons/replace/delete/flatten/RTL/fromArray | Keyboard and ReplyKeyboard, from_markup/build | tests/keyboards.rs; explicit row boundaries, weighted buttons packing, all duplicate labels replaced/deleted, round-trip |
| ReplyButton contact/location/poll/quiz/Web App and options | ReplyButton, ReplyKeyboard | tests/keyboards.rs reply_keyboard_layout_options_and_round_trip |
| keyboard/replyKeyboard/forceReply/removeReplyKeyboard | CheckedMessageRequest and PendingRequest reply_markup, old remove_reply_keyboard | tests/keyboard_transport.rs; native message/photo/dice/copy payloads, local Business/length checks |
| replace/delete sent keyboard | Chat, ScopedChat, InlineMessage replace_keyboard/delete_keyboard | tests/keyboard_transport.rs; business chat ID vs inline ID and native Message/True |
| Callback reply | Telegraph::answer_callback, typed CallbackQueryId | tests/keyboard_transport.rs; text/alert/cache without message ID |
| Button and ReplyButton style | BLOCKED: no native SDK field | pinned teloxide-core 0.13.0; cargo search on 2026-12-03 reports 0.13.0 current. No fabricated fields, raw transport, dependency changes or approved exclusion |

Explicit row groups are preserved; consecutive weighted additions repack together, replacement inherits unspecified width and explicit width changes reflow the group, and deletion repacks weighted additions. Equal default row widths use exact integer ratios. Markup selection is exclusive, last explicit setter wins. Raw callbacks have length validation; legacy decoding is strict and typed handler authorization remains M3. Chat-type-specific restrictions that cannot be inferred from ChatId are validated by Telegram. Styles remain the Task 12 blocker; do not mark M2 complete.

M2 supported-subset gate: 42 unit/integration tests including both isolated PostgreSQL scenarios, 2 compile-fail doctests, external consumer, fmt/check/strict and additional Clippy/build/diff passed. No live Telegram calls. Full M2 style parity remains blocked.

M2 review fixes: consecutive buttons() additions and replacement widths corrected for both keyboard builders; ordinary send/edit paths reject Pay/CallbackGame, dedicated support remains M6. Final reply/markup validation assigned at request construction, setters only update payload. Callback answer tests cover absent text, URL, explicit false/zero, empty ID and Unicode length boundaries.

M2 review-fix gate: 45 unit/integration tests, 2 compile-fail doctests, independent consumer and complete local quality gate passed. No dependency changes or live Telegram requests.

## M3 inbound and polling implementation

| Capability | Rust entry point / evidence |
|---|---|
| WebhookHandler command/action dispatch | HandlerRegistry, explicit registration, bot username scoped by stored ID, CallbackData, native fallback; tests/inbound.rs |
| Native TelegramUpdate events | All 23 SDK variants registered and dispatched from representative wire fixtures; service message fixtures (join/leave/migration), inline callbacks without chat, anonymous actors; tests/inbound.rs |
| Authenticated route | Existing POST route, legacy with_webhook and new with_registry, one secret header, 2 MiB cap, duplicate envelope rejection and malformed/unknown status policy; tests/laravel.rs including isolated two-bot/replay/error case |
| InteractsWithWebhooks | set_webhook / webhook_info / delete_webhook_request, native certificate/IP/options, no implicit drop, old methods retained; tests/polling.rs |
| replyWebhook / pre-checkout | Outbound answer_callback from M2 and answer_pre_checkout; native string IDs, optional/error fields, tests/polling.rs. No claim of synchronous webhook response methods |
| botUpdates / polling | PollRequest uses native getUpdates, checks active webhook first, explicit offset/limit/timeout/allowed updates, declared SDK HTTP deadline with 5s margin, no automatic deletion/ack/retry; tests/polling.rs |
| SDK incompatibilities | Native BusinessMessagesDeleted conversion from integer IDs on webhook and retained raw Error polling values; missing actor/voter guarded on webhook; tests/inbound.rs, tests/laravel.rs, tests/polling.rs. Native polling future unwinds are contained and mapped to InvalidResponse (panic=abort cannot be caught). |

M3 full local gate: 55 unit/integration tests including 3 isolated PostgreSQL tests, 2 compile-fail doctests, external consumer with old and new APIs, fmt/check/strict and additional Clippy/build/diff passed. No live Telegram, no dependencies/schema changes, no runtime logging added. Registry fallback defaults to acknowledgement; handler errors propagate. Application owns authorization, state, offset and idempotency. Explicit body cap applies within adapter; outer Laravel LimitBody may reject before route. M2 Task 12 still open for style support.

M3 review fixes: invalid/known undecodable polling updates fail the batch and registry dispatch; valid unknown event envelopes retain SDK Error with distinct UnknownEvent fallback. SDK deserialization unwind is caught while polling the request future (no spawned task, no new dependency, no change to global panic hook). Webhook sender_chat() distinguishes the chat actor from conversation and native user placeholder; original Business wire fields are deserialized with duplicate detection, while already-collapsed SDK polling JSON cannot restore duplicates. Regression coverage in tests/inbound.rs and tests/polling.rs.

M3 review-fix gate: 60 unit/integration tests (including 3 isolated PostgreSQL), 2 compile-fail doctests, external consumer and full local gate passed. No live Telegram calls, no dependency or schema changes.

## M4 supported management subset

| Upstream capability | Rust entry point / evidence |
|---|---|
| botInfo, registered commands, registration/unregistration | Telegraph::get_me, set_commands/get_commands/delete_commands, native BotCommandScope/language; tests/management.rs |
| userProfilePhotos, chatInfo, chatMemberCount, menu get/set | user_profile_photos offset/limit, Chat::info/member_count, default/private menu methods; exact native JSON and typed responses |
| setTitle/setDescription/setChatPhoto/leaveChat | Chat::set_title/set_description/set_photo/set_photo_file/leave; Unicode bounds, checked local multipart |
| setMessageReaction/reactWithEmoji/reactWithCustomEmoji | native ReactionType, clear via empty list, reject multiple or paid bot reactions; wire tests |
| forum create/edit/close/reopen/delete | native ThreadId, name/icon validation and native results; wire tests |
| generate primary/create/edit/revoke invite | export_invite_link/create_invite_link/edit_invite_link/revoke_invite_link; expiry/name/member limit/join options; native ChatInviteLink; error redaction |
| membership/admin/permissions | member, administrators, ban/unban/restrict/promote/demote/set_permissions/approve/decline; explicit false/omission, independent permissions, temporary duration validation |
| deleteChatPhoto | Implemented: Chat::delete_photo recovers only a strict successful boolean response from native SDK InvalidJson. No retries. |
| can_manage_direct_messages | Deferred to M6 Task 30; SDK field unavailable. Demotion verifies resulting identity and status. |
| Invite date clearing | edit_invite_link(link).expire_at(0) serializes explicit Unix epoch zero. Other date setters reject zero. |

M4 review fixes: verify member identity and resulting status after demotion; reject invalid command scopes; deduplicate native timestamp conversion. Photo deletion and invite expiration clearing use the existing SDK transport and payloads. Button styles and direct-message admin permissions are deferred to M6 Task 30.

Release 0.2.0 preparation: M2 and M4 completed under agreed standalone API scope. Full gate PASS: 71 unit/integration tests, 2 compile-fail doctests, 3 isolated PG scenarios, external consumer, fmt/check/clippy/build/diff. SDK gaps deferred to M6 Task 30. Package file list verified, publication pending.

## M5 files and persistence

| Capability | Native API / adapter |
|---|---|
| File info and download | SDK GetFile and the SDK-owned HTTP client, strict HTTP 200 and complete bounded response, total Telegram deadline, sanitized FileError; tests/files.rs |
| File storage | Laravel storage::Disk, disk-relative destination, complete download before write, local replacement and confinement; tests/files.rs |
| Model registration and lookup | Explicit bot registration with PostgreSQL transaction advisory lock; DB row IDs distinct from Telegram identities; pair-scoped chat registration, rename/metadata update, same-identity credential rotation; tests/laravel.rs and tests/sp_compat.rs |
| Scoped state | StateScope on native cache::Repository, typed JSON get/put/forget, explicit TTL, bot/chat/user namespace; tests/storage.rs |

The source concepts StoresFiles/Downloadable/Attachment, TelegraphBot/TelegraphChat and HasStorage/Storable are mapped to native SDK and framework facilities rather than recreated. No separate storage driver, new schema, implicit inbound registration or persistent state contract. Local Bot API absolute file paths are not supported. Memory cache and local disks are tested; S3/Redis are not claimed as integration-tested. Applications own credential authorization, destination authorization, cache lifecycle, and any direct SQL writes.

M5 local gate: 75 unit/integration tests (including 3 isolated PostgreSQL scenarios), 2 doctests, external consumer, fmt/check/strict and extra Clippy/build/diff PASS. Local disk external directory symlink is rejected; final-component symlink is replaced without following it. No new external dependency version (Tokio promoted to a direct runtime dependency).

M5 review-fix gate: 77 unit/integration tests (including 3 isolated PostgreSQL scenarios), 2 doctests, external consumer, fmt/check/strict and extra Clippy/build/diff PASS. Query classification guard and cross-origin redirect regression failed before the fixes and passed afterward. Cache backend failures and invalid scope IDs are tested. Explicit identity/credential reads use the writer; no physical read replica tested. Reqwest 0.12 is now a direct dependency at the already locked SDK version, without a second transport. Default SDK transport rejects redirects and disables Referer; injected SDK clients remain caller-configured. No schema or queue payload changes.

M5 second review fixes: accept only HTTP 200 without Content-Range and reject changed final URL; stream bounded bytes using the existing SDK HTTP client because native Download discards response status. Native GetFile remains unchanged. Preserve slash-separated path segments and configured endpoint prefix. Explicit identity lookups use one writer query, rejecting ambiguous legacy bot identities. Regression failed before fix and passed afterward; 79 unit/integration tests including 3 isolated PG scenarios, 2 doctests, external consumer, fmt/check/strict and extra Clippy/build/diff PASS. No live Telegram, physical replica, Redis or S3 validation. Caller-supplied SDK transport policy remains caller responsibility. Re-review pending.


## M6 — Advanced interactions (supported subset; 2026-12-03)

| Capability | Native mapping and evidence |
|---|---|
| Poll/quiz and stop | SendPoll, StopPoll, InputPollOption, PollType; tests/polls.rs. Single correct index and 5–600-second legacy duration; 12 options as documented in Bot API 9.1, despite stale SDK comment. Native custom emoji entities, scoped requests, keyboard restrictions and invalid requests checked before HTTP. |
| Inline queries | AnswerInlineQuery, all 20 InlineQueryResult enum variants, InlineQueryResultsButton; tests/inline.rs. Heterogeneous results, unique IDs, pagination, result keyboard and start parameter. Existing M3 typed handlers verified in tests/inbound.rs. |
| Payments and Stars | SendInvoice, CreateInvoiceLink, AnswerPreCheckoutQuery, AnswerShippingQuery, RefundStarPayment; tests/payments.rs. Native LabeledPrice unsigned minor units, Stars-specific checks, optional provider data/credentials, subscription period and application-owned authorization. SuccessfulPayment and RefundedPayment are native types. |
| Games | SendGame, SetGameScore, SetGameScoreInline, native InlineQueryResultGame; tests/payments.rs and tests/inline.rs. Special keyboard button first on the matching endpoint only. |
| Business | Native GetBusinessConnection, M1 business-scoped send/edit/pin/read/delete, M3 connection/message/deleted-message handlers. tests/payments.rs, tests/m1.rs, tests/inbound.rs. No new business account financial operations are invoked. |

### Task 30: SDK and upstream reconciliation

Installed source: teloxide-core 0.13.0, rust-version 1.82. The latest published version listed at https://docs.rs/crate/teloxide-core/latest is also 0.13.0; the crate documentation states Bot API 9.1 support (https://docs.rs/teloxide-core/latest/teloxide_core/). Official Bot API changelog: https://core.telegram.org/bots/api-changelog. No newer released candidate is available in that listing; unreleased Git revisions are not verified candidates and were not selected. No upgrade or feature/dependency changes were made. A future upgrade must separately verify its MSRV, dependency resolution, payload/response types, serde compatibility and external consumer build.

| Gap | Installed SDK evidence and disposition |
|---|---|
| Rich messages | No RichMessage, RichBlock, RichText, InputRichMessage or sendRichMessage payload/types. Official Bot API 10.1 (2026-06-11) added these; later changes extend blocks and embedded buttons. The upstream PHP rich factories cannot map to native Rust types at present. Task 31 BLOCKED. |
| Button style and icon | Neither InlineKeyboardButton nor KeyboardButton contains style or icon_custom_emoji_id. Official later Bot API added them. M2 deferred feature remains BLOCKED; no invented JSON fields. |
| Direct-message permissions and routing | No can_manage_direct_messages in ChatAdministratorRights/ChatMemberAdministrator/PromoteChatMember; no direct_messages_topic_id on send payloads. Official Bot API 9.2 introduced these. M4 deferred capability remains BLOCKED. |
| Poll drift | Pinned SendPoll has correct_option_id, u16 open_period and no newer multiple-correct/options/media fields. Official later API uses correct_option_ids and longer intervals. The adapter validates and tests the pinned native wire shape; no live server compatibility claim. |
| Game scores | SetGameScore chat_id is u32 rather than signed ChatId; out-of-range IDs fail locally. GetGameHighScores declares output True rather than Vec<GameHighScore>; no wrapper claiming successful high score retrieval. |
| Payment price | LabeledPrice amount is u32; negative price components cannot be expressed natively. Currency-specific/provider restrictions remain server checks. |

Tasks 27–30 concern the implemented and inventoried subset. Full M6 acceptance (Task 32) depends on Task 31 and a user-approved exclusion or a verified SDK supporting required capabilities. The unsupported features have not been marked complete or silently removed from scope.

M6 supported-subset gate: 90 unit/integration tests (including 3 separately executed disposable PostgreSQL scenarios), 2 doctests, external consumer, fmt/check/strict and extra Clippy/build/diff PASS. Eleven added tests cover native wire contracts and rejected combinations. No live Telegram/payment or full M6 parity claim. Tasks 27–30 complete, Tasks 31–32 blocked pending SDK/exclusion decision.

M6 review fixes: common validation for native inline invoice content across result variants, correct Pay/Game markup selection, poll validation moved into poll.rs, typed Invoice/Game response fixtures, documented caller-owned personalized caching policy. Both regressions failed before fix and passed afterward. Full local gate PASS: 93 unit/integration tests including 3 isolated PG scenarios, 2 doctests, consumer, fmt/check/strict and extra Clippy/build/diff; no warnings. Tasks 31–32 remain BLOCKED by SDK limitations. Re-review pending; no live Telegram or payments.


## M7 — Laravel package ergonomics and testing

| Area | Native mapping and evidence |
|---|---|
| Five upstream command responsibilities | Provider opt-in console commands for bot/chat creation and webhook register/unregister/info, native password and confirmation prompts, sanitized output and exit codes. tests/commands.rs verifies disabled/enabled registration, unattended failure, CRUD/duplicate/missing rows, lifecycle, custom HTTP settings and blocked redirects. Debug info intentionally omits raw URL/error and credentials. |
| Provider and HTTP configuration | Existing with_webhook/with_registry, default HTML, per-bot secrets and opt-in migrations preserved. Trusted API URL validated at boot and use; configure_http_client receives native reqwest 0.12 builder, never a credential; redirect and automatic Referer protections reapplied. Existing multi-bot fixtures and invalid config checks pass. |
| Deferred delivery | Upstream dispatch/SendRequestToTelegramJob inventory is mapped only to the existing native notification delivery contract: typed TelegraphRoute (stored row or bot row + Telegram chat ID) and TelegraphMessage (text). A route implements Receives<TelegraphChannel>; TelegraphMessage is a native notification. No new arbitrary endpoint, local path, client, credential, closure or payment job format. General deferred operations require separately approved durable format. |
| FakesRequests / Support/Testing/Fakes | Native notification fake, storage fake, memory cache, app.post and per-test Wiremock replace custom PHP fake infrastructure; tests/notifications.rs proves fake isolation and positive/negative route assertions. Existing request/file/keyboard/poll/webhook tests remain the wire/behavior evidence. No public fake SDK or production mock dependency. |
| Example and native Redis | Existing independent 0.1 consumer retained, with a runnable telegraph-example binary; compile and build PASS. Native Laravel Redis feature enabled only in dev-dependencies, adds native transitive Redis dependencies to root lock; downstream default runtime unchanged. Actual worker tests use separate disposable PG legacy databases and a disposable loopback Redis instance. |

Database and Redis worker scenarios each prove six queued deliveries (two successes, ambiguous response, explicit refusal, missing bot, deleted stored chat), exactly four terminal failures, empty queue, credential resolution after rotation, absence of fixture credentials in durable payloads, and subsequent successful synchronous send. Wiremock verifies exact HTTP delivery counts. The old application-defined notification and direct native notification paths both work. No live Telegram or production data, no automatic retry/exactly-once guarantee. Full local gate PASS: 100 unit/integration test executions (includes five separately executed fresh/legacy/CLI/Redis scenarios), 2 doctests, old consumer, runnable example build, rustfmt/check/strict and extra Clippy/build/diff, zero warnings. Tasks 33–38 complete; M7 review pending. M6 Tasks 31–32 remain blocked.

## Final scope and M7 review acceptance (2026-12-03)

The maintainer approved the SDK-bound release scope. Task 31 (unsupported SDK conveniences) is dispositioned as documented exclusions, not implemented; Task 32 is accepted for the supported subset. All future additions must follow the native SDK. M7 review fixes enforce reqwest retry::never after customization, confirm bot ID and webhook origin without path, assert four retained failure categories and credential-free failed job data on both workers, and execute the built consumer CLI with isolated configuration. The regression failed before the fix and passed afterward. Full M7 gate completed with exit 0: 100 test executions + 2 doctests, consumer CLI smoke, strict/extra Clippy, build and diff checks.

## Public API and safety audit

| Contract | Evidence |
|---|---|
| Native SDK boundary | src/lib.rs and docs/capabilities.md, actual Requester call in downstream fixture; no requirement to wrap every method. |
| Existing API | tests/fixtures/consumer/src/main.rs compiles original 0.1.0 calls; M1–M7 additions also exercised by downstream compile and HTTP fixtures. |
| Credential and webhook security | tests/laravel.rs, tests/inbound.rs, tests/commands.rs and tests/sp_compat.rs; per-bot auth, bounded envelopes, malformed/unknown cases, token rotation, sanitized errors and no hidden HTTP replay. |
| Callback and media | tests/keyboards.rs, tests/keyboard_transport.rs, tests/attachment_limits.rs and tests/files.rs; strict callback encoding, path/byte limits and validated response before write. |
| Queues and data | Fresh/legacy PG and native Database/Redis worker fixtures; unchanged schema and notification payload, correct terminal classifications, no token in jobs/failed jobs. |
| Scope and residual risks | docs/security.md documents native/raw paths, plaintext DB column, caller-owned authorization/replay, SDK gaps, and infrastructure not exercised. |

The locked consumer graph has one Laravel Rust 0.1.4 and one Queue 0.1.4, one teloxide-core 0.13.0, reqwest 0.12.28 for the SDK and 0.13.5 for Laravel. Existing manifest ranges were not narrowed or broadened. Rust 1.100.1 on macOS ARM was used; declared 1.99 MSRV was not independently tested. No dependency advisory scan or live Telegram/real payment/production application verification is claimed.

Final local candidate gate PASS: 100 unit/integration test executions (including five separately executed fresh/legacy/CLI/Redis scenarios), 2 doctests, isolated consumer CLI smoke, original and extended downstream API compile, fmt/check/strict and extra Clippy/build/rustdoc/diff; zero warnings. Cargo package --locked --offline --allow-dirty verified the candidate archive; required migration, source, license and docs included, agent metadata and consumer fixture excluded. No registry publication. Declared MSRV 1.99 is consistent with declared dependency MSRVs in the macOS ARM consumer graph; exact 1.99 compiler not tested. No dependency advisory scan/live Telegram/production verification. Version 1.0.0 approved; clean committed release archive verification follows.

## See Also

- [Capability scope](capabilities.md)
- [Security](security.md)
- [Upgrade](upgrade.md)
