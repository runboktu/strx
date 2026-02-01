# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-02-01

### Added
- Hash operations: MD5, SHA1, SHA2 family, SHA3 family, BLAKE3, SM3
- Encoding/decoding: Base64, Base64URL, Hex, URL encoding
- Text transformations: case conversion, naming conventions, whitespace trimming
- Regular expression operations: extract, replace, sed
- Cryptography: AES-128/256-GCM encryption/decryption
- Password generation: configurable secure passwords
- ID generation: UUID (v4/v7), ULID, Nanoid
- JWT (JSON Web Token): decode and validate JWT tokens
- Information commands: length, width, counting
- Flexible input handling: stdin, command-line arguments, file input
- Line-by-line processing for batch operations
- Comprehensive test coverage (49 unit tests, 14 integration tests)

### Features
- `crypto`: AES-GCM encryption support
- `sm`: SM3 hash algorithm (Chinese national standard)
- `regex`: Regular expression operations
- `password`: Password and ID generation
- `jwt`: JWT (JSON Web Token) decoding and validation
- `advanced`: Unicode segmentation and normalization

### Technical
- Based on Rust 1.93+
- Uses clap 4.5 for CLI parsing
- Minimal dependency footprint
- Cross-platform support (Linux, macOS, Windows)
