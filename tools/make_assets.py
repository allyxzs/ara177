#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (960x540) com PIL.

Cena: mapa de tributos grafite com neon ciano — cartões por esfera
acendendo e, abaixo, a barra da carga fictícia se compondo.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 960, 540
FUNDO = (16, 20, 24)
VIDRO = (30, 42, 51)
BORDA = (58, 84, 99)
TEXTO = (236, 254, 255)
SUAVE = (143, 182, 196)
CIANO = (34, 211, 238)

CARTOES = [("FEDERAL", "Imposto de renda", "sobre o que você ganha"),
           ("FEDERAL", "Contribuição", "previdenciária"),
           ("FED/EST/MUN", "Consumo", "embutido nos preços"),
           ("MUNICIPAL", "Imóvel", "carnê anual"),
           ("ESTADUAL", "Veículo", "licenciamento anual"),
           ("ESTADUAL", "Herança/doação", "transferências gratuitas")]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(t):
    """t em 0..1: cartões acendem em sequência e a barra enche."""
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img)
    dr.ellipse([300, -260, 900, 160], fill=(14, 52, 66))
    dr.rounded_rectangle([30, 24, 82, 76], 14, fill=CIANO)
    dr.text((56, 38), "177", font=fonte(18, True), fill=(6, 32, 43), anchor="ma")
    dr.text((98, 26), "Impostos Explicados", font=fonte(26, True), fill=TEXTO)
    dr.text((98, 58), "tributos e declarações em linguagem simples", font=fonte(14), fill=SUAVE)
    for i, rotulo in enumerate(["Mapa", "Simulação", "Declaração"]):
        x = 620 + i * 104
        cor = CIANO if i == 0 else VIDRO
        dr.rounded_rectangle([x, 30, x + 96, 66], 18, fill=cor, outline=BORDA, width=2)
        dr.text((x + 48, 40), rotulo, font=fonte(13, i == 0),
                fill=(6, 32, 43) if i == 0 else TEXTO, anchor="ma")

    for i, (esfera, nome, detalhe) in enumerate(CARTOES):
        x = 30 + (i % 3) * 306
        y = 104 + (i // 3) * 138
        aceso = t * 6 > i
        dr.rounded_rectangle([x, y, x + 292, y + 124], 20,
                             fill=(22, 58, 72) if aceso else VIDRO,
                             outline=CIANO if aceso else BORDA, width=2)
        dr.rounded_rectangle([x + 18, y + 16, x + 18 + 11 * len(esfera), y + 40], 12,
                             fill=CIANO if aceso else BORDA)
        dr.text((x + 26, y + 20), esfera, font=fonte(11, True),
                fill=(6, 32, 43) if aceso else TEXTO)
        dr.text((x + 18, y + 52), nome, font=fonte(19, True), fill=TEXTO)
        dr.text((x + 18, y + 84), detalhe, font=fonte(14), fill=SUAVE)

    # barra da carga fictícia
    y = 404
    dr.rounded_rectangle([30, y, 930, y + 96], 20, fill=VIDRO, outline=BORDA, width=2)
    dr.text((52, y + 16), "CARGA FICTÍCIA MENSAL DA DEMO", font=fonte(13, True), fill=(103, 232, 249))
    dr.text((908, y + 10), "R$ 1.708,67 · 26,29% da renda", font=fonte(17, True),
            fill=TEXTO, anchor="ra")
    partes = [(562, CIANO), (480, (103, 232, 249)), (480, (14, 165, 233)),
              (187, (165, 243, 252))]
    x = 52
    for valor, cor in partes:
        largura = int(856 * valor / 1709 * t)
        if largura > 4:
            dr.rounded_rectangle([x, y + 52, x + largura, y + 76], 10, fill=cor)
        x += int(856 * valor / 1709)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 19) for i in range(20)] + [cena(1.0)] * 6
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
