#!/usr/bin/env python3
"""Gera o ícone do Farol em todos os tamanhos usados pelo projeto.

Farol estilizado com feixe de luz amarelo sobre fundo azul noite,
bem diferente do quadrado roxo genérico. Rode da raiz do projeto:

    python3 scripts/gerar_icone.py

Requer Pillow. Gera assets/icon.png, assets/icon.ico, os mipmaps
do Android, o ícone redondo e a frente do ícone adaptativo.
"""

import math
import os

from PIL import Image, ImageDraw, ImageFilter

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
S = 1024  # desenho em alta resolução, reduzido depois

NAVY_TOPO = (6, 24, 43)
NAVY_BASE = (10, 79, 104)
FEIXE = (255, 201, 71)
LAMPADA = (255, 224, 130)
TORRE = (248, 250, 252)
FAIXA = (220, 62, 62)
TELHADO = (13, 34, 52)
ONDA = (125, 211, 252)
PEDRA = (15, 45, 66)


def fundo(tamanho=S):
    img = Image.new("RGB", (tamanho, tamanho))
    px = img.load()
    for y in range(tamanho):
        t = y / tamanho
        cor = tuple(
            round(NAVY_TOPO[i] + (NAVY_BASE[i] - NAVY_TOPO[i]) * t)
            for i in range(3)
        )
        for x in range(tamanho):
            px[x, y] = cor
    return img.convert("RGBA")


def desenhar_farol(img, escala=1.0, desloc_y=0):
    """Desenha feixes, torre e ondas centrados, na escala pedida."""
    d = ImageDraw.Draw(img, "RGBA")
    cx = S // 2
    topo = int(S * 0.16 * escala) + desloc_y
    base = int(S * 0.86 * escala) + desloc_y
    lamp_y = topo + int(120 * escala)
    meia_largura_topo = int(58 * escala)
    meia_largura_base = int(112 * escala)

    # Feixes de luz dos dois lados, com brilho suave.
    feixe = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    fd = ImageDraw.Draw(feixe)
    alcance = int(S * 0.46)
    abertura = int(150 * escala)
    fd.polygon(
        [(cx, lamp_y), (cx - alcance, lamp_y - abertura),
         (cx - alcance, lamp_y + abertura)],
        fill=FEIXE + (120,),
    )
    fd.polygon(
        [(cx, lamp_y), (cx + alcance, lamp_y - abertura),
         (cx + alcance, lamp_y + abertura)],
        fill=FEIXE + (120,),
    )
    feixe = feixe.filter(ImageFilter.GaussianBlur(18))
    img.alpha_composite(feixe)
    d = ImageDraw.Draw(img, "RGBA")

    # Halo da lâmpada.
    r = int(120 * escala)
    halo = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    hd.ellipse([cx - r, lamp_y - r, cx + r, lamp_y + r],
               fill=FEIXE + (110,))
    halo = halo.filter(ImageFilter.GaussianBlur(40))
    img.alpha_composite(halo)
    d = ImageDraw.Draw(img, "RGBA")

    # Torre afunilada com faixas vermelhas recortadas pelo contorno.
    torre = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    td = ImageDraw.Draw(torre)
    td.polygon(
        [(cx - meia_largura_topo, lamp_y + int(40 * escala)),
         (cx + meia_largura_topo, lamp_y + int(40 * escala)),
         (cx + meia_largura_base, base),
         (cx - meia_largura_base, base)],
        fill=TORRE + (255,),
    )
    altura = base - (lamp_y + int(40 * escala))
    for i, (ini, fim) in enumerate([(0.18, 0.38), (0.52, 0.72), (0.86, 1.0)]):
        y0 = lamp_y + int(40 * escala) + int(altura * ini)
        y1 = lamp_y + int(40 * escala) + int(altura * fim)
        td.rectangle([cx - meia_largura_base - 4, y0,
                      cx + meia_largura_base + 4, y1],
                     fill=FAIXA + (255,))
    mascara = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(mascara)
    md.polygon(
        [(cx - meia_largura_topo, lamp_y + int(40 * escala)),
         (cx + meia_largura_topo, lamp_y + int(40 * escala)),
         (cx + meia_largura_base, base),
         (cx - meia_largura_base, base)],
        fill=255,
    )
    img.paste(torre, (0, 0), Image.composite(
        torre.split()[3], Image.new("L", (S, S), 0), mascara))
    d = ImageDraw.Draw(img, "RGBA")

    # Janela e porta.
    d.rounded_rectangle(
        [cx - int(16 * escala), lamp_y + int(210 * escala),
         cx + int(16 * escala), lamp_y + int(262 * escala)],
        radius=int(14 * escala), fill=TELHADO + (255,))
    d.rounded_rectangle(
        [cx - int(24 * escala), base - int(86 * escala),
         cx + int(24 * escala), base],
        radius=int(20 * escala), fill=TELHADO + (255,))

    # Galeria, lâmpada e telhado.
    d.rectangle([cx - int(84 * escala), lamp_y + int(28 * escala),
                 cx + int(84 * escala), lamp_y + int(52 * escala)],
                fill=TELHADO + (255,))
    for lado in (-1, 1):
        x = cx + lado * int(76 * escala)
        d.line([x, lamp_y - int(46 * escala), x, lamp_y + int(30 * escala)],
               fill=TELHADO + (255,), width=max(4, int(10 * escala)))
    d.rectangle([cx - int(52 * escala), lamp_y - int(52 * escala),
                 cx + int(52 * escala), lamp_y + int(34 * escala)],
                fill=TELHADO + (255,))
    r = int(36 * escala)
    d.ellipse([cx - r, lamp_y - r, cx + r, lamp_y + r],
              fill=LAMPADA + (255,))
    d.polygon([(cx - int(92 * escala), lamp_y - int(48 * escala)),
               (cx + int(92 * escala), lamp_y - int(48 * escala)),
               (cx, lamp_y - int(150 * escala))],
              fill=TELHADO + (255,))
    d.ellipse([cx - int(13 * escala), lamp_y - int(172 * escala),
               cx + int(13 * escala), lamp_y - int(146 * escala)],
              fill=FEIXE + (255,))

    # Pedra e ondas na base.
    d.polygon([(cx - int(210 * escala), base + int(46 * escala)),
               (cx - int(120 * escala), base - int(6 * escala)),
               (cx + int(120 * escala), base - int(6 * escala)),
               (cx + int(210 * escala), base + int(46 * escala))],
              fill=PEDRA + (255,))
    for linha in range(2):
        y_base = base + int((66 + linha * 42) * escala)
        pontos = []
        for x in range(int(S * 0.08), int(S * 0.92), 8):
            y = y_base + int(14 * escala *
                             math.sin((x / S) * math.pi * 4 + linha))
            pontos.append((x, y))
        d.line(pontos, fill=ONDA + (235,),
               width=max(5, int(13 * escala)))
    return img


