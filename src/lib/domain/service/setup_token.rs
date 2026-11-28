//! The `SetupToken` domain service.

use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;

pub(crate) const SETUP_TOKEN_LENGTH: usize = 8;

const DISPLAY_SEPARATOR_POSITION: usize = 4;

const DOMAIN_SEPARATION_PREFIX: &[u8] = b"mnemorium/root-admin-setup/v1";

const CROCKFORD_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[derive(Debug, Default)]
#[non_exhaustive]
pub(crate) struct SetupTokenDeriver;

impl SetupTokenDeriver {
    #[must_use]
    pub(crate) fn derive(pepper: &str, nonce: &str) -> String {
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(pepper.as_bytes()) else {
            return String::new();
        };
        mac.update(DOMAIN_SEPARATION_PREFIX);
        mac.update(nonce.as_bytes());
        let digest = mac.finalize().into_bytes();

        let mut bits: u64 = 0;
        for byte in digest.iter().take(5) {
            bits = bits.wrapping_shl(8) | u64::from(*byte);
        }

        let mut token = String::with_capacity(SETUP_TOKEN_LENGTH);
        let mut shift = 35u32;
        for _ in 0..SETUP_TOKEN_LENGTH {
            let index = usize::try_from(bits.wrapping_shr(shift) & 0x1F).ok();
            if let Some(symbol) = index.and_then(|position| CROCKFORD_ALPHABET.get(position)) {
                token.push(char::from(*symbol));
            }
            shift = shift.saturating_sub(5);
        }
        token
    }

    #[must_use]
    pub(crate) fn display(token: &str) -> String {
        let mut shown = String::with_capacity(SETUP_TOKEN_LENGTH + 1);
        for (position, character) in token.chars().enumerate() {
            if position == DISPLAY_SEPARATOR_POSITION {
                shown.push('-');
            }
            shown.push(character);
        }
        shown
    }

    #[must_use]
    pub(crate) fn normalize(submitted: &str) -> String {
        submitted
            .chars()
            .filter(|character| *character != '-' && !character.is_whitespace())
            .map(|character| match character.to_ascii_uppercase() {
                'I' | 'L' => '1',
                'O' => '0',
                other => other,
            })
            .collect()
    }

    #[must_use]
    pub(crate) fn verify(pepper: &str, nonce: &str, submitted: &str) -> bool {
        let expected = Self::derive(pepper, nonce);
        let normalized = Self::normalize(submitted);
        constant_time_eq(expected.as_bytes(), normalized.as_bytes())
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left_byte, right_byte) in left.iter().zip(right) {
        difference |= left_byte ^ right_byte;
    }
    difference == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::error::Error;

    const PEPPER: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";

    fn alphabet_contains(character: char) -> bool {
        CROCKFORD_ALPHABET
            .iter()
            .any(|symbol| char::from(*symbol) == character)
    }

    // proves: SCN-AUTHENTICATION-002-A — Business rule
    #[test]
    fn setup_token_deriver_samples_follow_declared_shape() -> Result<(), Box<dyn Error>> {
        // Act & Assert
        (move |pepper: &str, samples: usize| -> Result<(), Box<dyn Error>> {
            for sample in 0..samples {
                let nonce = format!("{sample:064x}");
                let token = SetupTokenDeriver::derive(pepper, &nonce);

                assert_eq!(token.chars().count(), SETUP_TOKEN_LENGTH);
                assert!(
                    token.chars().all(alphabet_contains),
                    "{token:?} carries a character outside the declared alphabet"
                );
                let shown = SetupTokenDeriver::display(&token);
                assert_eq!(shown.chars().count(), SETUP_TOKEN_LENGTH + 1);
                assert_eq!(shown.chars().nth(DISPLAY_SEPARATOR_POSITION), Some('-'));
                assert_eq!(
                    SetupTokenDeriver::normalize(&shown).chars().count(),
                    SETUP_TOKEN_LENGTH
                );
            }
            Ok(())
        })(PEPPER, 1_000)
    }

    #[test]
    fn setup_token_deriver_same_inputs_derive_the_same_token() {
        // Arrange
        let nonce = "a".repeat(64);

        // Act
        let first = SetupTokenDeriver::derive(PEPPER, &nonce);
        let second = SetupTokenDeriver::derive(PEPPER, &nonce);

        // Assert
        assert_eq!(first, second);
    }

    #[test]
    fn setup_token_deriver_a_different_nonce_changes_the_token() {
        // Arrange
        let first_nonce = "a".repeat(64);
        let second_nonce = "b".repeat(64);

        // Act
        let first = SetupTokenDeriver::derive(PEPPER, &first_nonce);
        let second = SetupTokenDeriver::derive(PEPPER, &second_nonce);

        // Assert
        assert_ne!(first, second);
    }

    #[test]
    fn setup_token_deriver_a_different_pepper_changes_the_token() {
        // Arrange
        let nonce = "a".repeat(64);
        let other_pepper = "c".repeat(64);

        // Act
        let first = SetupTokenDeriver::derive(PEPPER, &nonce);
        let second = SetupTokenDeriver::derive(&other_pepper, &nonce);

        // Assert
        assert_ne!(first, second);
    }

    #[test]
    fn setup_token_deriver_normalization_reads_case_dash_and_confusable_characters() {
        // Arrange
        let nonce = "e".repeat(64);
        let token = SetupTokenDeriver::derive(PEPPER, &nonce);
        let folded = token.to_ascii_lowercase();
        let unsigned = folded.replace('-', "");
        let confusable = unsigned.replace('0', "o").replace('1', "i");
        let confusable_l = unsigned.replace('0', "o").replace('1', "l");

        // Act & Assert
        assert!(SetupTokenDeriver::verify(PEPPER, &nonce, &folded));
        assert!(SetupTokenDeriver::verify(PEPPER, &nonce, &unsigned));
        assert!(SetupTokenDeriver::verify(PEPPER, &nonce, &confusable));
        assert!(SetupTokenDeriver::verify(PEPPER, &nonce, &confusable_l));
        assert!(SetupTokenDeriver::verify(
            PEPPER,
            &nonce,
            &format!(" {} ", SetupTokenDeriver::display(&token))
        ));
    }

    #[test]
    fn setup_token_deriver_a_wrong_token_is_refused() {
        // Arrange
        let nonce = "f".repeat(64);
        let token = SetupTokenDeriver::derive(PEPPER, &nonce);
        let wrong_token = (|token: &str| {
            let mut characters = token.chars();
            let replacement = match characters.next() {
                Some('0') => '1',
                _ => '0',
            };
            format!("{replacement}{}", characters.collect::<String>())
        })(&token);

        // Act & Assert
        assert!(!SetupTokenDeriver::verify(PEPPER, &nonce, &wrong_token));
        assert!(!SetupTokenDeriver::verify(PEPPER, &nonce, ""));
    }

    #[test]
    fn constant_time_comparison_reports_equality_without_early_exit() {
        // Act & Assert
        assert!(constant_time_eq(b"ABCDEFGH", b"ABCDEFGH"));
        assert!(!constant_time_eq(b"ABCDEFGH", b"ABCDEFGI"));
        assert!(!constant_time_eq(b"ABCDEFGH", b"ABCDEFG"));
    }
}
