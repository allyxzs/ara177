//! Núcleo do ARA 177 — Impostos Explicados.
//!
//! Simulação **fictícia e simplificada**, só para aprender os conceitos
//! (faixas progressivas, contribuição, imposto embutido no consumo e
//! sobre patrimônio). As alíquotas aqui são inventadas para ensino:
//! não é aconselhamento fiscal e as regras reais mudam — confira
//! sempre a fonte oficial.

/// Cenário fictício de uma pessoa/mês.
#[derive(Debug, Clone)]
pub struct Cenario {
    pub rotulo: String,
    pub renda_mensal: f64,
    pub deducoes_mensais: f64,
    pub consumo_mensal: f64,
    pub patrimonio: f64,
}

/// Um tributo do mapa educacional.
#[derive(Debug, Clone)]
pub struct TributoInfo {
    pub nome: &'static str,
    pub esfera: &'static str,
    pub sobre_o_que: &'static str,
    pub exemplo: &'static str,
}

/// Resultado da simulação fictícia.
#[derive(Debug, Clone)]
pub struct Resultado {
    pub rotulo: String,
    pub base_renda: f64,
    pub imposto_renda_ficticio: f64,
    pub contribuicao_ficticia: f64,
    pub imposto_consumo_ficticio: f64,
    pub imposto_patrimonio_ficticio: f64,
    pub total_mensal: f64,
    pub liquido_mensal: f64,
    pub carga_sobre_renda_pct: f64,
    pub alertas: Vec<String>,
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Faixas progressivas FICTÍCIAS (ensino): 0% até 2.000; 10% de 2.000 a
/// 3.500; 18% de 3.500 a 5.500; 26% acima — sempre sobre a fatia.
pub fn imposto_renda_ficticio(base: f64) -> f64 {
    let faixas = [
        (2000.0, 0.0),
        (3500.0, 0.10),
        (5500.0, 0.18),
        (f64::INFINITY, 0.26),
    ];
    let mut anterior = 0.0;
    let mut imposto = 0.0;
    for (teto, aliquota) in faixas {
        if base > anterior {
            imposto += (base.min(teto) - anterior) * aliquota;
        }
        anterior = teto;
    }
    r2(imposto)
}

pub fn simular(c: &Cenario) -> Result<Resultado, String> {
    if c.rotulo.trim().is_empty() {
        return Err("dê um rótulo ao cenário fictício".to_string());
    }
    if c.renda_mensal <= 0.0 {
        return Err("a renda mensal precisa ser maior que zero".to_string());
    }
    if c.deducoes_mensais < 0.0 || c.consumo_mensal < 0.0 || c.patrimonio < 0.0 {
        return Err("deduções, consumo e patrimônio não podem ser negativos".to_string());
    }
    if c.deducoes_mensais > c.renda_mensal {
        return Err("as deduções não podem passar da renda".to_string());
    }

    let base = c.renda_mensal - c.deducoes_mensais;
    let imposto_renda = imposto_renda_ficticio(base);
    // Contribuição fictícia: 8% da renda, com teto de base em 6.000.
    let contribuicao = r2(c.renda_mensal.min(6000.0) * 0.08);
    // Imposto embutido fictício: 15% do que se consome no mês.
    let consumo = r2(c.consumo_mensal * 0.15);
    // Patrimônio fictício: 0,8% ao ano, diluído no mês.
    let patrimonio = r2(c.patrimonio * 0.008 / 12.0);
    let total = r2(imposto_renda + contribuicao + consumo + patrimonio);
    let liquido = r2(c.renda_mensal - imposto_renda - contribuicao);

    let mut alertas = vec![
        "simulação fictícia e simplificada, só para aprender os conceitos".to_string(),
        "não é aconselhamento fiscal: as regras reais mudam, confira a fonte oficial".to_string(),
    ];
    if c.consumo_mensal > liquido {
        alertas.push(
            "o consumo informado passa do líquido simulado: no mundo real, faltaria caixa"
                .to_string(),
        );
    }
    if c.deducoes_mensais == 0.0 {
        alertas.push(
            "sem deduções no cenário: na declaração real, deduções permitidas reduzem a base"
                .to_string(),
        );
    }

    Ok(Resultado {
        rotulo: c.rotulo.clone(),
        base_renda: r2(base),
        imposto_renda_ficticio: imposto_renda,
        contribuicao_ficticia: contribuicao,
        imposto_consumo_ficticio: consumo,
        imposto_patrimonio_ficticio: patrimonio,
        total_mensal: total,
        liquido_mensal: liquido,
        carga_sobre_renda_pct: r2(total / c.renda_mensal * 100.0),
        alertas,
    })
}

/// Mapa educacional dos tributos mais citados no dia a dia (sem
/// alíquotas reais: elas mudam e dependem do caso).
pub fn mapa_tributos() -> Vec<TributoInfo> {
    vec![
        TributoInfo {
            nome: "Imposto de renda",
            esfera: "federal",
            sobre_o_que: "o que você ganha (salário, aluguel, lucros)",
            exemplo: "descontado no salário e acertado na declaração anual",
        },
        TributoInfo {
            nome: "Contribuição previdenciária",
            esfera: "federal",
            sobre_o_que: "o salário, para financiar a aposentadoria e benefícios",
            exemplo: "a linha do INSS no holerite",
        },
        TributoInfo {
            nome: "Impostos sobre consumo",
            esfera: "federal/estadual/municipal",
            sobre_o_que: "produtos e serviços que você compra",
            exemplo: "embutidos no preço da compra do mercado",
        },
        TributoInfo {
            nome: "Imposto sobre imóvel",
            esfera: "municipal",
            sobre_o_que: "a propriedade de imóvel urbano",
            exemplo: "o carnê anual do imóvel",
        },
        TributoInfo {
            nome: "Imposto sobre veículo",
            esfera: "estadual",
            sobre_o_que: "a propriedade de veículo",
            exemplo: "o licenciamento anual do carro",
        },
        TributoInfo {
            nome: "Imposto sobre herança/doação",
            esfera: "estadual",
            sobre_o_que: "transferências gratuitas de patrimônio",
            exemplo: "inventário e doações em vida",
        },
    ]
}

/// Cenário fictício fixo da demonstração (determinístico).
pub fn cenario_demo() -> Cenario {
    Cenario {
        rotulo: "pessoa assalariada fictícia".to_string(),
        renda_mensal: 6500.0,
        deducoes_mensais: 800.0,
        consumo_mensal: 3200.0,
        patrimonio: 280000.0,
    }
}

pub fn resultado_demo() -> Resultado {
    simular(&cenario_demo()).expect("cenário da demo é válido")
}

/// Formata em reais pt-BR: R$ 1.234,56.
pub fn formata_reais(v: f64) -> String {
    let sinal = if v < 0.0 { "-" } else { "" };
    let texto = format!("{:.2}", v.abs());
    let (inteiro, centavos) = texto.split_once('.').unwrap();
    let mut partes: Vec<&str> = Vec::new();
    let mut resto = inteiro;
    while resto.len() > 3 {
        partes.push(&resto[resto.len() - 3..]);
        resto = &resto[..resto.len() - 3];
    }
    partes.push(resto);
    partes.reverse();
    format!("{}R$ {},{}", sinal, partes.join("."), centavos)
}

impl Resultado {
    pub fn para_json(&self) -> String {
        let alertas: Vec<String> = self
            .alertas
            .iter()
            .map(|a| format!("\"{}\"", crate::json::escapa(a)))
            .collect();
        format!(
            "{{\"rotulo\":\"{}\",\"base_renda\":{:.2},\"imposto_renda_ficticio\":{:.2},\
             \"contribuicao_ficticia\":{:.2},\"imposto_consumo_ficticio\":{:.2},\
             \"imposto_patrimonio_ficticio\":{:.2},\"total_mensal\":{:.2},\
             \"liquido_mensal\":{:.2},\"carga_sobre_renda_pct\":{:.2},\"alertas\":[{}]}}",
            crate::json::escapa(&self.rotulo),
            self.base_renda,
            self.imposto_renda_ficticio,
            self.contribuicao_ficticia,
            self.imposto_consumo_ficticio,
            self.imposto_patrimonio_ficticio,
            self.total_mensal,
            self.liquido_mensal,
            self.carga_sobre_renda_pct,
            alertas.join(",")
        )
    }
}
