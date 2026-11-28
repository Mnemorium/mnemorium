//! The `PasswordPolicy` domain service.

const PASSWORD_MIN_LENGTH: usize = 8;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PasswordPolicyError {
    #[error("password must contain at least one symbol")]
    PasswordMissingSymbol,
    #[error("password must be at least {PASSWORD_MIN_LENGTH} characters long")]
    PasswordTooShort,
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct PasswordPolicy {
    min_length: usize,
    require_symbol: bool,
}

impl PasswordPolicy {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            min_length: PASSWORD_MIN_LENGTH,
            require_symbol: true,
        }
    }

    pub(crate) fn validate(&self, password: &str) -> Result<(), PasswordPolicyError> {
        if password.chars().count() < self.min_length {
            return Err(PasswordPolicyError::PasswordTooShort);
        }
        if self.require_symbol
            && !password
                .chars()
                .any(|character| !character.is_alphanumeric())
        {
            return Err(PasswordPolicyError::PasswordMissingSymbol);
        }
        Ok(())
    }
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // proves: SCN-AUTHENTICATION-018-A — Positive
    #[rstest]
    #[case::with_letter_and_symbol("password!")]
    #[case::with_digit_and_symbol("12345678#")]
    #[case::only_symbols("!#$%&*()-_")]
    #[case::exactly_min_length("p4ssw0rd+")]
    fn password_policy_valid_password_accepted(#[case] password: &str) {
        // Act & Assert
        let result = PasswordPolicy::new().validate(password);
        assert_eq!(result, Ok(()));
    }

    // proves: SCN-AUTHENTICATION-018-B — Negative
    #[rstest]
    #[case::seven_characters("aB3!xYz")]
    #[case::empty("")]
    fn password_policy_short_password_rejected(#[case] password: &str) {
        // Act
        let result = PasswordPolicy::new().validate(password);

        // Assert
        assert_eq!(result, Err(PasswordPolicyError::PasswordTooShort));
    }

    // proves: SCN-AUTHENTICATION-018-C — Negative
    #[rstest]
    #[case::letters_only("password")]
    #[case::digits_only("12345678")]
    #[case::letters_and_digits("password123")]
    fn password_policy_password_without_symbol_rejected(#[case] password: &str) {
        // Act
        let result = PasswordPolicy::new().validate(password);

        // Assert
        assert_eq!(result, Err(PasswordPolicyError::PasswordMissingSymbol));
    }
}
