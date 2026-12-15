use thiserror::Error;

#[derive(Error, Debug)]
pub enum ShieldBomError {
    #[error("Unsupported SBOM format: {0}")]
    UnsupportedFormat(String),

    #[error("Failed to parse SBOM: {0}")]
    ParseError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Input file too large: {0} bytes (max 50 MB)")]
    InputTooLarge(u64),

    #[error("Too many components: {0} (max 100,000)")]
    TooManyComponents(usize),

    #[error("Potentially malicious XML: {0}")]
    MaliciousXml(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adoption test for thiserror (skills/rust-library): the derived
    /// `Display` text is part of the CLI's output and must not change when
    /// the derive macro is upgraded. Also checks the `std::error::Error`
    /// impl the derive provides (no source for message-only variants).
    #[test]
    fn display_text_is_stable() {
        let cases = [
            (
                ShieldBomError::UnsupportedFormat("x".into()),
                "Unsupported SBOM format: x",
            ),
            (
                ShieldBomError::ParseError("x".into()),
                "Failed to parse SBOM: x",
            ),
            (
                ShieldBomError::DatabaseError("x".into()),
                "Database error: x",
            ),
            (ShieldBomError::NetworkError("x".into()), "Network error: x"),
            (
                ShieldBomError::FileNotFound("x".into()),
                "File not found: x",
            ),
            (
                ShieldBomError::InputTooLarge(7),
                "Input file too large: 7 bytes (max 50 MB)",
            ),
            (
                ShieldBomError::TooManyComponents(9),
                "Too many components: 9 (max 100,000)",
            ),
            (
                ShieldBomError::MaliciousXml("x".into()),
                "Potentially malicious XML: x",
            ),
        ];
        for (err, text) in cases {
            assert_eq!(err.to_string(), text);
            assert!(std::error::Error::source(&err).is_none());
        }
    }

    /// Errors cross into `anyhow` throughout the crate; the conversion and
    /// downcast must keep working.
    #[test]
    fn converts_into_anyhow_and_back() {
        let err: anyhow::Error = ShieldBomError::InputTooLarge(1).into();
        assert!(matches!(
            err.downcast_ref::<ShieldBomError>(),
            Some(ShieldBomError::InputTooLarge(1))
        ));
    }
}
