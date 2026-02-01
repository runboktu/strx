use crate::error::{Error, Result};
use base64::Engine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CipherAlgorithm {
    #[cfg(feature = "crypto")]
    Aes128Gcm,
    #[cfg(feature = "crypto")]
    Aes256Gcm,
    #[cfg(all(feature = "sm", feature = "crypto"))]
    Sm4Ecb,
    #[cfg(all(feature = "sm", feature = "crypto"))]
    Sm4Cbc,
    #[cfg(all(feature = "sm", feature = "crypto"))]
    Sm4Gcm,
}

#[cfg(feature = "crypto")]
pub fn encrypt(
    input: &str,
    cipher: &CipherAlgorithm,
    key_hex: &str,
    nonce_hex: Option<&str>,
    aad: Option<&str>,
) -> Result<String> {
    let key = hex::decode(key_hex)?;
    let input_bytes = input.as_bytes();

    match cipher {
        #[cfg(feature = "crypto")]
        CipherAlgorithm::Aes128Gcm => {
            if key.len() != 16 {
                return Err(Error::Crypto(
                    "AES-128 key must be 16 bytes (32 hex chars)".into(),
                ));
            }
            let nonce =
                nonce_hex.ok_or_else(|| Error::Crypto("Nonce required for AES-GCM".into()))?;
            let nonce_bytes = hex::decode(nonce)?;

            use aes_gcm::aead::{Aead, AeadCore};
            use aes_gcm::{Aes128Gcm, KeyInit, Nonce};

            let key_array: [u8; 16] = key
                .try_into()
                .map_err(|_| Error::Crypto("Invalid key length".into()))?;
            let cipher = Aes128Gcm::new(&key_array.into());
            let nonce = Nonce::from_slice(&nonce_bytes[..12]);

            let ciphertext = cipher
                .encrypt(nonce, input_bytes)
                .map_err(|e| Error::Crypto(format!("Encryption failed: {}", e)))?;

            Ok(base64::engine::general_purpose::STANDARD.encode(&ciphertext))
        }

        #[cfg(feature = "crypto")]
        CipherAlgorithm::Aes256Gcm => {
            if key.len() != 32 {
                return Err(Error::Crypto(
                    "AES-256 key must be 32 bytes (64 hex chars)".into(),
                ));
            }
            let nonce =
                nonce_hex.ok_or_else(|| Error::Crypto("Nonce required for AES-GCM".into()))?;
            let nonce_bytes = hex::decode(nonce)?;

            use aes_gcm::aead::{Aead, AeadCore};
            use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

            let key_array: [u8; 32] = key
                .try_into()
                .map_err(|_| Error::Crypto("Invalid key length".into()))?;
            let cipher = Aes256Gcm::new(&key_array.into());
            let nonce = Nonce::from_slice(&nonce_bytes[..12]);

            let ciphertext = cipher
                .encrypt(nonce, input_bytes)
                .map_err(|e| Error::Crypto(format!("Encryption failed: {}", e)))?;

            Ok(base64::engine::general_purpose::STANDARD.encode(&ciphertext))
        }

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Ecb => {
            if key.len() != 16 {
                return Err(Error::Crypto(
                    "SM4 key must be 16 bytes (32 hex chars)".into(),
                ));
            }
            Err(Error::Other("SM4-ECB not yet implemented".into()))
        }

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Cbc => {
            if key.len() != 16 {
                return Err(Error::Crypto(
                    "SM4 key must be 16 bytes (32 hex chars)".into(),
                ));
            }
            Err(Error::Other("SM4-CBC not yet implemented".into()))
        }

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Gcm => {
            if key.len() != 16 {
                return Err(Error::Crypto(
                    "SM4 key must be 16 bytes (32 hex chars)".into(),
                ));
            }
            Err(Error::Other("SM4-GCM not yet implemented".into()))
        }

        #[cfg(not(feature = "crypto"))]
        _ => Err(Error::Other("Crypto feature not enabled".into())),
    }
}

