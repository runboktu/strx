# strx - A Powerful String Manipulation Tool

A command-line tool for string manipulation, encoding, hashing, and cryptography. Designed for developers, system administrators, and data processing professionals.

## Features

### Hash Operations
- MD5, SHA1, SHA2 (224/256/384/512), SHA3 (224/256/384/512)
- BLAKE3
- SM3 (Chinese national standard hash algorithm)

### Encoding/Decoding
- Base64, Base64URL
- Hex
- URL encoding

### Text Transformation
- Case conversion: uppercase, lowercase, title case
- Naming conventions: snake_case, kebab-case, camelCase, PascalCase, CONSTANT_CASE
- Whitespace trimming

### Regular Expressions
- Extract with patterns
- Replace (plain and regex)
- sed-like operations

### Cryptography
- AES-128/256-GCM encryption/decryption
- SM4-ECB/CBC/GCM (Chinese national cipher)

### JWT (JSON Web Tokens)
- Decode JWT without validation
- Validate JWT with secret key and algorithm
- Multiple output formats: pretty, compact, header only, payload only
- Supports common algorithms: HS256, HS384, HS512, RS256, RS384, RS512, PS256, PS384, PS512, ES256, ES384

### Password & ID Generation
- Secure password generation with configurable options
- UUID (v4/v7)
- ULID
- Nanoid

### Information
- Length calculation (bytes/chars/graphemes)
- Display width (accounting for full-width characters)
- Counting (words/lines/chars/bytes)

## Installation

### From source
```bash
cargo install --path .
```

### From crates.io (coming soon)
```bash
cargo install strx
```

## Usage

### Basic Examples

```bash
# Hash calculation
echo "hello" | strx hash sha256

# Encoding/decoding
echo "hello" | strx encode base64
echo "aGVsbG8=" | strx decode base64

# Text transformation
echo "hello world" | strx upper
echo "helloWorld" | strx snake

# Regex extraction
echo "hello 123 world 456" | strx extract "\d+" --all

# Password generation
strx genpass --length 24 --symbols

# JWT decode (without validation)
echo "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." | strx jwt

# JWT decode with validation
echo "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." | strx jwt --secret "your-secret" --algorithm hs256

# UUID generation
strx uuid v4
strx uuid v7
```

### Advanced Examples

```bash
# Pipeline operations
echo "secret" | strx hash sha256 | strx encode base64

# Encryption with AES-256-GCM
echo "sensitive data" | strx encrypt aes-256-gcm \
  --key <32-byte-key-in-hex> \
  --nonce <12-byte-nonce-in-hex>

# Regex replacement
echo "hello 123 world 456" | strx replace "\d+" "NUM" --regex

# Multi-line processing
cat data.txt | strx extract '"ip":"([^"]+)"' --group 1 | sort | uniq
```

## Commands Reference

### Hash
```bash
strx hash <algorithm> [--format FORMAT]
```

Supported algorithms: `md5`, `sha1`, `sha224`, `sha256`, `sha384`, `sha512`, `sha3-224`, `sha3-256`, `sha3-384`, `sha3-512`, `blake3`, `sm3`

Formats: `hex` (default), `base64`, `base64url`

### Encode/Decode
```bash
strx encode <format>
strx decode <format>
```

Formats: `base64`, `base64url`, `hex`, `url`

### Text Transform
```bash
strx upper | lower | title
strx snake | kebab | camel | pascal | constant
strx trim [--start] [--end]
```

### Regex Operations
```bash
strx extract <pattern> [--group N] [--all]
strx replace <from> <to> [--regex]
strx sed <expression>
```

### Cryptography
```bash
strx encrypt <cipher> --key <hex> [--nonce <hex>] [--aad <text>]
strx decrypt <cipher> --key <hex> [--nonce <hex>] [--tag <hex>] [--aad <text>]
```

Ciphers: `aes-128-gcm`, `aes-256-gcm`, `sm4-ecb`, `sm4-cbc`, `sm4-gcm`

### JWT
```bash
strx jwt [--secret <SECRET>] [--algorithm <ALG>] [--format <FORMAT>]
```

Options:
- `--secret`: Secret key for validation (optional)
- `--algorithm`: Algorithm for validation (HS256, HS384, HS512, RS256, RS384, RS512, PS256, PS384, PS512, ES256, ES384)
- `--format`: Output format (pretty, compact, header, payload)

### Generation
```bash
strx genpass [--length N] [--no-upper] [--no-lower] [--no-digit] [--symbols]
strx uuid <v4|v7>
strx ulid
strx nanoid [--size N]
```

### Information
```bash
strx len [--bytes] [--chars] [--graphemes]
strx width
strx count <words|lines|chars|bytes|graphemes>
```

## Features (Cargo Features)

- `default`: All core features enabled
- `crypto`: AES-GCM encryption/decryption
- `sm`: SM2/SM3/SM4 (Chinese national cryptography)
- `regex`: Regular expression operations
- `password`: Password and ID generation
- `jwt`: JWT (JSON Web Token) decoding and validation
- `advanced`: Unicode segmentation and normalization

## Development

### Build
```bash
cargo build --release
```

### Test
```bash
cargo test
```

### Benchmark
```bash
cargo bench
```

## License

MIT OR Apache-2.0

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Roadmap

- [ ] Complete SM2/SM4 implementation
- [ ] Add more encoding formats (Z85, Bech32, etc.)
- [ ] Add more text transformations
- [ ] Add QR code generation
- [ ] Improve Chinese/Unicode support
- [ ] Add more cryptographic algorithms
- [ ] Add more password strength analysis
