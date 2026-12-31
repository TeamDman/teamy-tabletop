/// Validate a single-line object or seat label.
///
/// # Errors
/// Rejects empty text and control characters.
pub fn label(value: &str) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err("enter non-empty single-line text");
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn reject_blank_and_control_text() {
        assert_eq!(label("  north  "), Ok("north".into()));
        for bad in [" ", "a\nb", "a\0b", "\t"] {
            label(bad).unwrap_err();
        }
    }
}
