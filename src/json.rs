//! Leitura mínima de JSON plano (chave → número/texto), sem crates.

/// Extrai um número de `"chave": 123.45` (0.0 se ausente).
pub fn numero(texto: &str, chave: &str) -> f64 {
    let padrao = format!("\"{}\"", chave);
    let Some(pos) = texto.find(&padrao) else {
        return 0.0;
    };
    let resto = &texto[pos + padrao.len()..];
    let Some(dois_pontos) = resto.find(':') else {
        return 0.0;
    };
    let resto = resto[dois_pontos + 1..].trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(resto.len());
    resto[..fim].parse::<f64>().unwrap_or(0.0)
}

/// Extrai um texto de `"chave": "valor"` (vazio se ausente).
pub fn texto(texto_json: &str, chave: &str) -> String {
    let padrao = format!("\"{}\"", chave);
    let Some(pos) = texto_json.find(&padrao) else {
        return String::new();
    };
    let resto = &texto_json[pos + padrao.len()..];
    let Some(dois_pontos) = resto.find(':') else {
        return String::new();
    };
    let resto = resto[dois_pontos + 1..].trim_start();
    if !resto.starts_with('"') {
        return String::new();
    }
    let mut saida = String::new();
    let mut chars = resto[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                if let Some(escapado) = chars.next() {
                    saida.push(match escapado {
                        'n' => '\n',
                        't' => '\t',
                        outro => outro,
                    });
                }
            }
            outro => saida.push(outro),
        }
    }
    saida
}

/// Escapa um texto para embutir em JSON.
pub fn escapa(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}
