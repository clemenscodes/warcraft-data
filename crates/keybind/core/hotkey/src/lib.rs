#![no_std]

extern crate alloc;

mod ability_identity;
mod button_role;
mod error;
mod level_tokens;
mod target;
mod token;
mod virtual_key;

pub use ability_identity::AbilityIdentity;
pub use button_role::ButtonRole;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::HotkeyError;
use keybind_core_key::KeyCode;
use keybind_core_key::function::FunctionKey;
use keybind_core_key::letter::Letter;
pub use level_tokens::{LevelTokens, LevelTokensError};
pub use target::HotkeyTarget;
pub use token::{HotkeyToken, HotkeyTokenError};
pub use virtual_key::VirtualKey;

const FUNCTION_KEY_START: u32 = 111;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Hotkey {
    Letter { letter: Letter },
    FunctionKey { function_key: FunctionKey },
    VirtualKey { virtual_key: VirtualKey },
    LevelTokens { level_tokens: LevelTokens },
}

impl Layer for Hotkey {
    type Layer = DomainLayer;
}

impl ValueObject for Hotkey {}

impl Hotkey {
    pub fn maybe_first_token(&self) -> Option<HotkeyToken> {
        match self {
            Self::Letter { letter } => Some(HotkeyToken::from(*letter)),
            Self::FunctionKey { .. } => None,
            Self::VirtualKey { virtual_key } => virtual_key.maybe_token(),
            Self::LevelTokens { level_tokens } => Some(level_tokens.first_token()),
        }
    }

    pub fn count_levels(&self) -> usize {
        match self {
            Self::Letter { .. } | Self::FunctionKey { .. } | Self::VirtualKey { .. } => 1,
            Self::LevelTokens { level_tokens } => level_tokens.tokens().count(),
        }
    }

    pub fn has_grid_compatibility(&self) -> bool {
        self.maybe_first_token()
            .is_none_or(|token| token.maybe_letter().is_some())
    }
}

impl From<Letter> for Hotkey {
    fn from(letter: Letter) -> Self {
        Self::Letter { letter }
    }
}

impl From<FunctionKey> for Hotkey {
    fn from(function_key: FunctionKey) -> Self {
        Self::FunctionKey { function_key }
    }
}

impl From<VirtualKey> for Hotkey {
    fn from(virtual_key: VirtualKey) -> Self {
        Self::VirtualKey { virtual_key }
    }
}

impl From<LevelTokens> for Hotkey {
    fn from(level_tokens: LevelTokens) -> Self {
        Self::LevelTokens { level_tokens }
    }
}

impl From<HotkeyToken> for Hotkey {
    fn from(token: HotkeyToken) -> Self {
        match token {
            HotkeyToken::Letter { letter } => Self::from(letter),
            HotkeyToken::EscapeKey | HotkeyToken::MouseButton { .. } => {
                let key_code = KeyCode::from(token);
                let virtual_key = VirtualKey::from(key_code);
                Self::from(virtual_key)
            }
        }
    }
}

impl From<(HotkeyToken, usize)> for Hotkey {
    fn from((token, level_count): (HotkeyToken, usize)) -> Self {
        if level_count > 1 {
            let level_tokens = LevelTokens::from((token, level_count));
            Self::from(level_tokens)
        } else {
            Self::from(token)
        }
    }
}

