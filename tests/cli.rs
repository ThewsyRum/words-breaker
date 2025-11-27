use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn test_legacy_address_found() {
    let mut cmd = Command::cargo_bin("words-breaker").unwrap();
    cmd.arg("1LqBGSKuX5yYUonjxT5qGfpUsXKYYWeabA")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("about");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Found matching mnemonic: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"));
}

#[test]
fn test_segwit_address_found() {
    let mut cmd = Command::cargo_bin("words-breaker").unwrap();
    cmd.arg("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("abandon")
        .arg("about")
        .arg("--address-type")
        .arg("segwit");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Found matching mnemonic: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"));
}
