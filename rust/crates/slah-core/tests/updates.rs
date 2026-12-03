use std::sync::Mutex;

use slah_core::updates::{UpdateClient, is_newer};

static DATA_FOLDER: Mutex<()> = Mutex::new(());

#[test]
fn compares_versions_numerically() {
    assert!(is_newer("0.4.0", "0.3.2"));
    assert!(is_newer("0.10.0", "0.9.9"));
    assert!(!is_newer("0.3.2", "0.3.2"));
    assert!(!is_newer("0.3.2", "0.4.2"));
    assert!(!is_newer("garbage", "0.4.2"));
}

#[test]
#[ignore = "needs network access to the update server"]
fn the_live_manifest_is_signed_and_parses() {
    let _guard = DATA_FOLDER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let data = std::env::temp_dir().join(format!("slah-update-test-{}", std::process::id()));
    unsafe { std::env::set_var("SLAHMANAGER_DATA", &data) };

    let manifest = UpdateClient::new("0.0.0").fetch().expect("live manifest should verify");
    assert_eq!(manifest.schema, 1);
    assert!(manifest.app.is_some());
    assert!(UpdateClient::new("0.0.0").load_cached().is_some());

    let _ = std::fs::remove_dir_all(&data);
}

#[test]
#[ignore = "downloads the published release from the update server"]
fn the_published_release_downloads_and_matches_the_manifest() {
    let _guard = DATA_FOLDER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let data = std::env::temp_dir().join(format!("slah-download-test-{}", std::process::id()));
    unsafe { std::env::set_var("SLAHMANAGER_DATA", &data) };

    let client = UpdateClient::new("0.0.0");
    let release = client.fetch().expect("manifest").app.expect("release");
    let progress = std::cell::Cell::new(0.0f32);
    let file = client.download(&release, |value| progress.set(value)).expect("download should verify");
    assert_eq!(std::fs::metadata(&file).unwrap().len(), release.size);
    assert!(progress.get() > 0.99);

    let mut tampered = release.clone();
    tampered.sha256 = "0".repeat(64);
    assert!(client.download(&tampered, |_| {}).is_err());

    let _ = std::fs::remove_dir_all(&data);
}