impl FromStr for Hotkey {
    type Err = HotkeyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.contains(',') {
            let level_tokens: LevelTokens = text.parse()?;
            return Ok(Self::from(level_tokens));
        }
        let ordinal_text = text.strip_prefix(['f', 'F']);
        if let Some(Ok(ordinal)) = ordinal_text.map(str::parse::<u8>)
            && let Ok(function_key) = FunctionKey::try_from(FUNCTION_KEY_START + u32::from(ordinal))
        {
            return Ok(Self::from(function_key));
        }
        if let Ok(character) = text.parse::<char>()
            && let Ok(letter) = Letter::try_from(character)
        {
            return Ok(Self::from(letter));
        }
        let code = text.parse::<u32>();
        code.map(VirtualKey::from)
            .map(Self::from)
            .map_err(|_| HotkeyError::from(text))
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Letter { letter } => write!(formatter, "{letter}"),
            Self::FunctionKey { function_key } => write!(formatter, "{function_key}"),
            Self::VirtualKey { virtual_key } => write!(formatter, "{virtual_key}"),
            Self::LevelTokens { level_tokens } => write!(formatter, "{level_tokens}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec::Vec;
    use keybind_core_key::mouse::MouseButton;

    mod fixture {
        use super::{Hotkey, HotkeyToken, Letter};

        pub fn letter_factory(character: char) -> Letter {
            Letter::try_from(character).unwrap()
        }

        pub fn token_factory(character: char) -> HotkeyToken {
            HotkeyToken::from(letter_factory(character))
        }

        pub fn hotkey_factory(text: &str) -> Hotkey {
            text.parse().unwrap()
        }
    }

    #[test]
    fn a_letter_in_any_case_makes_the_hotkey_of_that_letter() {
        let texts = ["q", "Q", "w", "f"];

        let hotkeys = texts.map(str::parse);

        let letters = ['Q', 'Q', 'W', 'F'].map(fixture::letter_factory);
        assert_eq!(hotkeys, letters.map(|letter| Ok(Hotkey::Letter { letter })));
    }

    #[test]
    fn a_function_key_in_any_case_makes_the_hotkey_of_that_key() {
        let texts = ["f3", "F3", "F1", "F12"];

        let hotkeys = texts.map(fixture::hotkey_factory);

        let function_keys = [114, 114, 112, 123].map(|code| FunctionKey::try_from(code).unwrap());
        assert_eq!(hotkeys, function_keys.map(Hotkey::from));
        assert_eq!(
            hotkeys.map(|hotkey| hotkey.to_string()),
            ["F3", "F3", "F1", "F12"]
        );
    }

    #[test]
    fn a_number_makes_the_hotkey_of_a_virtual_key() {
        let texts = ["27", "9", "512", "0"];

        let hotkeys = texts.map(fixture::hotkey_factory);

        let virtual_keys = [27, 9, 512, 0].map(VirtualKey::from);
        assert_eq!(hotkeys, virtual_keys.map(Hotkey::from));
        assert_eq!(hotkeys.map(|hotkey| hotkey.to_string()), texts);
    }

    #[test]
    fn tokens_between_commas_make_the_hotkey_of_several_levels() {
        let texts = ["Q,W,E", "Q,Q", " q , 27 "];

        let hotkeys = texts.map(fixture::hotkey_factory);

        assert_eq!(
            hotkeys.map(|hotkey| hotkey.to_string()),
            ["Q,W,E", "Q,Q", "Q,Esc"]
        );
        assert_eq!(hotkeys.map(|hotkey| hotkey.count_levels()), [3, 2, 2]);
    }

    #[test]
    fn a_text_that_names_no_hotkey_is_an_error() {
        let texts = ["", " Q", "F0", "F13", "Escape", "-1", "1x"];

        let hotkeys = texts.map(Hotkey::from_str);

        assert_eq!(hotkeys, texts.map(|text| Err(HotkeyError::from(text))));
    }

    #[test]
    fn tokens_that_make_no_levels_are_an_error() {
        let text = "Q,";

        let hotkey = Hotkey::from_str(text);

        let token_error = HotkeyTokenError::from("");
        let level_tokens_error = LevelTokensError::from(token_error);
        assert_eq!(hotkey, Err(HotkeyError::from(level_tokens_error)));
    }

    #[test]
    fn a_letter_reads_as_its_character() {
        let hotkey = Hotkey::from(fixture::letter_factory('w'));

        let text = hotkey.to_string();

        assert_eq!(text, "W");
    }

    #[test]
    fn every_hotkey_with_a_token_has_a_first_token() {
        let hotkeys = ["Q", "27", "6", "W,E", "F5", "512"].map(fixture::hotkey_factory);

        let tokens = hotkeys.map(|hotkey| hotkey.maybe_first_token());

        let mouse_button = MouseButton::ForwardButton;
        let expectation = [
            Some(fixture::token_factory('Q')),
            Some(HotkeyToken::EscapeKey),
            Some(HotkeyToken::MouseButton { mouse_button }),
            Some(fixture::token_factory('W')),
            None,
            None,
        ];
        assert_eq!(tokens, expectation);
    }

    #[test]
    fn a_hotkey_without_several_levels_has_a_single_level() {
        let hotkeys = ["Q", "27", "F5"].map(fixture::hotkey_factory);

        let level_counts = hotkeys.map(|hotkey| hotkey.count_levels());

        assert_eq!(level_counts, [1, 1, 1]);
    }

    #[test]
    fn a_letter_of_the_grid_replaces_every_hotkey_but_escape_and_the_mouse() {
        let hotkeys = ["Q", "Q,Q", "F5", "512", "27", "5"].map(fixture::hotkey_factory);

        let hotkeys = hotkeys.into_iter().filter(Hotkey::has_grid_compatibility);

        let texts = Vec::from_iter(hotkeys.map(|hotkey| hotkey.to_string()));
        assert_eq!(texts, ["Q", "Q,Q", "F5", "512"]);
    }

    #[test]
    fn a_token_makes_a_hotkey_with_the_count_of_its_levels() {
        let token = fixture::token_factory('F');

        let hotkeys = [0, 1, 2, 3, 4, 9].map(|level_count| Hotkey::from((token, level_count)));

        let texts = hotkeys.map(|hotkey| hotkey.to_string());
        assert_eq!(texts, ["F", "F", "F,F", "F,F,F", "F,F,F,F", "F,F,F,F"]);
    }

    #[test]
    fn a_token_of_no_letter_makes_the_hotkey_of_its_virtual_key() {
        let mouse_button = MouseButton::BackButton;
        let tokens = [
            HotkeyToken::EscapeKey,
            HotkeyToken::MouseButton { mouse_button },
        ];

        let hotkeys = tokens.map(Hotkey::from);

        let expectation = [27, 5].map(VirtualKey::from).map(Hotkey::from);
        assert_eq!(hotkeys, expectation);
    }
}
