#!/usr/bin/env python3
"""Confere a paridade dos textos do Farol Android.

Verifica que values (português, o padrão), values-pt, values-en e
values-es têm exatamente as mesmas chaves, que os marcadores de
formato (%1$s, %2$d e afins) batem entre os idiomas, que nenhum
texto está vazio e que toda chave usada no Kotlin e no manifesto
existe. Sai com código 1 e lista os problemas quando algo diverge.

Uso: python3 android/scripts/conferir_i18n.py
"""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
RES = RAIZ / "android" / "app" / "src" / "main" / "res"
PASTAS = {
    "values (pt, padrão)": RES / "values" / "strings.xml",
    "values-pt": RES / "values-pt" / "strings.xml",
    "values-en": RES / "values-en" / "strings.xml",
    "values-es": RES / "values-es" / "strings.xml",
}
MARCADOR = re.compile(r"%(?:\d+\$)?[a-zA-Z%]")
USO = re.compile(r"R\.string\.([a-z0-9_]+)|@string/([a-z0-9_]+)")


def ler(caminho):
    arvore = ET.parse(caminho)
    textos = {}
    duplicadas = []
    for elemento in arvore.getroot().iter("string"):
        nome = elemento.get("name")
        if nome in textos:
            duplicadas.append(nome)
        textos[nome] = "".join(elemento.itertext())
    return textos, duplicadas


def marcadores(texto):
    # %% é porcentagem literal, não consome argumento.
    return sorted(m for m in MARCADOR.findall(texto) if m != "%%")


def main():
    problemas = []
    tabelas = {}
    for rotulo, caminho in PASTAS.items():
        if not caminho.exists():
            problemas.append(f"falta o arquivo {caminho}")
            continue
        textos, duplicadas = ler(caminho)
        tabelas[rotulo] = textos
        for nome in duplicadas:
            problemas.append(f"{rotulo}: chave duplicada {nome}")
        for nome, texto in textos.items():
            if not texto.strip(' "'):
                problemas.append(f"{rotulo}: texto vazio em {nome}")

    if tabelas:
        referencia_rotulo = "values (pt, padrão)"
        referencia = tabelas.get(referencia_rotulo, {})
        for rotulo, textos in tabelas.items():
            if rotulo == referencia_rotulo:
                continue
            for nome in sorted(set(referencia) - set(textos)):
                problemas.append(f"{rotulo}: falta a chave {nome}")
            for nome in sorted(set(textos) - set(referencia)):
                problemas.append(f"{rotulo}: chave a mais {nome}")
            for nome in sorted(set(referencia) & set(textos)):
                esperado = marcadores(referencia[nome])
                achado = marcadores(textos[nome])
                if esperado != achado:
                    problemas.append(
                        f"{rotulo}: marcadores de {nome} são {achado}, "
                        f"esperado {esperado}"
                    )

        usadas = set()
        fontes = list(
            (RAIZ / "android" / "app" / "src" / "main" / "java").rglob("*.kt")
        )
        fontes.append(RAIZ / "android" / "app" / "src" / "main" / "AndroidManifest.xml")
        for fonte in fontes:
            for achado in USO.findall(fonte.read_text(encoding="utf-8")):
                usadas.add(achado[0] or achado[1])
        for nome in sorted(usadas - set(referencia)):
            problemas.append(f"chave usada e não definida: {nome}")
        nao_usadas = sorted(set(referencia) - usadas)
        if nao_usadas:
            print("Aviso, chaves definidas e não usadas:", ", ".join(nao_usadas))

    if problemas:
        print("Paridade de idiomas com problemas:")
        for problema in problemas:
            print(" -", problema)
        return 1
    total = len(next(iter(tabelas.values()))) if tabelas else 0
    print(
        f"Paridade de idiomas ok: {total} chaves em português, "
        "inglês e espanhol, marcadores conferidos."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
