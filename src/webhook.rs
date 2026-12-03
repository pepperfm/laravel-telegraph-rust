/// A bot command parsed from a Telegram message.
#[derive(Debug, PartialEq, Eq)]
pub struct Command<'a> {
    pub name: &'a str,
    pub arguments: &'a str,
}

/// Recognize an explicit leading slash command addressed to this bot.
pub fn parse_command<'a>(text: &'a str, bot_username: &str) -> Option<Command<'a>> {
    let text = text.strip_prefix('/')?;
    let (head, arguments) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let name = match head.split_once('@') {
        Some((name, username)) if !username.is_empty() && username.eq_ignore_ascii_case(bot_username) => name,
        Some(_) => return None,
        None => head,
    };
    if name.is_empty()
        || name.len() > 32
        || !name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
    {
        return None;
    }
    Some(Command {
        name,
        arguments: arguments.trim_start(),
    })
}

pub(crate) fn valid_secret(secret: &str) -> bool {
    (1..=256).contains(&secret.len())
        && secret
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

/// Compare Telegram's X-Telegram-Bot-Api-Secret-Token against a configured secret.
pub fn verify_webhook_secret(expected: &str, provided: Option<&str>) -> bool {
    use subtle::ConstantTimeEq;
    valid_secret(expected) && provided.is_some_and(|value| bool::from(expected.as_bytes().ct_eq(value.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_scoped_to_the_bot() {
        assert_eq!(
            parse_command("/release@SP_bot 2.7.0 release notes", "sp_bot"),
            Some(Command {
                name: "release",
                arguments: "2.7.0 release notes"
            })
        );
        assert_eq!(parse_command("/start@other_bot", "sp_bot"), None);
        assert_eq!(parse_command("hello /start", "sp_bot"), None);
        assert_eq!(parse_command("/start", "sp_bot").map(|c| c.name), Some("start"));
    }

    #[test]
    fn webhook_secret_fails_closed() {
        assert!(verify_webhook_secret("abc-123", Some("abc-123")));
        assert!(!verify_webhook_secret("abc-123", Some("abc-124")));
        assert!(!verify_webhook_secret("abc-123", None));
        assert!(!verify_webhook_secret("", Some("")));
    }
}
