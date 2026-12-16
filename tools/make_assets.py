#!/usr/bin/env python3
"""Gera print.png, demo.gif e logo.svg do ARA 282 (azul vidro)."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
FUNDO, AZUL, TEXTO, SUAVE = "#081a33", "#38bdf8", "#eaf6ff", "#8fb8dd"


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) \
        else ImageFont.load_default()


def vidro(d, caixa, raio=24):
    d.rounded_rectangle(caixa, raio, fill=(255, 255, 255, 26),
                        outline=(255, 255, 255, 56))


def quadro(progresso=1.0):
    img = Image.new("RGB", (1200, 750), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([720, -280, 1400, 320], fill=(14, 165, 233, 80))
    d.ellipse([-260, 440, 340, 920], fill=(37, 99, 235, 70))
    x = 48
    for i, rotulo in enumerate(["Recados", "Reuniões", "Confirmações"]):
        larg = 34 + len(rotulo) * 9
        d.rounded_rectangle([x, 36, x + larg, 72], 18,
                            fill=AZUL if i == 0 else (255, 255, 255, 30))
        d.text((x + 17, 45), rotulo, font=fonte(16, i == 0),
               fill="#04263b" if i == 0 else TEXTO)
        x += larg + 12
    d.text((48, 92), "Pais ", font=fonte(46, True), fill=TEXTO)
    d.text((48 + d.textlength("Pais ", font=fonte(46, True)), 92),
           "& Escola", font=fonte(46, True), fill=AZUL)
    d.text((48, 152), "Quem confirmou, quem falta, o que vence — sem sair da escola.",
           font=fonte(19), fill=SUAVE)
    numeros = [(f"{69.8 * progresso:.1f}%".replace(".", ","), "confirmações"),
               (str(int(42 - 20 * progresso)), "pendentes"),
               ("2", "recados urgentes"), ("3", "reuniões")]
    for i, (valor, rotulo) in enumerate(numeros):
        x = 48 + i * 278
        vidro(d, [x, 196, x + 258, 312])
        d.text((x + 22, 214), valor, font=fonte(42, True),
               fill=AZUL if i % 2 == 0 else TEXTO)
        d.text((x + 22, 272), rotulo, font=fonte(16), fill=SUAVE)
    # coluna de recados (vidro)
    vidro(d, [48, 340, 742, 702])
    d.text((74, 360), "Recados — urgentes primeiro", font=fonte(21, True), fill=TEXTO)
    recados = [("⚠ 9º A · AUTORIZAÇÃO", "Autorização da visita ao museu", 21, 28, True),
               ("⚠ 1º EM · HORÁRIO", "Mudança no horário da sexta-feira", 18, 31, True),
               ("9º B · EVENTO", "Festa de encerramento: prato coletivo", 20, 26, False)]
    for i, (etiqueta, titulo, rec, esp, urgente) in enumerate(recados):
        y = 402 + i * 98
        d.rounded_rectangle([74, y, 716, y + 86], 18, fill=(11, 39, 74, 220),
                            outline=(244, 63, 94, 140) if urgente else (255, 255, 255, 36))
        d.text((94, y + 12), etiqueta, font=fonte(13, True),
               fill="#fda4af" if urgente else AZUL)
        d.text((94, y + 32), titulo, font=fonte(18, True), fill=TEXTO)
        d.rounded_rectangle([94, y + 62, 560, y + 74], 6, fill=(255, 255, 255, 36))
        d.rounded_rectangle([94, y + 62, 94 + int(466 * rec / esp * progresso), y + 74], 6,
                            fill=AZUL)
        d.text((576, y + 56), f"{int(rec * progresso)}/{esp}", font=fonte(16, True), fill=TEXTO)
    # coluna de reuniões
    vidro(d, [766, 340, 1152, 702])
    d.text((792, 360), "Reuniões próximas", font=fonte(21, True), fill=TEXTO)
    reunioes = [("1d", "Plantão de dúvidas", "todas · online"),
                ("3d", "Conselho de classe", "9º A · Sala 12"),
                ("9d", "Projetos finais", "1º EM · Auditório")]
    for i, (quando, titulo, detalhe) in enumerate(reunioes):
        y = 408 + i * 92
        d.rounded_rectangle([792, y, 852, y + 56], 16, fill=AZUL)
        d.text((806, y + 14), quando, font=fonte(20, True), fill="#04263b")
        d.text((870, y + 4), titulo, font=fonte(17, True), fill=TEXTO)
        d.text((870, y + 30), detalhe, font=fonte(14), fill=SUAVE)
    return img


def main():
    os.makedirs(RAIZ, exist_ok=True)
    quadro().save(os.path.join(RAIZ, "print.png"))
    quadros = [quadro(p / 10) for p in range(11)] + [quadro()] * 5
    quadros[0].save(os.path.join(RAIZ, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=240, loop=0)
    logo = """<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120" viewBox="0 0 120 120">
<rect width="120" height="120" rx="28" fill="#081a33"/>
<rect x="20" y="26" width="80" height="52" rx="14" fill="#0ea5e9" opacity="0.35"/>
<path d="M24 34 L60 58 L96 34" fill="none" stroke="#38bdf8" stroke-width="6"
 stroke-linecap="round"/>
<circle cx="92" cy="78" r="14" fill="#38bdf8"/>
<path d="M86 78 l5 5 l8 -9" fill="none" stroke="#04263b" stroke-width="4" stroke-linecap="round"/>
<text x="60" y="112" text-anchor="middle" font-family="sans-serif" font-size="15"
 font-weight="700" fill="#eaf6ff">282</text></svg>
"""
    with open(os.path.join(RAIZ, "logo.svg"), "w", encoding="utf-8") as fh:
        fh.write(logo)
    print("assets gerados: print.png, demo.gif, logo.svg")


if __name__ == "__main__":
    main()
