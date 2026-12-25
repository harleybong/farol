#!/usr/bin/env bash
# Assina o executável e o instalador do Windows com certificado
# autoassinado local, guardado em .tools, fora do Git.
# Certificado autoassinado não tira o aviso do SmartScreen para
# outras pessoas. Só certificado de autoridade reconhecida tira.
#
# Uso: ./scripts/sign-windows.sh [versao]
# Sem argumento, assina a 2.0.0. Espera o executável já compilado
# em dist/farol-<versao>-windows.exe, monta o instalador com o
# makensis passando a mesma versão, assina os dois e fecha o zip
# final em dist/farol-<versao>-windows.zip, para entregar sem
# executável solto.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSAO="${1:-2.0.0}"
EXE="dist/farol-$VERSAO-windows.exe"
INSTALADOR="dist/farol-$VERSAO-windows-instalador.exe"
ZIP="dist/farol-$VERSAO-windows.zip"
if [ ! -f "$EXE" ]; then
  echo "Falta $EXE. Compile o Windows antes de assinar." >&2
  exit 1
fi
for ferramenta in osslsigncode makensis zip; do
  if ! command -v "$ferramenta" >/dev/null 2>&1; then
    echo "Falta a ferramenta $ferramenta no PATH." >&2
    exit 1
  fi
done
CERT="${FAROL_WINDOWS_CERT:-.tools/farol-windows.pfx}"
SENHA_ARQUIVO="${FAROL_WINDOWS_CERT_PASS_FILE:-.tools/farol-windows.pass}"
CERT_PEM="${FAROL_WINDOWS_CERT_PEM:-.tools/farol-windows-cert.pem}"
mkdir -p .tools dist
if [ ! -f "$SENHA_ARQUIVO" ]; then
  openssl rand -base64 36 > "$SENHA_ARQUIVO"
  chmod 600 "$SENHA_ARQUIVO"
fi
if [ ! -f "$CERT" ]; then
  TRABALHO=$(mktemp -d)
  openssl req -x509 -newkey rsa:4096 -sha256 -days 3650 -nodes \
    -keyout "$TRABALHO/chave.pem" -out "$TRABALHO/cert.pem" \
    -subj "/CN=Farol/O=Farol" \
    -addext "keyUsage=critical,digitalSignature" \
    -addext "extendedKeyUsage=codeSigning" >/dev/null 2>&1
  openssl pkcs12 -export -out "$CERT" \
    -inkey "$TRABALHO/chave.pem" -in "$TRABALHO/cert.pem" \
    -name "Farol" -passout "file:$SENHA_ARQUIVO"
  chmod 600 "$CERT"
  cp "$TRABALHO/cert.pem" "$CERT_PEM"
  rm -rf "$TRABALHO"
fi
if [ ! -f "$CERT_PEM" ]; then
  openssl pkcs12 -in "$CERT" -nokeys -clcerts -out "$CERT_PEM" \
    -passin "file:$SENHA_ARQUIVO" 2>/dev/null
fi
assinar() {
  local arquivo="$1"
  local temporario="$arquivo.assinado"
  osslsigncode sign -pkcs12 "$CERT" -pass "$(cat "$SENHA_ARQUIVO")" \
    -n "Farol" -h sha256 -in "$arquivo" -out "$temporario" >/dev/null
  mv "$temporario" "$arquivo"
  osslsigncode verify -CAfile "$CERT_PEM" -in "$arquivo" >/dev/null
  echo "Assinado e verificado: $arquivo"
}
assinar "$EXE"
makensis -V2 -DVERSION="$VERSAO" installer/farol.nsi
assinar "$INSTALADOR"
rm -f "$ZIP"
zip -qj "$ZIP" "$EXE" "$INSTALADOR"
zip -Tq "$ZIP"
echo "Zip pronto: $ZIP"
