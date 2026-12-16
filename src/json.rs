//! JSON mínimo (só stdlib): extrai números por chave e escapa texto.
pub fn numero(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{}\"", chave);
    let i = texto.find(&padrao)? + padrao.len();
    let resto = texto[i..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))).unwrap_or(resto.len());
    resto[..fim].parse::<f64>().ok()
}
pub fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
