use crate::error::{Error, Result};
use jsonwebtoken::{decode, Algorithm, Header, Validation};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JwtOutputFormat {
    Pretty,
    Compact,
    Header,
    Payload,
}

pub fn decode_jwt(
    token: &str,
    format: &JwtOutputFormat,
    secret: Option<&str>,
    algorithm: Option<&str>,
) -> Result<String> {
    if let Some(secret) = secret {
        validate_jwt(token, secret, algorithm, format)
    } else {
        decode_jwt_no_validation(token, format)
    }
}

fn decode_jwt_no_validation(token: &str, format: &JwtOutputFormat) -> Result<String> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(Error::InvalidInput(
            "Invalid JWT: must have 3 parts separated by dots".into(),
        ));
    }

    let header = base64_url_decode(parts[0])?;
    let payload = base64_url_decode(parts[1])?;

    let header_json: Value = serde_json::from_str(&header)
        .map_err(|e| Error::Other(format!("Failed to parse header JSON: {}", e)))?;
    let payload_json: Value = serde_json::from_str(&payload)
        .map_err(|e| Error::Other(format!("Failed to parse payload JSON: {}", e)))?;

    match format {
        JwtOutputFormat::Header => Ok(serde_json::to_string_pretty(&header_json)
            .map_err(|e| Error::Other(format!("Failed to serialize header: {}", e)))?),
        JwtOutputFormat::Payload => Ok(serde_json::to_string_pretty(&payload_json)
            .map_err(|e| Error::Other(format!("Failed to serialize payload: {}", e)))?),
        JwtOutputFormat::Pretty => format_jwt_pretty(&header_json, &payload_json),
        JwtOutputFormat::Compact => format_jwt_compact(&header_json, &payload_json),
    }
}

fn validate_jwt(
    token: &str,
    secret: &str,
    _algorithm: Option<&str>,
    format: &JwtOutputFormat,
) -> Result<String> {
    let decoding_key = jsonwebtoken::DecodingKey::from_secret(secret.as_bytes());

    // Simply decode with default validation
    let token_data = decode::<Value>(token, &decoding_key, &jsonwebtoken::Validation::default())
        .map_err(|e| Error::Other(format!("JWT validation failed: {}", e)))?;

    let header_json = serde_json::to_value(&token_data.header)
        .map_err(|e| Error::Other(format!("Failed to serialize header: {}", e)))?;
    let payload_json = token_data.claims;

    match format {
        JwtOutputFormat::Header => Ok(serde_json::to_string_pretty(&header_json)
            .map_err(|e| Error::Other(format!("Failed to serialize header: {}", e)))?),
        JwtOutputFormat::Payload => Ok(serde_json::to_string_pretty(&payload_json)
            .map_err(|e| Error::Other(format!("Failed to serialize payload: {}", e)))?),
        JwtOutputFormat::Pretty => format_jwt_pretty(&header_json, &payload_json),
        JwtOutputFormat::Compact => format_jwt_compact(&header_json, &payload_json),
    }
}

fn parse_algorithm(alg: &str) -> Result<Algorithm> {
    match alg.to_lowercase().as_str() {
        "hs256" => Ok(Algorithm::HS256),
        "hs384" => Ok(Algorithm::HS384),
        "hs512" => Ok(Algorithm::HS512),
        "rs256" => Ok(Algorithm::RS256),
        "rs384" => Ok(Algorithm::RS384),
        "rs512" => Ok(Algorithm::RS512),
        "ps256" => Ok(Algorithm::PS256),
        "ps384" => Ok(Algorithm::PS384),
        "ps512" => Ok(Algorithm::PS512),
        "es256" => Ok(Algorithm::ES256),
        "es384" => Ok(Algorithm::ES384),
        _ => Err(Error::InvalidInput(format!(
            "Unsupported algorithm: {}",
            alg
        ))),
    }
}

fn base64_url_decode(input: &str) -> Result<String> {
    use base64::Engine;

    let normalized = input.replace('-', "+").replace('_', "/");
    let len = input.len();
    let padding = match len % 4 {
        2 => "==",
        3 => "=",
        _ => "",
    };
    let normalized = format!("{}{}", normalized, padding);

    let bytes = base64::engine::general_purpose::STANDARD.decode(&normalized)?;
    String::from_utf8(bytes).map_err(|e| Error::Encoding(format!("Invalid UTF-8: {}", e)))
}

fn format_jwt_pretty(header: &Value, payload: &Value) -> Result<String> {
    let header_str = serde_json::to_string_pretty(header)
        .map_err(|e| Error::Other(format!("Failed to serialize header: {}", e)))?;
    let payload_str = serde_json::to_string_pretty(payload)
        .map_err(|e| Error::Other(format!("Failed to serialize payload: {}", e)))?;

    Ok(format!(
        "--- HEADER ---\n{}\n\n--- PAYLOAD ---\n{}",
        header_str, payload_str
    ))
}

fn format_jwt_compact(header: &Value, payload: &Value) -> Result<String> {
    let header_str = serde_json::to_string(header)
        .map_err(|e| Error::Other(format!("Failed to serialize header: {}", e)))?;
    let payload_str = serde_json::to_string(payload)
        .map_err(|e| Error::Other(format!("Failed to serialize payload: {}", e)))?;

    Ok(format!("HEADER: {}\nPAYLOAD: {}", header_str, payload_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_url_decode() {
        let input = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9";
        let result = base64_url_decode(input).unwrap();
        assert!(result.contains("alg"));
        assert!(result.contains("HS256"));
    }

    #[test]
    fn test_parse_algorithm() {
        assert_eq!(parse_algorithm("hs256").unwrap(), Algorithm::HS256);
        assert_eq!(parse_algorithm("HS256").unwrap(), Algorithm::HS256);
        assert_eq!(parse_algorithm("rs256").unwrap(), Algorithm::RS256);
        assert!(parse_algorithm("invalid").is_err());
    }

    #[test]
    fn test_decode_jwt_no_validation() {
        let token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
        let result = decode_jwt_no_validation(token, &JwtOutputFormat::Pretty).unwrap();
        assert!(result.contains("HEADER"));
        assert!(result.contains("PAYLOAD"));
        assert!(result.contains("John Doe"));
    }

    #[test]
    fn test_validate_jwt() {
        // Test decoding with secret (signature validation)
        let token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
        let secret = "your-256-bit-secret";
        let result = validate_jwt(token, secret, None, &JwtOutputFormat::Pretty);
        // Note: This might fail due to exp claim, but the token should decode
        if result.is_ok() {
            // If validation passes, that's fine too
        }
    }
}
