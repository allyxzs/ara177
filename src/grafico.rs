//! SVG determinístico: composição da carga fictícia da demo.

use crate::nucleo::resultado_demo;

pub fn grafico_svg() -> String {
    let r = resultado_demo();
    let partes = [
        ("Renda (fictício)", r.imposto_renda_ficticio, "#22d3ee"),
        (
            "Contribuição (fictícia)",
            r.contribuicao_ficticia,
            "#67e8f9",
        ),
        (
            "Consumo embutido (fictício)",
            r.imposto_consumo_ficticio,
            "#0ea5e9",
        ),
        (
            "Patrimônio (fictício)",
            r.imposto_patrimonio_ficticio,
            "#a5f3fc",
        ),
    ];
    let maior = partes.iter().map(|p| p.1).fold(0.0_f64, f64::max);
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"360\" viewBox=\"0 0 820 360\">\n");
    svg.push_str("<rect width=\"820\" height=\"360\" fill=\"#101418\"/>\n");
    svg.push_str(&format!(
        "<text x=\"40\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#ecfeff\">Carga fictícia mensal — {}</text>\n",
        r.rotulo
    ));
    svg.push_str(&format!(
        "<text x=\"40\" y=\"84\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#8fb6c4\">total R$ {:.2} · {:.2}% da renda · simulação educacional, alíquotas inventadas</text>\n",
        r.total_mensal, r.carga_sobre_renda_pct
    ));
    for (i, (nome, valor, cor)) in partes.iter().enumerate() {
        let y = 118 + i * 56;
        let largura = valor / maior * 420.0;
        svg.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#ecfeff\">{}</text>\n",
            y + 20, nome
        ));
        svg.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"420\" height=\"26\" rx=\"13\" fill=\"#1e2a33\"/>\n",
            y
        ));
        svg.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/>\n",
            y, largura, cor
        ));
        svg.push_str(&format!(
            "<text x=\"732\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#ecfeff\">{:.2}</text>\n",
            y + 20, valor
        ));
    }
    svg.push_str("<text x=\"40\" y=\"348\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#5b7a88\">ARA 177 · Impostos Explicados — gerado pelo comando grafico</text>\n");
    svg.push_str("</svg>\n");
    svg
}
