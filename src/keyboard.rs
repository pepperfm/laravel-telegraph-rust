use teloxide_core::types::{
    ButtonRequest, CopyTextButton, InlineKeyboardButton, InlineKeyboardButtonKind, InlineKeyboardMarkup,
    KeyboardButton, KeyboardButtonPollType, KeyboardMarkup, LoginUrl, ReplyMarkup, WebAppInfo,
};
use url::Url;

use crate::{CallbackData, InvalidRequest, callback::validate_callback_length};

fn label(value: &str) -> Result<(), InvalidRequest> {
    if value.trim().is_empty() {
        return Err(InvalidRequest::new("Keyboard button label cannot be empty"));
    }
    Ok(())
}

fn https(url: &Url) -> Result<(), InvalidRequest> {
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err(InvalidRequest::new("Keyboard web app and login URLs require HTTPS"));
    }
    Ok(())
}

fn validate_inline_button(button: &InlineKeyboardButton) -> Result<(), InvalidRequest> {
    label(&button.text)?;
    match &button.kind {
        InlineKeyboardButtonKind::CallbackData(data) => validate_callback_length(data),
        InlineKeyboardButtonKind::Url(url) if !matches!(url.scheme(), "http" | "https" | "tg") => Err(
            InvalidRequest::new("Inline keyboard URL requires HTTP, HTTPS or tg scheme"),
        ),
        InlineKeyboardButtonKind::WebApp(info) => https(&info.url),
        InlineKeyboardButtonKind::LoginUrl(info) => https(&info.url),
        InlineKeyboardButtonKind::CopyText(info) if !(1..=256).contains(&info.text.chars().count()) => {
            Err(InvalidRequest::new("Copy text must contain 1 to 256 characters"))
        }
        _ => Ok(()),
    }
}

fn validate_reply_button(button: &KeyboardButton) -> Result<(), InvalidRequest> {
    label(&button.text)?;
    if let Some(ButtonRequest::WebApp(info)) = &button.request {
        https(&info.url)?;
    }
    Ok(())
}

fn width(value: u8) -> Result<u8, InvalidRequest> {
    if !(1..=100).contains(&value) {
        return Err(InvalidRequest::new("Keyboard button width must be 1 to 100 percent"));
    }
    Ok(value)
}

/// A native inline button with a local layout width.
#[derive(Clone, Debug)]
pub struct Button {
    native: InlineKeyboardButton,
    width: Option<u8>,
}

impl Button {
    pub fn from_native(native: InlineKeyboardButton) -> Result<Self, InvalidRequest> {
        validate_inline_button(&native)?;
        Ok(Self { native, width: None })
    }

    pub fn action(text: impl Into<String>, action: impl AsRef<str>) -> Result<Self, InvalidRequest> {
        Self::raw_callback(text, CallbackData::new(action)?.encode())
    }

    pub fn param(mut self, key: impl AsRef<str>, value: impl ToString) -> Result<Self, InvalidRequest> {
        let InlineKeyboardButtonKind::CallbackData(data) = &self.native.kind else {
            return Err(InvalidRequest::new("Only legacy callback buttons accept parameters"));
        };
        let data = CallbackData::decode(data)?.param(key, value)?;
        self.native.kind = InlineKeyboardButtonKind::CallbackData(data.encode());
        Ok(self)
    }

    pub fn raw_callback(text: impl Into<String>, data: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::callback(text.into(), data.into()))
    }

    pub fn url(text: impl Into<String>, url: Url) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::url(text.into(), url))
    }

    pub fn web_app(text: impl Into<String>, url: Url) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::web_app(text.into(), WebAppInfo { url }))
    }

    pub fn login_url(text: impl Into<String>, login: LoginUrl) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::login(text.into(), login))
    }

    pub fn switch_inline_query(text: impl Into<String>, query: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::switch_inline_query(text.into(), query.into()))
    }

    pub fn switch_inline_query_current_chat(
        text: impl Into<String>,
        query: impl Into<String>,
    ) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::switch_inline_query_current_chat(
            text.into(),
            query.into(),
        ))
    }

    pub fn copy_text(text: impl Into<String>, value: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::from_native(InlineKeyboardButton::copy_text_button(
            text.into(),
            CopyTextButton { text: value.into() },
        ))
    }

    pub fn width(mut self, percent: u8) -> Result<Self, InvalidRequest> {
        self.width = Some(width(percent)?);
        Ok(self)
    }

    pub fn label(&self) -> &str {
        &self.native.text
    }
    pub fn into_native(self) -> InlineKeyboardButton {
        self.native
    }
}

