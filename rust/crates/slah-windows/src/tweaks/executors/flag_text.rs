pub fn get(text: &str, flag: &str) -> Option<String> {
    parse(text).into_iter().find(|(key, _)| key.eq_ignore_ascii_case(flag)).map(|(_, value)| value)
}

pub fn with(text: &str, flag: &str, value: &str) -> String {
    let mut pairs = parse(text);
    let mut replaced = false;
    for pair in pairs.iter_mut() {
        if pair.0.eq_ignore_ascii_case(flag) {
            pair.1 = value.to_string();
            replaced = true;
        }
    }
    if !replaced {
        pairs.push((flag.to_string(), value.to_string()));
    }
    join(&pairs)
}

pub fn without(text: &str, flag: &str) -> String {
    let pairs: Vec<(String, String)> = parse(text).into_iter().filter(|(key, _)| !key.eq_ignore_ascii_case(flag)).collect();
    join(&pairs)
}

fn parse(text: &str) -> Vec<(String, String)> {
    text.split(';')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(|token| match token.split_once('=') {
            Some((key, value)) => (key.to_string(), value.to_string()),
            None => (token.to_string(), String::new()),
        })
        .collect()
}

fn join(pairs: &[(String, String)]) -> String {
    pairs.iter().map(|(key, value)| format!("{key}={value};")).collect()
}