def icone_completo():
    img = fundo()
    d = ImageDraw.Draw(img, "RGBA")
    # Estrelas discretas no céu.
    estrelas = [(120, 110), (250, 70), (820, 90), (910, 190),
                (160, 300), (880, 330), (700, 60), (330, 150)]
    for x, y in estrelas:
        d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=(255, 255, 255, 150))
    return desenhar_farol(img)


def frente_adaptativa():
    # Frente transparente dentro da zona segura do ícone adaptativo.
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    return desenhar_farol(img, escala=0.78, desloc_y=int(S * 0.10))


def salvar(img, caminho, tamanho):
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    img.resize((tamanho, tamanho), Image.LANCZOS).save(caminho)
    print("gerado", os.path.relpath(caminho, RAIZ), tamanho)


def main():
    icone = icone_completo()
    salvar(icone, os.path.join(RAIZ, "assets/icon.png"), 512)
    # Logo da interface no tamanho exibido (40px, 96 cobre
    # escala 200%): embutir o de 512 so pesava o executavel.
    salvar(icone, os.path.join(RAIZ, "assets/logo-ui.png"), 96)

    ico = icone.resize((256, 256), Image.LANCZOS)
    ico.save(os.path.join(RAIZ, "assets/icon.ico"),
             sizes=[(16, 16), (24, 24), (32, 32), (48, 48),
                    (64, 64), (128, 128), (256, 256)])
    print("gerado assets/icon.ico")

    redondo = icone.copy()
    mascara = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mascara).ellipse([0, 0, S, S], fill=255)
    redondo.putalpha(mascara)

    densidades = {"mdpi": 48, "hdpi": 72, "xhdpi": 96,
                  "xxhdpi": 144, "xxxhdpi": 192}
    for nome, tamanho in densidades.items():
        pasta = os.path.join(RAIZ, f"android/app/src/main/res/mipmap-{nome}")
        salvar(icone, os.path.join(pasta, "ic_launcher.png"), tamanho)
        salvar(redondo, os.path.join(pasta, "ic_launcher_round.png"), tamanho)

    salvar(frente_adaptativa(),
           os.path.join(RAIZ,
                        "android/app/src/main/res/drawable-nodpi/"
                        "ic_launcher_foreground.png"),
           432)


if __name__ == "__main__":
    main()
