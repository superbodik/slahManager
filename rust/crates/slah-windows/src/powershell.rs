use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::process;

const PREAMBLE: &str = "$ProgressPreference='SilentlyContinue';$ErrorActionPreference='Stop';[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;";

pub fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub fn array(values: &[String]) -> String {
    format!("@({})", values.iter().map(|value| quote(value)).collect::<Vec<_>>().join(","))
}

pub fn run(script: &str) -> Result<String, String> {
    execute(script, None)
}

pub fn run_with_timeout(script: &str, timeout: Duration) -> Result<String, String> {
    execute(script, Some(timeout))
}

fn execute(script: &str, timeout: Option<Duration>) -> Result<String, String> {
    let full = format!("{PREAMBLE}{script}");
    let utf16: Vec<u8> = full.encode_utf16().flat_map(|unit| unit.to_le_bytes()).collect();
    let encoded = STANDARD.encode(utf16);

    let arguments = ["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &encoded];
    let output = match timeout {
        Some(limit) => process::run_with_timeout("powershell.exe", &arguments, limit),
        None => process::run("powershell.exe", &arguments),
    }
    .map_err(|error| error.to_string())?;

    if output.code == 0 {
        Ok(output.stdout.trim().to_string())
    } else {
        let message = clean_error(&output.stderr);
        Err(if message.is_empty() { output.stdout.trim().to_string() } else { message })
    }
}

fn clean_error(raw: &str) -> String {
    if !raw.contains("CLIXML") {
        return raw.trim().to_string();
    }

    let mut parts = Vec::new();
    let mut rest = raw;
    while let Some(start) = rest.find("<S S=\"Error\">") {
        let after = &rest[start + 13..];
        let Some(end) = after.find("</S>") else {
            break;
        };
        parts.push(after[..end].replace("_x000D__x000A_", " ").trim().to_string());
        rest = &after[end + 4..];
    }

    parts
        .join(" ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .trim()
        .to_string()
}
