use crate::error::Result;
use base64::Engine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum EncodingFormat {
    Base64,
    Base64Url,
    Hex,
    Url,
}

pub fn encode(input: &str, format: &EncodingFormat) -> Result<String> {
    match format {
        EncodingFormat::Base64 => {
            Ok(base64::engine::general_purpose::STANDARD.encode(input.as_bytes()))
        }
        EncodingFormat::Base64Url => {
            Ok(base64::engine::general_purpose::URL_SAFE.encode(input.as_bytes()))
        }
        EncodingFormat::Hex => Ok(hex::encode(input.as_bytes())),
        EncodingFormat::Url => Ok(urlencoding::encode(input).to_string()),
    }
}

pub fn decode(input: &str, format: &EncodingFormat) -> Result<String> {
    let bytes = match format {
        EncodingFormat::Base64 => base64::engine::general_purpose::STANDARD.decode(input)?,
        EncodingFormat::Base64Url => base64::engine::general_purpose::URL_SAFE.decode(input)?,
        EncodingFormat::Hex => hex::decode(input)?,
        EncodingFormat::Url => {
            let decoded = urlencoding::decode(input)
                .map_err(|e| crate::error::Error::Encoding(format!("URL decode error: {}", e)))?;
            return Ok(decoded.into_owned());
        }
    };

    String::from_utf8(bytes)
        .map_err(|e| crate::error::Error::Encoding(format!("Invalid UTF-8: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_base64() {
        let result = encode("hello", &EncodingFormat::Base64).unwrap();
        assert_eq!(result, "aGVsbG8=");
    }

    #[test]
    fn test_decode_base64() {
        let result = decode("aGVsbG8=", &EncodingFormat::Base64).unwrap();
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_encode_hex() {
        let result = encode("hello", &EncodingFormat::Hex).unwrap();
        assert_eq!(result, "68656c6c6f");
    }

    #[test]
    fn test_decode_hex() {
        let result = decode("68656c6c6f", &EncodingFormat::Hex).unwrap();
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_encode_url() {
        let result = encode("hello world", &EncodingFormat::Url).unwrap();
        assert_eq!(result, "hello%20world");
    }

    #[test]
    fn test_decode_url() {
        let result = decode("hello%20world", &EncodingFormat::Url).unwrap();
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_encode_chinese() {
        let result = encode("你好", &EncodingFormat::Base64).unwrap();
        assert_eq!(result, "5L2g5aW9");
    }

    #[test]
    fn test_decode_chinese() {
        let result = decode("5L2g5aW9", &EncodingFormat::Base64).unwrap();
        assert_eq!(result, "你好");
    }
}
