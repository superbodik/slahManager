use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};
use ureq::Agent;

use super::source::{ALLOWED_PREFIX, MANIFEST_URL, SCHEMA, SIGNATURE_URL};
use super::{AppRelease, UpdateManifest, verifier};
use crate::paths;

const MANIFEST_FILE: &str = "manifest.json";
const SIGNATURE_FILE: &str = "manifest.json.sig";
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
const BUFFER: usize = 81_920;

#[derive(Debug)]
pub enum UpdateError {
    Untrusted(String),
    Failed(String),
}

pub struct UpdateClient {
    user_agent: String,
}

impl UpdateClient {
    pub fn new(version: &str) -> Self {
        Self { user_agent: format!("slahManager/{version}") }
    }

    pub fn load_cached(&self) -> Option<UpdateManifest> {
        let folder = paths::updates_folder();
        let bytes = fs::read(folder.join(MANIFEST_FILE)).ok()?;
        let signature = STANDARD.decode(fs::read_to_string(folder.join(SIGNATURE_FILE)).ok()?.trim()).ok()?;
        if !verifier::is_authentic(&bytes, &signature) {
            return None;
        }
        parse(&bytes)
    }

    pub fn fetch(&self) -> Result<UpdateManifest, UpdateError> {
        let agent = self.agent(CHECK_TIMEOUT);
        let bytes = read(&agent, MANIFEST_URL)?;
        let signature_text = String::from_utf8_lossy(&read(&agent, SIGNATURE_URL)?).trim().to_string();
        let signature = STANDARD.decode(&signature_text).map_err(|_| UpdateError::Untrusted("The signature is not readable".to_string()))?;

        if !verifier::is_authentic(&bytes, &signature) {
            return Err(UpdateError::Untrusted("The update manifest signature is not valid".to_string()));
        }

        let manifest = parse(&bytes).ok_or_else(|| UpdateError::Untrusted("The update manifest is not supported".to_string()))?;
        if self.load_cached().is_some_and(|cached| cached.issued > manifest.issued) {
            return Err(UpdateError::Untrusted("The server returned an older manifest than the trusted one".to_string()));
        }

        let folder = paths::updates_folder();
        fs::create_dir_all(&folder).map_err(failed)?;
        fs::write(folder.join(MANIFEST_FILE), &bytes).map_err(failed)?;
        fs::write(folder.join(SIGNATURE_FILE), signature_text).map_err(failed)?;
        Ok(manifest)
    }

    pub fn download(&self, release: &AppRelease, progress: impl Fn(f32)) -> Result<PathBuf, UpdateError> {
        if !release.url.starts_with(ALLOWED_PREFIX) {
            return Err(UpdateError::Untrusted("The update points outside the update server".to_string()));
        }

        let folder = paths::updates_folder();
        fs::create_dir_all(&folder).map_err(failed)?;
        let target = folder.join(format!("SlahManager-{}.exe", release.version));
        let partial = folder.join(format!("SlahManager-{}.exe.partial", release.version));

        let mut response = self.agent(DOWNLOAD_TIMEOUT).get(&release.url).call().map_err(failed)?;
        let mut reader = response.body_mut().as_reader();
        let mut file = fs::File::create(&partial).map_err(failed)?;
        let mut hash = Sha256::new();
        let mut buffer = vec![0u8; BUFFER];
        let mut received = 0u64;

        loop {
            let count = reader.read(&mut buffer).map_err(failed)?;
            if count == 0 {
                break;
            }
            file.write_all(&buffer[..count]).map_err(failed)?;
            hash.update(&buffer[..count]);
            received += count as u64;
            if received > release.size {
                break;
            }
            if release.size > 0 {
                progress(received as f32 / release.size as f32);
            }
        }
        drop(file);

        let digest: String = hash.finalize().iter().map(|byte| format!("{byte:02X}")).collect();
        if received != release.size || !digest.eq_ignore_ascii_case(&release.sha256) {
            let _ = fs::remove_file(&partial);
            return Err(UpdateError::Untrusted("The downloaded file does not match the signed manifest".to_string()));
        }

        let _ = fs::remove_file(&target);
        fs::rename(&partial, &target).map_err(failed)?;
        Ok(target)
    }

    fn agent(&self, timeout: Duration) -> Agent {
        Agent::config_builder()
            .timeout_global(Some(timeout))
            .user_agent(self.user_agent.as_str())
            .build()
            .new_agent()
    }
}

fn read(agent: &Agent, url: &str) -> Result<Vec<u8>, UpdateError> {
    let mut response = agent.get(url).call().map_err(failed)?;
    response.body_mut().read_to_vec().map_err(failed)
}

fn parse(bytes: &[u8]) -> Option<UpdateManifest> {
    let text = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    serde_json::from_slice::<UpdateManifest>(text).ok().filter(|manifest| manifest.schema == SCHEMA)
}

fn failed(error: impl std::fmt::Display) -> UpdateError {
    UpdateError::Failed(error.to_string())
}
