use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara177::grafico::grafico_svg;
use ara177::nucleo::{
    formata_reais, imposto_renda_ficticio, mapa_tributos, resultado_demo, simular, Cenario,
};
use ara177::web::{pagina_html, servir_em};

#[test]
fn demo_deterministica_e_conferida() {
    let a = resultado_demo();
    let b = resultado_demo();
    assert_eq!(a.total_mensal, b.total_mensal);
    assert_eq!(a.base_renda, 5700.0);
    assert_eq!(a.imposto_renda_ficticio, 562.0);
    assert_eq!(a.contribuicao_ficticia, 480.0);
    assert_eq!(a.imposto_consumo_ficticio, 480.0);
    assert_eq!(a.imposto_patrimonio_ficticio, 186.67);
    assert_eq!(a.total_mensal, 1708.67);
    assert_eq!(a.liquido_mensal, 5458.0);
}

#[test]
fn faixas_progressivas_sobre_a_fatia() {
    assert_eq!(imposto_renda_ficticio(1500.0), 0.0);
    assert_eq!(imposto_renda_ficticio(3500.0), 150.0);
    assert_eq!(imposto_renda_ficticio(5500.0), 510.0);
}

#[test]
fn mapa_e_ressalvas() {
    assert_eq!(mapa_tributos().len(), 6);
    let r = resultado_demo();
    assert!(r
        .alertas
        .iter()
        .any(|a| a.contains("não é aconselhamento fiscal")));
    assert!(r.alertas.iter().any(|a| a.contains("fonte oficial")));
}

#[test]
fn entradas_invalidas() {
    let base = Cenario {
        rotulo: "x".to_string(),
        renda_mensal: 1000.0,
        deducoes_mensais: 0.0,
        consumo_mensal: 0.0,
        patrimonio: 0.0,
    };
    assert!(simular(&Cenario {
        renda_mensal: 0.0,
        ..base.clone()
    })
    .is_err());
    assert!(simular(&Cenario {
        deducoes_mensais: 2000.0,
        ..base.clone()
    })
    .is_err());
    assert!(simular(&Cenario {
        rotulo: " ".to_string(),
        ..base
    })
    .is_err());
}

#[test]
fn formata_e_grafico() {
    assert_eq!(formata_reais(1234.5), "R$ 1.234,50");
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Carga fictícia"));
    assert!(pagina_html().contains("Impostos Explicados"));
}

fn pede(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_em(listener));

    let health = pede(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara177\""), "{}", health);
    assert!(health.contains("\"porta\":1770"), "{}", health);

    let demo = pede(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("1708.67"), "{}", demo);

    let pagina = pede(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(
        pagina.contains("Mapa") || pagina.contains("mapa"),
        "{}",
        &pagina[..200]
    );

    let corpo = "{\"rotulo\":\"teste\",\"renda_mensal\":3000,\"deducoes_mensais\":0,\"consumo_mensal\":1000,\"patrimonio\":0}";
    let pedido = format!(
        "POST /api/simular HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = pede(porta, &pedido);
    assert!(resposta.contains("200"), "{}", resposta);
    assert!(resposta.contains("total_mensal"), "{}", resposta);
}
