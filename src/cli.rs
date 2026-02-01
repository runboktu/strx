use crate::ops::{crypto, encode, hash, info, info::CountWhat, password, password::UuidVersion};

#[cfg(feature = "jwt")]
use crate::ops::jwt;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "strx")]
#[command(about = "A powerful string manipulation tool", long_about = None)]
#[command(version, propagate_version = true)]
pub struct Cli {
    /// Input text (can be combined with stdin)
    #[arg(short, long)]
    pub text: Option<String>,

    /// Read from file
    #[arg(short, long)]
    pub file: Option<std::path::PathBuf>,

    /// Process line by line (default for most commands)
    #[arg(long, default_value = "true")]
    pub by_lines: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Calculate hash of input
    Hash {
        #[arg(value_enum)]
        algo: HashAlgo,

        #[arg(short, long, default_value = "hex")]
        format: hash::OutputFormat,
    },

    /// Encode input
    Encode {
        #[arg(value_enum)]
        format: encode::EncodingFormat,
    },

    /// Decode input
    Decode {
        #[arg(value_enum)]
        format: encode::EncodingFormat,
    },

    /// Convert to uppercase
    Upper,

    /// Convert to lowercase
    Lower,

    /// Convert to title case
    Title,

    /// Convert to snake_case
    Snake,

    /// Convert to kebab-case
    Kebab,

    /// Convert to camelCase
    Camel,

    /// Convert to PascalCase
    Pascal,

    /// Convert to CONSTANT_CASE
    Constant,

    /// Trim whitespace
    Trim {
        #[arg(long)]
        start: bool,

        #[arg(long)]
        end: bool,
    },

    /// Extract with regex
    Extract {
        pattern: String,

        #[arg(short, long, default_value = "0")]
        group: usize,

        #[arg(short, long)]
        all: bool,
    },

    /// Replace text
    Replace {
        from: String,
        to: String,

        #[arg(long)]
        regex: bool,
    },

    /// Simple sed-like replacement
    Sed { expr: String },

    /// Encrypt with AES-GCM or SM4
    Encrypt {
        #[arg(value_enum)]
        cipher: CipherAlgo,

        #[arg(long)]
        key: String,

        #[arg(long)]
        nonce: Option<String>,

        #[arg(long)]
        aad: Option<String>,
    },

    /// Decrypt with AES-GCM or SM4
    Decrypt {
        #[arg(value_enum)]
        cipher: CipherAlgo,

        #[arg(long)]
        key: String,

        #[arg(long)]
        nonce: Option<String>,

        #[arg(long)]
        tag: Option<String>,

        #[arg(long)]
        aad: Option<String>,
    },

    /// Generate password
    Genpass {
        #[arg(short, long, default_value = "20")]
        length: usize,

        #[arg(long)]
        no_upper: bool,

        #[arg(long)]
        no_lower: bool,

        #[arg(long)]
        no_digit: bool,

        #[arg(long)]
        symbols: bool,
    },

    /// Generate UUID
    Uuid {
        #[arg(value_enum, default_value = "v4")]
        ver: UuidVersion,
    },

    /// Generate ULID
    Ulid,

    /// Generate Nanoid
    Nanoid {
        #[arg(short, long, default_value = "21")]
        size: usize,
    },

    /// Calculate length
    Len {
        #[arg(short, long)]
        bytes: bool,

        #[arg(short, long)]
        chars: bool,

        #[arg(short, long)]
        graphemes: bool,
    },

    /// Calculate display width
    Width,

    /// Count items
    Count {
        #[arg(value_enum)]
        what: CountWhat,
    },

    #[cfg(feature = "jwt")]
    /// Decode and validate JWT
    Jwt {
        /// Secret key for validation (optional)
        #[arg(short, long)]
        secret: Option<String>,

        /// Algorithm for validation
        #[arg(short, long)]
        algorithm: Option<String>,

        /// Output format
        #[arg(short, long, default_value = "pretty")]
        format: JwtFormat,
    },
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashAlgo {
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

impl From<HashAlgo> for hash::HashAlgorithm {
    fn from(algo: HashAlgo) -> Self {
        match algo {
            HashAlgo::Md5 => hash::HashAlgorithm::Md5,
            HashAlgo::Sha1 => hash::HashAlgorithm::Sha1,
            HashAlgo::Sha224 => hash::HashAlgorithm::Sha224,
            HashAlgo::Sha256 => hash::HashAlgorithm::Sha256,
            HashAlgo::Sha384 => hash::HashAlgorithm::Sha384,
            HashAlgo::Sha512 => hash::HashAlgorithm::Sha512,
            HashAlgo::Sha3_224 => hash::HashAlgorithm::Sha3_224,
            HashAlgo::Sha3_256 => hash::HashAlgorithm::Sha3_256,
            HashAlgo::Sha3_384 => hash::HashAlgorithm::Sha3_384,
            HashAlgo::Sha3_512 => hash::HashAlgorithm::Sha3_512,
            HashAlgo::Blake3 => hash::HashAlgorithm::Blake3,
            #[cfg(feature = "sm")]
            HashAlgo::Sm3 => hash::HashAlgorithm::Sm3,
        }
    }
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CipherAlgo {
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

impl From<CipherAlgo> for crypto::CipherAlgorithm {
    fn from(algo: CipherAlgo) -> Self {
        match algo {
            #[cfg(feature = "crypto")]
            CipherAlgo::Aes128Gcm => crypto::CipherAlgorithm::Aes128Gcm,
            #[cfg(feature = "crypto")]
            CipherAlgo::Aes256Gcm => crypto::CipherAlgorithm::Aes256Gcm,
            #[cfg(all(feature = "sm", feature = "crypto"))]
            CipherAlgo::Sm4Ecb => crypto::CipherAlgorithm::Sm4Ecb,
            #[cfg(all(feature = "sm", feature = "crypto"))]
            CipherAlgo::Sm4Cbc => crypto::CipherAlgorithm::Sm4Cbc,
            #[cfg(all(feature = "sm", feature = "crypto"))]
            CipherAlgo::Sm4Gcm => crypto::CipherAlgorithm::Sm4Gcm,
        }
    }
}

#[cfg(feature = "jwt")]
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum JwtFormat {
    Pretty,
    Compact,
    Header,
    Payload,
}

#[cfg(feature = "jwt")]
impl From<JwtFormat> for jwt::JwtOutputFormat {
    fn from(format: JwtFormat) -> Self {
        match format {
            JwtFormat::Pretty => jwt::JwtOutputFormat::Pretty,
            JwtFormat::Compact => jwt::JwtOutputFormat::Compact,
            JwtFormat::Header => jwt::JwtOutputFormat::Header,
            JwtFormat::Payload => jwt::JwtOutputFormat::Payload,
        }
    }
}