/// A native reply button with a local layout width.
#[derive(Clone, Debug)]
pub struct ReplyButton {
    native: KeyboardButton,
    width: Option<u8>,
}

impl ReplyButton {
    pub fn from_native(native: KeyboardButton) -> Result<Self, InvalidRequest> {
        validate_reply_button(&native)?;
        Ok(Self { native, width: None })
    }

    pub fn text(text: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::from_native(KeyboardButton::new(text.into()))
    }

    fn request(text: impl Into<String>, request: ButtonRequest) -> Result<Self, InvalidRequest> {
        Self::from_native(KeyboardButton::new(text.into()).request(request))
    }

    pub fn contact(text: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::request(text, ButtonRequest::Contact)
    }

    pub fn location(text: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::request(text, ButtonRequest::Location)
    }

    pub fn poll(text: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::request(text, ButtonRequest::Poll(KeyboardButtonPollType::Regular))
    }

    pub fn quiz(text: impl Into<String>) -> Result<Self, InvalidRequest> {
        Self::request(text, ButtonRequest::Poll(KeyboardButtonPollType::Quiz))
    }

    pub fn web_app(text: impl Into<String>, url: Url) -> Result<Self, InvalidRequest> {
        Self::request(text, ButtonRequest::WebApp(WebAppInfo { url }))
    }

    pub fn width(mut self, percent: u8) -> Result<Self, InvalidRequest> {
        self.width = Some(width(percent)?);
        Ok(self)
    }

    pub fn label(&self) -> &str {
        &self.native.text
    }
    pub fn into_native(self) -> KeyboardButton {
        self.native
    }
}

