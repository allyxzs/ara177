use std::process::exit;

use ara177::grafico::grafico_svg;
use ara177::json;
use ara177::nucleo::{formata_reais, mapa_tributos, resultado_demo, simular, Cenario, Resultado};
use ara177::web::{servir, PORTA};

fn imprime(r: &Resultado) {
    println!(
        "Cenário: {} (fictício, alíquotas inventadas para ensino)",
        r.rotulo
    );
    println!(
        "Base do imposto de renda fictício: {}",
        formata_reais(r.base_renda)
    );
    println!(
        "  imposto de renda fictício:      {}",
        formata_reais(r.imposto_renda_ficticio)
    );
    println!(
        "  contribuição fictícia:          {}",
        formata_reais(r.contribuicao_ficticia)
    );
    println!(
        "  consumo embutido fictício:      {}",
        formata_reais(r.imposto_consumo_ficticio)
    );
    println!(
        "  patrimônio fictício (mês):      {}",
        formata_reais(r.imposto_patrimonio_ficticio)
    );
    println!(
        "Total mensal fictício: {} ({:.2}% da renda) · líquido simulado: {}",
        formata_reais(r.total_mensal),
        r.carga_sobre_renda_pct,
        formata_reais(r.liquido_mensal)
    );
    for alerta in &r.alertas {
        println!("⚠ {}", alerta);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let comando = args.get(1).map(|s| s.as_str()).unwrap_or("");
    match comando {
        "--version" | "version" => println!("ara177 {}", env!("CARGO_PKG_VERSION")),
        "demo" => {
            println!("Demonstração determinística (cenário fictício fixo):");
            imprime(&resultado_demo());
            println!("Mapa de tributos (educacional):");
            for t in mapa_tributos() {
                println!("  {} [{}] — sobre {}", t.nome, t.esfera, t.sobre_o_que);
            }
        }
        "simular" => {
            let Some(arquivo) = args.get(2) else {
                eprintln!("informe o arquivo JSON do cenário");
                exit(2);
            };
            let texto = std::fs::read_to_string(arquivo).unwrap_or_else(|erro| {
                eprintln!("{}", erro);
                exit(1);
            });
            let cenario = Cenario {
                rotulo: json::texto(&texto, "rotulo"),
                renda_mensal: json::numero(&texto, "renda_mensal"),
                deducoes_mensais: json::numero(&texto, "deducoes_mensais"),
                consumo_mensal: json::numero(&texto, "consumo_mensal"),
                patrimonio: json::numero(&texto, "patrimonio"),
            };
            match simular(&cenario) {
                Ok(r) => imprime(&r),
                Err(erro) => {
                    eprintln!("{}", erro);
                    exit(1);
                }
            }
        }
        "grafico" => {
            let destino = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            if let Err(erro) = std::fs::write(destino, grafico_svg()) {
                eprintln!("{}", erro);
                exit(1);
            }
            println!("gráfico escrito em {}", destino);
        }
        "serve" => {
            if let Err(erro) = servir(PORTA) {
                eprintln!("{}", erro);
                exit(1);
            }
        }
        "" => {
            println!("ARA 177 — Impostos Explicados");
            println!("Uso: ara177 <demo|simular ARQUIVO.json|grafico [SAIDA.svg]|serve|--version>");
        }
        outro => {
            eprintln!("comando desconhecido: {}", outro);
            exit(2);
        }
    }
}
