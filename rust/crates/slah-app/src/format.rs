pub const DASH: &str = "—";

pub fn number(value: f64, decimals: usize, russian: bool) -> String {
    let text = format!("{value:.decimals$}");
    if russian { text.replace('.', ",") } else { text }
}

pub fn or_dash<T>(value: Option<T>, render: impl FnOnce(T) -> String) -> String {
    value.map(render).unwrap_or_else(|| DASH.to_string())
}
