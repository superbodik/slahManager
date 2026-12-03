use slah_core::welcome::validate_account;

#[test]
fn accepts_ordinary_names() {
    assert!(validate_account("  Богдан  ", "", "").is_ok());
    assert!(validate_account("Player", "secret", "secret").is_ok());
}

#[test]
fn rejects_bad_input() {
    assert_eq!(validate_account("   ", "", ""), Err("welcome.account.error.empty"));
    assert_eq!(validate_account("a@b", "", ""), Err("welcome.account.error.invalid"));
    assert_eq!(validate_account("a\\b", "", ""), Err("welcome.account.error.invalid"));
    assert_eq!(validate_account("...", "", ""), Err("welcome.account.error.invalid"));
    assert_eq!(validate_account("abcdefghijklmnopqrstu", "", ""), Err("welcome.account.error.invalid"));
    assert_eq!(validate_account("Name", "one", "two"), Err("welcome.account.error.mismatch"));
}
