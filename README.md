<p align="center">
  <img src="assets/demo.gif" width="820" alt="Mapa de tributos grafite do ARA 177: os cartões por esfera acendem em neon ciano e a barra da carga fictícia se compõe">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Recibo ciano neon sobre fundo grafite, símbolo do ARA 177">
</p>

<h1 align="center">ARA 177 — Impostos Explicados</h1>

<p align="center"><em>Tributos e declarações em linguagem simples, sem juridiquês.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Dashboard grafite com mapa de tributos em cartões de vidro por esfera e barra da carga fictícia mensal em ciano">
</p>

O **Impostos Explicados** mostra o **mapa dos tributos** do dia a dia
— renda, contribuição, consumo, imóvel, veículo, herança — com a
esfera de cada um (federal, estadual, municipal) e exemplos
concretos, e oferece uma **simulação fictícia simplificada** para
entender os conceitos: faixas progressivas sobre a fatia, deduções
reduzindo a base, contribuição com teto, imposto embutido no consumo
e imposto sobre patrimônio diluído no mês. Tudo **na sua máquina**.

É o agente **177**, da família ARA **1xx de Fundamentos &
Aprendizado**: Rust sem crates externas, sem nuvem, sem conta, sem
telemetria.

> ⚠ **Ressalva importante:** as alíquotas da simulação são
> **inventadas para ensino** e o mapa é educacional. Isto **não é
> aconselhamento fiscal**, as regras reais mudam e dependem do caso —
> confira sempre a **fonte oficial** e, para decisões reais, um
> profissional.

## A demonstração

`./bin/ara177 demo` simula a "pessoa assalariada fictícia"
([`exemplo/cenario-exemplo.json`](exemplo/cenario-exemplo.json): renda
de R$ 6.500, deduções de R$ 800, consumo de R$ 3.200, patrimônio de
R$ 280.000) e imprime sempre os mesmos valores:

| Medida (fictícia) | Valor |
|---|---|
| Base do imposto de renda | **R$ 5.700,00** |
| Imposto de renda fictício (faixas) | **R$ 562,00** |
| Contribuição fictícia (8%, teto) | **R$ 480,00** |
| Consumo embutido fictício (15%) | **R$ 480,00** |
| Patrimônio fictício (0,8%/ano ÷ 12) | **R$ 186,67** |
| Total mensal fictício | **R$ 1.708,67** (26,29% da renda) |
| Líquido simulado | **R$ 5.458,00** |

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Gráfico gerado pelo próprio código com a composição da carga fictícia mensal">
</p>

## Como rodar

Requer Rust (cargo) estável.

```sh
./bin/ara177 demo
./bin/ara177 simular exemplo/cenario-exemplo.json
./bin/ara177 grafico assets/grafico.svg
./bin/ara177 serve                             # http://127.0.0.1:1770
./bin/ara177 --version
make check                                     # testes + gráfico + demo
```

A página em `127.0.0.1:1770` abre com o mapa de tributos em cartões
e a simulação editável abaixo. Nada sai da sua máquina — o servidor
escuta só em `127.0.0.1`.

## API local

| Rota | O que faz |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara177","porta":1770}` |
| `GET /api/demo` | simulação de demonstração em JSON |
| `POST /api/simular` | simula um cenário fictício (JSON como o do exemplo) |

## Testes

```sh
make test   # cargo test
```

Os testes cobrem a demo conferida, as faixas progressivas, o mapa e
as ressalvas, entradas inválidas, formatação em reais, gráfico
determinístico e o servidor (health, demo, POST e página).

## Privacidade

Local e privado: sem rede externa, sem CDN, sem telemetria, zero
dependências. Nenhum dado financeiro seu é enviado a lugar algum.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
