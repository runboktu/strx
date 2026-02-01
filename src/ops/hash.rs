use crate::error::Result;
use base64::Engine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Blake3,
    #[cfg(feature = "sm")]
    Sm3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    Hex,
    Base64,
    Base64Url,
}

pub fn compute_hash(input: &str, algo: &HashAlgorithm, format: &OutputFormat) -> Result<String> {
    let hash_bytes = compute_hash_internal(input, algo)?;
    format_output(&hash_bytes, format)
}

fn compute_hash_internal(input: &str, algo: &HashAlgorithm) -> Result<Vec<u8>> {
    match algo {
        HashAlgorithm::Md5 => {
            use md5::{Digest, Md5};
            let mut hasher = Md5::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha1 => {
            use sha1::{Digest, Sha1};
            let mut hasher = Sha1::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha224 => {
            use sha2::{Digest, Sha224};
            let mut hasher = Sha224::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha256 => {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha384 => {
            use sha2::{Digest, Sha384};
            let mut hasher = Sha384::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha512 => {
            use sha2::{Digest, Sha512};
            let mut hasher = Sha512::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha3_224 => {
            use sha3::{Digest, Sha3_224};
            let mut hasher = Sha3_224::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha3_256 => {
            use sha3::{Digest, Sha3_256};
            let mut hasher = Sha3_256::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha3_384 => {
            use sha3::{Digest, Sha3_384};
            let mut hasher = Sha3_384::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Sha3_512 => {
            use sha3::{Digest, Sha3_512};
            let mut hasher = Sha3_512::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
        HashAlgorithm::Blake3 => {
            use blake3::Hasher;
            let mut hasher = Hasher::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().as_bytes().to_vec())
        }
        #[cfg(feature = "sm")]
        HashAlgorithm::Sm3 => {
            use sm3::{Digest, Sm3};
            let mut hasher = Sm3::new();
            hasher.update(input.as_bytes());
            Ok(hasher.finalize().to_vec())
        }
    }
}

fn format_output(bytes: &[u8], format: &OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Hex => Ok(hex::encode(bytes)),
        OutputFormat::Base64 => Ok(base64::engine::general_purpose::STANDARD.encode(bytes)),
        OutputFormat::Base64Url => Ok(base64::engine::general_purpose::URL_SAFE.encode(bytes)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_md5_hash() {
        let result = compute_hash_internal("hello", &HashAlgorithm::Md5).unwrap();
        assert_eq!(hex::encode(&result), "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn test_sha256_hash() {
        let result = compute_hash_internal("hello", &HashAlgorithm::Sha256).unwrap();
        assert_eq!(
            hex::encode(&result),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn test_empty_input() {
        let result = compute_hash_internal("", &HashAlgorithm::Sha256).unwrap();
        assert_eq!(
            hex::encode(&result),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn test_format_hex() {
        let bytes = b"hello";
        let result = format_output(bytes, &OutputFormat::Hex).unwrap();
        assert_eq!(result, "68656c6c6f");
    }

    #[test]
    fn test_format_base64() {
        let bytes = b"hello";
        let result = format_output(bytes, &OutputFormat::Base64).unwrap();
        assert_eq!(result, "aGVsbG8=");
    }
}
