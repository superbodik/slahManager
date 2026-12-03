pub const MAX_NAME_LENGTH: usize = 20;

const FORBIDDEN: [char; 15] = ['"', '/', '\\', '[', ']', ':', ';', '|', '=', ',', '+', '*', '?', '<', '>'];

pub fn validate_account(name: &str, password: &str, confirmation: &str) -> Result<(), &'static str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("welcome.account.error.empty");
    }

    let forbidden = trimmed.chars().any(|character| FORBIDDEN.contains(&character) || character == '@' || character.is_control());
    if trimmed.chars().count() > MAX_NAME_LENGTH || forbidden || trimmed.chars().all(|character| character == '.') {
        return Err("welcome.account.error.invalid");
    }

    if password != confirmation {
        return Err("welcome.account.error.mismatch");
    }
    Ok(())
}
