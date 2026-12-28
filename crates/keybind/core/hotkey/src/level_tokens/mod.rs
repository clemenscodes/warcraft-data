mod error;

use crate::token::HotkeyToken;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt;
use core::iter;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::LevelTokensError;

const HIGHER_LEVEL_COUNT: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LevelTokens {
    first_token: HotkeyToken,
    higher_tokens: [Option<HotkeyToken>; HIGHER_LEVEL_COUNT],
}

impl Layer for LevelTokens {
    type Layer = DomainLayer;
}

impl ValueObject for LevelTokens {}

impl LevelTokens {
    pub fn first_token(&self) -> HotkeyToken {
        self.first_token
    }

    pub fn tokens(&self) -> impl Iterator<Item = HotkeyToken> {
        iter::once(self.first_token).chain(self.higher_tokens.into_iter().flatten())
    }
}

impl From<(HotkeyToken, usize)> for LevelTokens {
    fn from((first_token, level_count): (HotkeyToken, usize)) -> Self {
        let higher_tokens = [2, 3, 4].map(|level| (level <= level_count).then_some(first_token));
        Self {
            first_token,
            higher_tokens,
        }
    }
}

impl TryFrom<&[HotkeyToken]> for LevelTokens {
    type Error = LevelTokensError;

    fn try_from(tokens: &[HotkeyToken]) -> Result<Self, Self::Error> {
        match tokens {
            [first_token, tail_tokens @ ..] if tail_tokens.len() <= HIGHER_LEVEL_COUNT => {
                let first_token = *first_token;
                let higher_tokens = [0, 1, 2].map(|index| tail_tokens.get(index).copied());
                Ok(Self {
                    first_token,
                    higher_tokens,
                })
            }
            _ => Err(LevelTokensError::from(tokens.len())),
        }
    }
}

impl FromStr for LevelTokens {
    type Err = LevelTokensError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<HotkeyToken> = text.split(',').map(str::parse).collect::<Result<_, _>>()?;
        Self::try_from(tokens.as_slice())
    }
}

impl fmt::Display for LevelTokens {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texts = self.tokens().map(|token| token.to_string());
        let texts = Vec::from_iter(texts);
        formatter.write_str(&texts.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::HotkeyTokenError;

    #[test]
    fn tokens_between_commas_are_the_tokens_of_the_levels() {
        let text = "Q, w ,27,5";

        let level_tokens: LevelTokens = text.parse().unwrap();

        assert_eq!(level_tokens.tokens().count(), 4);
        assert_eq!(level_tokens.first_token(), "Q".parse().unwrap());
        assert_eq!(level_tokens.to_string(), "Q,W,Esc,Mouse4");
    }

    #[test]
    fn a_text_between_commas_that_names_no_token_is_an_error() {
        let text = "Q,F5";

        let level_tokens = LevelTokens::from_str(text);

        let token_error = HotkeyTokenError::from("F5");
        assert_eq!(level_tokens, Err(LevelTokensError::from(token_error)));
    }

    #[test]
    fn no_token_and_more_tokens_than_levels_are_errors() {
        let token = HotkeyToken::EscapeKey;

        let level_tokens = [
            LevelTokens::try_from([].as_slice()),
            LevelTokens::try_from([token; 5].as_slice()),
        ];

        assert_eq!(level_tokens, [0, 5].map(LevelTokensError::from).map(Err));
    }
}
