#!/usr/bin/env python3
"""Desenha assets/print.png e assets/demo.gif do ARA 935 com PIL.

Quadro-negro de cotações a giz, sineta de latão e fita de transações —
a mesma metáfora da página web. Sem rede, determinístico.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")

PAREDE = (42, 29, 18)
QUADRO = (32, 49, 42)
MOLDURA = (110, 79, 42)
MOLDURA_ESCURA = (74, 52, 25)
GIZ = (242, 234, 216)
GIZ_SUAVE = (205, 191, 159)
LATAO = (201, 151, 63)
LATAO_CLARO = (244, 220, 154)
LATAO_ESCURO = (138, 100, 32)
VERDE = (168, 216, 154)
VERMELHO = (232, 160, 138)
FITA = (239, 230, 207)
TINTA = (58, 44, 20)


def fonte(tamanho, negrito=False, mono=False):
    candidatos = []
    if mono:
        candidatos = ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]
    elif negrito:
        candidatos = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf",
        ]
    else:
        candidatos = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
        ]
    for caminho in candidatos:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def sineta(d, cx, topo, escala=1.0, angulo=0.0):
    """Sineta de latão pendurada; angulo em graus balança em torno do topo."""
    def gira(x, y):
        rad = math.radians(angulo)
        dx, dy = (x - cx) * escala, (y - topo) * escala
        return (cx + dx * math.cos(rad) - dy * math.sin(rad),
                topo + dx * math.sin(rad) + dy * math.cos(rad))

    # cordão e argola
    d.line([gira(cx, topo), gira(cx, topo + 26)], fill=LATAO_ESCURO, width=max(2, int(5 * escala)))
    x0, y0 = gira(cx - 9, topo + 18)
    x1, y1 = gira(cx + 9, topo + 36)
    d.ellipse([min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)], fill=LATAO, outline=LATAO_ESCURO, width=2)
    # corpo em sino
    perfil = [(0, 34), (18, 38), (30, 52), (36, 74), (38, 96), (46, 112),
              (-46, 112), (-38, 96), (-36, 74), (-30, 52), (-18, 38)]
    pontos = [gira(cx + dx, topo + dy) for dx, dy in perfil]
    d.polygon(pontos, fill=LATAO, outline=LATAO_ESCURO)
    # brilho
    brilho = [gira(cx - 26 + i * 2, topo + 52 + i * 9) for i in range(6)]
    d.line(brilho, fill=LATAO_CLARO, width=max(2, int(6 * escala)))
    # boca e badalo
    bx0, by0 = gira(cx - 50, topo + 112)
    bx1, by1 = gira(cx + 50, topo + 124)
    d.rounded_rectangle([min(bx0, bx1), min(by0, by1), max(bx0, bx1), max(by0, by1)],
                        radius=6, fill=(184, 134, 47), outline=LATAO_ESCURO, width=2)
    px, py = gira(cx, topo + 142)
    r = 11 * escala
    d.ellipse([px - r, py - r, px + r, py + r], fill=LATAO_ESCURO)
    if abs(angulo) > 4:  # ondas do toque
        for raio in (66, 88):
            d.arc([cx - raio * escala, topo + 30, cx + raio * escala, topo + 30 + 2 * raio * escala],
                  start=200, end=340, fill=LATAO_CLARO, width=3)


COTACOES = [
    ("pesquisa", "3", "81,67", "45–120", "100,00", "+22,45%", VERDE),
    ("dados", "3", "100,00", "60–150", "60,00", "-40,00%", VERMELHO),
    ("texto", "2", "62,50", "55–70", "70,00", "+12,00%", VERDE),
]
TRANSACOES = [
    "#1 Loja Aurora → Beta · Varredura web · 80,00 cf · escrow liberado",
    "#2 Editora Prisma → Eta · Revisão técnica · 70,00 cf · liberado",
    "#3 Clínica Horizonte → Zeta · Extração · 60,00 cf · RETIDO (disputa simulada)",
    "#4 Oficina Central → Alfa · Pesquisa profunda · 120,00 cf · liberado",
]


def quadro(largura, altura, angulo_sineta=0.0, reveladas=4, desloca_fita=0):
    img = Image.new("RGB", (largura, altura), PAREDE)
    d = ImageDraw.Draw(img)
    # tábuas da parede
    for x in range(0, largura, 92):
        d.line([(x, 0), (x, altura)], fill=(36, 24, 14), width=2)
    m = 26
    d.rectangle([m, m, largura - m, altura - 92], fill=QUADRO, outline=MOLDURA, width=14)
    d.rectangle([m + 10, m + 10, largura - m - 10, altura - 102], outline=MOLDURA_ESCURA, width=3)
    # manchas de giz apagado
    for (cx, cy, rx, ry) in [(300, 220, 220, 46), (880, 470, 190, 40)]:
        d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=(38, 57, 49))

    sineta(d, 118, 58, escala=0.92, angulo=angulo_sineta)
    d.text((196, 70), "ARA 935 · Mercados de Agentes", font=fonte(35, negrito=True), fill=GIZ)
    d.text((198, 120), "pregão de serviços entre agentes — cotações a giz, escrow na fita",
           font=fonte(21), fill=GIZ_SUAVE)
    # selo de simulação
    d.rounded_rectangle([largura - 330, 60, largura - 58, 132], radius=4, outline=LATAO_CLARO, width=3)
    d.text((largura - 306, 72), "SIMULAÇÃO", font=fonte(26, negrito=True), fill=LATAO_CLARO)
    d.text((largura - 316, 104), "nenhum dinheiro real", font=fonte(18), fill=LATAO_CLARO)

    y = 176
    d.line([(64, y - 14), (largura - 64, y - 14)], fill=GIZ_SUAVE, width=2)
    d.text((64, y), "COTAÇÕES POR CATEGORIA (cf fictícios · variação simulada)",
           font=fonte(23, negrito=True), fill=LATAO_CLARO)
    y += 46
    colunas = [(64, "categoria"), (300, "serviços"), (440, "médio catálogo"),
               (660, "mín–máx"), (830, "médio fechado"), (1030, "variação")]
    for x, rotulo in colunas:
        d.text((x, y), rotulo, font=fonte(19), fill=GIZ_SUAVE)
    y += 38
    for cat, n, medio, faixa, fechado, var, cor in COTACOES:
        valores = [cat, n, medio, faixa, fechado]
        for (x, _), valor in zip(colunas, valores):
            d.text((x, y), valor, font=fonte(25), fill=GIZ)
        d.text((1030, y), var, font=fonte(25, negrito=True), fill=cor)
        y += 44
        d.line([(64, y - 8), (largura - 64, y - 8)], fill=(90, 105, 95), width=1)

    y += 18
    d.text((64, y), "FITA DE TRANSAÇÕES (escrow simulado)", font=fonte(23, negrito=True), fill=LATAO_CLARO)
    y += 44
    for linha in TRANSACOES[:reveladas]:
        cor = VERMELHO if "RETIDO" in linha else GIZ
        d.text((76, y), linha, font=fonte(22), fill=cor)
        y += 38
    d.text((64, altura - 150),
           "4 transações · volume 330,00 cf · taxas 16,50 cf · escrow liberado 256,50 cf · retido 57,00 cf",
           font=fonte(21), fill=GIZ_SUAVE)

    # fita de papel na base
    fy = altura - 78
    d.rectangle([m, fy, largura - m, altura - 26], fill=FITA)
    texto = ("+++ PESQUISA 100,00cf +22,45% +++ DADOS 60,00cf -40,00% +++ TEXTO 70,00cf +12,00% "
             "+++ SIMULAÇÃO — nenhum dinheiro real +++ ")
    f = fonte(24, mono=True)
    largura_texto = d.textlength(texto, font=f)
    x = m + 14 - (desloca_fita % max(1, int(largura_texto)))
    while x < largura - m:
        d.text((x, fy + 12), texto, font=f, fill=TINTA)
        x += largura_texto
    d.rectangle([m, fy, m + 14, altura - 26], fill=MOLDURA)
    d.rectangle([largura - m - 14, fy, largura - m, altura - 26], fill=MOLDURA)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    print_img = quadro(1240, 800, angulo_sineta=0, reveladas=4)
    print_img.save(os.path.join(ASSETS, "print.png"))

    quadros = []
    angulos = [0, 12, -12, 10, -8, 5, 0, 0]
    for i, angulo in enumerate(angulos):
        reveladas = min(4, i) if i else 0
        quadros.append(quadro(1240, 800, angulo_sineta=angulo, reveladas=reveladas,
                              desloca_fita=i * 90).resize((930, 600)))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