// Consecutive weighted additions form one group. Explicit rows are independent
// groups with exact equal default widths (no floating-point rounding).
#[derive(Clone, Debug)]
struct LayoutGroup<T> {
    buttons: Vec<T>,
    columns: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Keyboard {
    groups: Vec<LayoutGroup<Button>>,
    rtl: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReplyKeyboard {
    groups: Vec<LayoutGroup<ReplyButton>>,
    rtl: bool,
    options: KeyboardMarkup,
}

macro_rules! layout {
    ($keyboard:ident, $button:ident, $native:ty) => {
        impl $keyboard {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn row(mut self, buttons: impl IntoIterator<Item = $button>) -> Result<Self, InvalidRequest> {
                let mut buttons: Vec<_> = buttons.into_iter().collect();
                if buttons.is_empty() {
                    return Err(InvalidRequest::new("Keyboard row cannot be empty"));
                }
                let columns = Some(buttons.len());
                for button in &mut buttons {
                    button.width = None;
                }
                self.groups.push(LayoutGroup { buttons, columns });
                Ok(self)
            }

            /// Pack consecutive weighted additions together, preserving explicit row boundaries.
            pub fn buttons(mut self, buttons: impl IntoIterator<Item = $button>) -> Self {
                let mut buttons: Vec<_> = buttons.into_iter().collect();
                if buttons.is_empty() {
                    return self;
                }
                if let Some(group) = self.groups.last_mut().filter(|group| group.columns.is_none()) {
                    group.buttons.append(&mut buttons);
                } else {
                    self.groups.push(LayoutGroup {
                        buttons,
                        columns: None,
                    });
                }
                self
            }

            pub fn chunk(mut self, size: usize) -> Result<Self, InvalidRequest> {
                if size == 0 {
                    return Err(InvalidRequest::new("Keyboard chunk size must be positive"));
                }
                let mut buttons = std::mem::take(&mut self.groups)
                    .into_iter()
                    .flat_map(|group| group.buttons);
                loop {
                    let row: Vec<_> = buttons.by_ref().take(size).collect();
                    if row.is_empty() {
                        break;
                    }
                    self = self.row(row)?;
                }
                Ok(self)
            }

            pub fn find(&self, label: &str) -> Option<&$button> {
                self.groups
                    .iter()
                    .flat_map(|group| &group.buttons)
                    .find(|button| button.label() == label)
            }

            /// Replace matching labels; unspecified width inherits the original width.
            pub fn replace(mut self, label: &str, replacement: $button) -> Self {
                for button in self.groups.iter_mut().flat_map(|group| &mut group.buttons) {
                    if button.label() == label {
                        let width = replacement.width.or(button.width);
                        *button = replacement.clone();
                        button.width = width;
                    }
                }
                self
            }

            /// Delete all matching labels and repack weighted additions.
            pub fn delete(mut self, label: &str) -> Self {
                for group in &mut self.groups {
                    group.buttons.retain(|button| button.label() != label);
                }
                self.groups.retain(|group| !group.buttons.is_empty());
                self
            }

            pub fn flatten(mut self) -> Self {
                self.groups = self
                    .groups
                    .drain(..)
                    .flat_map(|group| group.buttons)
                    .map(|mut button| {
                        button.width = None;
                        LayoutGroup {
                            buttons: vec![button],
                            columns: Some(1),
                        }
                    })
                    .collect();
                self
            }

            pub fn right_to_left(mut self, enabled: bool) -> Self {
                self.rtl = enabled;
                self
            }
            pub fn is_empty(&self) -> bool {
                self.groups.is_empty()
            }

            fn native_rows(&self) -> Vec<Vec<$native>> {
                let mut rows = Vec::new();
                for group in &self.groups {
                    let columns = group.columns.unwrap_or(1) as u128;
                    let capacity = 100 * columns;
                    let mut row = Vec::new();
                    let mut used = 0;
                    for button in &group.buttons {
                        let weight = button.width.map_or(100, |width| u128::from(width) * columns);
                        if used + weight > capacity {
                            rows.push(std::mem::take(&mut row));
                            used = 0;
                        }
                        row.push(button.native.clone());
                        used += weight;
                    }
                    if !row.is_empty() {
                        rows.push(row);
                    }
                }
                if self.rtl {
                    rows.iter_mut().for_each(|row| row.reverse());
                }
                rows
            }
        }
    };
}
layout!(Keyboard, Button, InlineKeyboardButton);
layout!(ReplyKeyboard, ReplyButton, KeyboardButton);

impl Keyboard {
    pub fn from_markup(markup: InlineKeyboardMarkup) -> Result<Self, InvalidRequest> {
        let mut keyboard = Self::new();
        for row in markup.inline_keyboard {
            keyboard = keyboard.row(
                row.into_iter()
                    .map(Button::from_native)
                    .collect::<Result<Vec<_>, _>>()?,
            )?;
        }
        Ok(keyboard)
    }

    pub fn build(&self) -> Result<InlineKeyboardMarkup, InvalidRequest> {
        // An empty inline markup is valid for clearing an already-sent keyboard.
        Ok(InlineKeyboardMarkup::new(self.native_rows()))
    }
}

impl ReplyKeyboard {
    pub fn from_markup(mut markup: KeyboardMarkup) -> Result<Self, InvalidRequest> {
        let mut keyboard = Self::new();
        for row in std::mem::take(&mut markup.keyboard) {
            keyboard = keyboard.row(
                row.into_iter()
                    .map(ReplyButton::from_native)
                    .collect::<Result<Vec<_>, _>>()?,
            )?;
        }
        validate_placeholder(&markup.input_field_placeholder, true)?;
        keyboard.options = markup;
        Ok(keyboard)
    }

    pub fn persistent(mut self, enabled: bool) -> Self {
        self.options.is_persistent = enabled;
        self
    }
    pub fn resize(mut self, enabled: bool) -> Self {
        self.options.resize_keyboard = enabled;
        self
    }
    pub fn one_time(mut self, enabled: bool) -> Self {
        self.options.one_time_keyboard = enabled;
        self
    }
    pub fn selective(mut self, enabled: bool) -> Self {
        self.options.selective = enabled;
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Result<Self, InvalidRequest> {
        let text = text.into();
        validate_placeholder(&text, false)?;
        self.options.input_field_placeholder = text;
        Ok(self)
    }

    pub fn build(&self) -> Result<KeyboardMarkup, InvalidRequest> {
        if self.is_empty() {
            return Err(InvalidRequest::new("Reply keyboard cannot be empty"));
        }
        let mut markup = self.options.clone();
        markup.keyboard = self.native_rows();
        Ok(markup)
    }
}

fn validate_placeholder(text: &str, allow_empty: bool) -> Result<(), InvalidRequest> {
    if (text.is_empty() && !allow_empty) || text.chars().count() > 64 {
        return Err(InvalidRequest::new(
            "Keyboard placeholder must contain 1 to 64 characters",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpecialButton {
    Pay,
    Game,
}

pub(crate) fn validate_special_markup(
    markup: &InlineKeyboardMarkup,
    special: SpecialButton,
) -> Result<(), InvalidRequest> {
    validate_inline_markup_for(markup, false, Some(special))
}

pub(crate) fn validate_inline_markup(markup: &InlineKeyboardMarkup, business: bool) -> Result<(), InvalidRequest> {
    validate_inline_markup_for(markup, business, None)
}

fn validate_inline_markup_for(
    markup: &InlineKeyboardMarkup,
    business: bool,
    special: Option<SpecialButton>,
) -> Result<(), InvalidRequest> {
    if let Some(special) = special
        && let Some(first) = markup.inline_keyboard.first().and_then(|row| row.first())
        && special_button(&first.kind) != Some(special)
    {
        return Err(InvalidRequest::new(
            "First inline button must match the payment or game endpoint",
        ));
    }
    for (row_index, row) in markup.inline_keyboard.iter().enumerate() {
        if row.is_empty() {
            return Err(InvalidRequest::new("Inline keyboard row cannot be empty"));
        }
        for (column_index, button) in row.iter().enumerate() {
            validate_inline_button(button)?;
            if let Some(kind) = special_button(&button.kind)
                && (Some(kind) != special || row_index != 0 || column_index != 0)
            {
                return Err(InvalidRequest::new(
                    "Payment and game buttons are only allowed first on their dedicated endpoint",
                ));
            }
            if business
                && matches!(
                    &button.kind,
                    InlineKeyboardButtonKind::WebApp(_)
                        | InlineKeyboardButtonKind::SwitchInlineQuery(_)
                        | InlineKeyboardButtonKind::SwitchInlineQueryCurrentChat(_)
                        | InlineKeyboardButtonKind::SwitchInlineQueryChosenChat(_)
                )
            {
                return Err(InvalidRequest::new(
                    "Inline button type is not supported for business messages",
                ));
            }
        }
    }
    Ok(())
}

fn special_button(kind: &InlineKeyboardButtonKind) -> Option<SpecialButton> {
    match kind {
        InlineKeyboardButtonKind::Pay(_) => Some(SpecialButton::Pay),
        InlineKeyboardButtonKind::CallbackGame(_) => Some(SpecialButton::Game),
        _ => None,
    }
}

pub(crate) fn validate_markup(markup: Option<&ReplyMarkup>, business: bool) -> Result<(), InvalidRequest> {
    match markup {
        None => Ok(()),
        Some(ReplyMarkup::InlineKeyboard(markup)) => validate_inline_markup(markup, business),
        Some(_) if business => Err(InvalidRequest::new("Business messages only support inline keyboards")),
        Some(ReplyMarkup::Keyboard(markup)) => {
            if markup.keyboard.is_empty() || markup.keyboard.iter().any(Vec::is_empty) {
                return Err(InvalidRequest::new("Reply keyboard and its rows cannot be empty"));
            }
            validate_placeholder(&markup.input_field_placeholder, true)?;
            for button in markup.keyboard.iter().flatten() {
                validate_reply_button(button)?;
            }
            Ok(())
        }
        Some(ReplyMarkup::ForceReply(markup)) => {
            if let Some(text) = &markup.input_field_placeholder {
                validate_placeholder(text, false)?;
            }
            Ok(())
        }
        Some(ReplyMarkup::KeyboardRemove(_)) => Ok(()),
    }
}
