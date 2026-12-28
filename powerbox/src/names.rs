//! Container name helpers for powerbox.

pub const PREFIX: &str = "powerbox-";
pub const MAX_NAME_LEN: usize = 255;

/// Build the container name for an image:
/// `localhost/poweros/ubuntu:26.04` -> `powerbox-localhost-poweros-ubuntu-26-04`.
pub fn container_name(image: &str) -> Result<String, String> {
    if image.is_empty() {
        return Err("image name is empty".to_string());
    }
    let cleaned: String = image
        .chars()
        .map(|c| if c == '/' || c == ':' || c == '.' { '-' } else { c })
        .collect();
    let name = format!("{PREFIX}{cleaned}");
    if name.len() > MAX_NAME_LEN {
        return Err("image name is too long".to_string());
    }
    Ok(name)
}

/// Return the container name, with the powerbox prefix when it is missing.
/// A name that would be too long is returned unchanged.
pub fn prefixed_name(arg: &str) -> String {
    if arg.starts_with(PREFIX) {
        return arg.to_string();
    }
    let candidate = format!("{PREFIX}{arg}");
    if candidate.len() > MAX_NAME_LEN {
        arg.to_string()
    } else {
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_becomes_container_name() {
        assert_eq!(
            container_name("localhost/poweros/ubuntu:26.04").unwrap(),
            "powerbox-localhost-poweros-ubuntu-26-04"
        );
        assert_eq!(container_name("ubuntu").unwrap(), "powerbox-ubuntu");
    }

    #[test]
    fn empty_image_is_rejected() {
        assert!(container_name("").is_err());
    }

    #[test]
    fn long_image_is_rejected() {
        // 246 bytes + 10 byte prefix = 255 bytes: exact fit.
        let fit = "a".repeat(MAX_NAME_LEN - PREFIX.len());
        assert_eq!(container_name(&fit).unwrap().len(), MAX_NAME_LEN);
        let too_long = "a".repeat(MAX_NAME_LEN - PREFIX.len() + 1);
        assert!(container_name(&too_long).is_err());
    }

    #[test]
    fn prefix_is_added_only_when_missing() {
        assert_eq!(prefixed_name("box"), "powerbox-box");
        assert_eq!(prefixed_name("powerbox-box"), "powerbox-box");
    }

    #[test]
    fn too_long_name_is_returned_unchanged() {
        let long = "b".repeat(MAX_NAME_LEN);
        assert_eq!(prefixed_name(&long), long);
    }
}