#[cfg(feature = "crypto")]
pub fn decrypt(
    input: &str,
    cipher: &CipherAlgorithm,
    key_hex: &str,
    nonce_hex: Option<&str>,
    tag_hex: Option<&str>,
    aad: Option<&str>,
) -> Result<String> {
    let key = hex::decode(key_hex)?;
    let ciphertext = base64::engine::general_purpose::STANDARD.decode(input)?;

    match cipher {
        #[cfg(feature = "crypto")]
        CipherAlgorithm::Aes128Gcm => {
            if key.len() != 16 {
                return Err(Error::Crypto(
                    "AES-128 key must be 16 bytes (32 hex chars)".into(),
                ));
            }
            let nonce =
                nonce_hex.ok_or_else(|| Error::Crypto("Nonce required for AES-GCM".into()))?;
            let nonce_bytes = hex::decode(nonce)?;

            use aes_gcm::aead::{Aead, AeadCore};
            use aes_gcm::{Aes128Gcm, KeyInit, Nonce};

            let key_array: [u8; 16] = key
                .try_into()
                .map_err(|_| Error::Crypto("Invalid key length".into()))?;
            let cipher = Aes128Gcm::new(&key_array.into());
            let nonce = Nonce::from_slice(&nonce_bytes[..12]);

            let plaintext = cipher
                .decrypt(nonce, ciphertext.as_ref())
                .map_err(|e| Error::Crypto(format!("Decryption failed: {}", e)))?;

            String::from_utf8(plaintext)
                .map_err(|e| Error::Encoding(format!("Invalid UTF-8: {}", e)))
        }

        #[cfg(feature = "crypto")]
        CipherAlgorithm::Aes256Gcm => {
            if key.len() != 32 {
                return Err(Error::Crypto(
                    "AES-256 key must be 32 bytes (64 hex chars)".into(),
                ));
            }
            let nonce =
                nonce_hex.ok_or_else(|| Error::Crypto("Nonce required for AES-GCM".into()))?;
            let nonce_bytes = hex::decode(nonce)?;

            use aes_gcm::aead::{Aead, AeadCore};
            use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

            let key_array: [u8; 32] = key
                .try_into()
                .map_err(|_| Error::Crypto("Invalid key length".into()))?;
            let cipher = Aes256Gcm::new(&key_array.into());
            let nonce = Nonce::from_slice(&nonce_bytes[..12]);

            let plaintext = cipher
                .decrypt(nonce, ciphertext.as_ref())
                .map_err(|e| Error::Crypto(format!("Decryption failed: {}", e)))?;

            String::from_utf8(plaintext)
                .map_err(|e| Error::Encoding(format!("Invalid UTF-8: {}", e)))
        }

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Ecb => Err(Error::Other("SM4-ECB not yet implemented".into())),

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Cbc => Err(Error::Other("SM4-CBC not yet implemented".into())),

        #[cfg(all(feature = "sm", feature = "crypto"))]
        CipherAlgorithm::Sm4Gcm => Err(Error::Other("SM4-GCM not yet implemented".into())),

        #[cfg(not(feature = "crypto"))]
        _ => Err(Error::Other("Crypto feature not enabled".into())),
    }
}

#[cfg(not(feature = "crypto"))]
pub fn encrypt(
    _input: &str,
    _cipher: &CipherAlgorithm,
    _key_hex: &str,
    _nonce_hex: Option<&str>,
    _aad: Option<&str>,
) -> Result<String> {
    Err(Error::Other("Crypto feature not enabled".into()))
}

#[cfg(not(feature = "crypto"))]
pub fn decrypt(
    _input: &str,
    _cipher: &CipherAlgorithm,
    _key_hex: &str,
    _nonce_hex: Option<&str>,
    _tag_hex: Option<&str>,
    _aad: Option<&str>,
) -> Result<String> {
    Err(Error::Other("Crypto feature not enabled".into()))
}

#[cfg(test)]
#[cfg(feature = "crypto")]
mod tests {
    use super::*;

    #[test]
    fn test_aes256gcm_encrypt_decrypt() {
        let plaintext = "Hello, World!";
        let key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let nonce_hex = "0123456789abcdef01234567";

        let ciphertext = encrypt(
            plaintext,
            &CipherAlgorithm::Aes256Gcm,
            key_hex,
            Some(nonce_hex),
            None,
        )
        .unwrap();
        let decrypted = decrypt(
            &ciphertext,
            &CipherAlgorithm::Aes256Gcm,
            key_hex,
            Some(nonce_hex),
            None,
            None,
        )
        .unwrap();

        assert_eq!(decrypted, plaintext);
    }
}
