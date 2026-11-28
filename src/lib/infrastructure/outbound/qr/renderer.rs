//! The QR-code renderer.

use fast_qr::QRBuilder;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum QrRenderError {
    #[error("the QR payload is too large to encode")]
    PayloadTooLarge,
}

#[derive(Debug, Default)]
#[non_exhaustive]
pub(crate) struct QrRenderer;

impl QrRenderer {
    pub(crate) fn render(payload: &str) -> Result<String, QrRenderError> {
        QRBuilder::new(payload)
            .build()
            .map(|code| code.to_str())
            .map_err(|_| QrRenderError::PayloadTooLarge)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::error::Error;

    const TOKEN: &str = "ABCD-EFGH";

    #[test]
    fn rendered_block_is_not_empty() -> Result<(), Box<dyn Error>> {
        // Act
        let rendered = QrRenderer::render(TOKEN)?;

        // Assert
        assert!(!rendered.trim().is_empty());
        Ok(())
    }

    #[test]
    fn rendered_block_is_stable_for_a_fixed_token() -> Result<(), Box<dyn Error>> {
        // Act
        let first = QrRenderer::render(TOKEN)?;
        let second = QrRenderer::render(TOKEN)?;

        // Assert
        assert_eq!(first, second);
        Ok(())
    }
}
