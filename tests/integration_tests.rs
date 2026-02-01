use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_hash_cli_md5() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["hash", "md5"])
        .write_stdin("hello")
        .assert()
        .success()
        .stdout("5d41402abc4b2a76b9719d911017c592\n");
}

#[test]
fn test_hash_cli_sha256() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["hash", "sha256"])
        .write_stdin("hello")
        .assert()
        .success()
        .stdout("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n");
}

#[test]
fn test_encode_cli_base64() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["encode", "base64"])
        .write_stdin("hello")
        .assert()
        .success()
        .stdout("aGVsbG8=\n");
}

#[test]
fn test_decode_cli_base64() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["decode", "base64"])
        .write_stdin("aGVsbG8=")
        .assert()
        .success()
        .stdout("hello\n");
}

#[test]
fn test_upper_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["upper"])
        .write_stdin("hello")
        .assert()
        .success()
        .stdout("HELLO\n");
}

#[test]
fn test_lower_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["lower"])
        .write_stdin("HELLO")
        .assert()
        .success()
        .stdout("hello\n");
}

#[test]
fn test_snake_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["snake"])
        .write_stdin("helloWorld")
        .assert()
        .success()
        .stdout("hello_world\n");
}

#[test]
fn test_genpass_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["genpass", "--length", "20"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^[a-zA-Z0-9]{20}\n$").unwrap());
}

#[test]
fn test_uuid_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["uuid", "v4"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^[0-9a-f-]{36}\n$").unwrap());
}

#[test]
fn test_ulid_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["ulid"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^[0-9A-Z]{26}\n$").unwrap());
}

#[test]
fn test_len_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["len"])
        .write_stdin("hello")
        .assert()
        .success()
        .stdout("5\n");
}

#[test]
fn test_count_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["count", "words"])
        .write_stdin("hello world")
        .assert()
        .success()
        .stdout("2\n");
}

#[test]
fn test_extract_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["extract", r"\d+"])
        .write_stdin("hello 123 world 456")
        .assert()
        .success()
        .stdout("123\n");
}

#[test]
fn test_replace_cli() {
    let mut cmd = Command::cargo_bin("strx").unwrap();
    cmd.args(["replace", "world", "rust"])
        .write_stdin("hello world")
        .assert()
        .success()
        .stdout("hello rust\n");
}
