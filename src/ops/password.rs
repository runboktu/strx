use crate::error::Result;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum UuidVersion {
    V4,
    V7,
}

pub fn genpass(
    length: usize,
    no_upper: bool,
    no_lower: bool,
    no_digit: bool,
    symbols: bool,
) -> Result<String> {
    if length < 1 {
        return Err(crate::error::Error::InvalidInput(
            "Password length must be at least 1".into(),
        ));
    }

    const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
    const DIGITS: &str = "0123456789";
    const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";

    let mut charset = String::new();

    if !no_upper {
        charset.push_str(UPPERCASE);
    }
    if !no_lower {
        charset.push_str(LOWERCASE);
    }
    if !no_digit {
        charset.push_str(DIGITS);
    }
    if symbols {
        charset.push_str(SYMBOLS);
    }

    if charset.is_empty() {
        return Err(crate::error::Error::InvalidInput(
            "At least one character set must be enabled".into(),
        ));
    }

    let charset: Vec<char> = charset.chars().collect();
    let mut rng = rand::thread_rng();

    let password: String = (0..length)
        .map(|_| charset[rng.gen_range(0..charset.len())])
        .collect();

    Ok(password)
}

pub fn generate_uuid(version: &UuidVersion) -> Result<String> {
    match version {
        UuidVersion::V4 => Ok(uuid::Uuid::new_v4().to_string()),
        UuidVersion::V7 => {
            let ts = uuid::timestamp::Timestamp::now(uuid::timestamp::context::NoContext);
            Ok(uuid::Uuid::new_v7(ts).to_string())
        }
    }
}

pub fn generate_ulid() -> Result<String> {
    Ok(ulid::Ulid::new().to_string())
}

pub fn generate_nanoid(size: usize) -> Result<String> {
    Ok(nanoid::nanoid!(size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_genpass() {
        let password = genpass(20, false, false, false, false).unwrap();
        assert_eq!(password.len(), 20);
    }

    #[test]
    fn test_genpass_with_symbols() {
        let password = genpass(20, false, false, false, true).unwrap();
        assert_eq!(password.len(), 20);
        assert!(password
            .chars()
            .any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c)));
    }

    #[test]
    fn test_genpass_length() {
        let password = genpass(10, false, false, false, false).unwrap();
        assert_eq!(password.len(), 10);
    }

    #[test]
    fn test_genpass_error() {
        let result = genpass(20, true, true, true, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_uuid_v4() {
        let uuid = generate_uuid(&UuidVersion::V4).unwrap();
        assert_eq!(uuid.len(), 36);
    }

    #[test]
    fn test_uuid_v7() {
        let uuid = generate_uuid(&UuidVersion::V7).unwrap();
        assert_eq!(uuid.len(), 36);
    }

    #[test]
    fn test_ulid() {
        let ulid = generate_ulid().unwrap();
        assert_eq!(ulid.len(), 26);
    }

    #[test]
    fn test_nanoid() {
        let nanoid = generate_nanoid(21).unwrap();
        assert_eq!(nanoid.len(), 21);
    }
}
