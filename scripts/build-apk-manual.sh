#!/usr/bin/env bash
# Monta o APK sem Gradle, para ambientes onde o daemon do Gradle
# não completa a conversa. Requer SDK 34, JDK 17, NDK, cargo-ndk e
# os jars do Kotlin indicados nas variáveis abaixo.
#
# Uso: ./scripts/build-apk-manual.sh [versao] [codigo]
# Sem argumentos, monta a 2.0.0 com código 20000.
#
# Com FAROL_R8=1, o dex sai pelo R8 com redução e ofuscação,
# usando as regras de scripts/farol.pro, que guardam a ponte JNI
# chamada pelo nome a partir do Rust. Sem a variável, o caminho
# continua o D8 de sempre, sem redução. O R8 da build manual é
# opcional até ser conferido em aparelho real.
set -euo pipefail
cd "$(dirname "$0")/.."
SDK="${ANDROID_HOME:?defina ANDROID_HOME}"
JDK="${JAVA_HOME:?defina JAVA_HOME}"
CACHE="${KOTLIN_CACHE:?defina KOTLIN_CACHE com os jars do Kotlin}"
VERSAO="${1:-2.0.0}"
CODIGO="${2:-20000}"
BT="$SDK/build-tools/34.0.0"
KC=$(find "$CACHE" -name "kotlin-compiler-embeddable-2.0.20.jar" | head -1)
KS=$(find "$CACHE" -name "kotlin-stdlib-2.0.20.jar" | head -1)
TR=$(find "$CACHE" -name "trove4j*.jar" | head -1)
AN=$(find "$CACHE" -name "annotations-13*.jar" | head -1)
CO=$(find "$CACHE" -name "kotlinx-coroutines-core-jvm-*.jar" | head -1)
export PATH="$HOME/.cargo/bin:$PATH"
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release -p farol-android
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/classes" "$WORK/dex" "$WORK/res" "$WORK/gen"
sed 's|<manifest xmlns:android="http://schemas.android.com/apk/res/android">|<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="app.farol">|' android/app/src/main/AndroidManifest.xml > "$WORK/AndroidManifest.xml"
"$BT/aapt2" compile --dir android/app/src/main/res -o "$WORK/res/res.zip"
# O --java gera o R.java com as chaves dos textos dos três
# idiomas, que o Kotlin usa via R.string. Sem isso, a build
# manual não compila a interface traduzida.
"$BT/aapt2" link -o "$WORK/base.apk" -I "$SDK/platforms/android-34/android.jar" --manifest "$WORK/AndroidManifest.xml" --min-sdk-version 26 --target-sdk-version 34 --version-code "$CODIGO" --version-name "$VERSAO" --java "$WORK/gen" "$WORK/res/res.zip"
"$JDK/bin/javac" -encoding UTF-8 -source 17 -target 17 -cp "$SDK/platforms/android-34/android.jar" -d "$WORK/classes" "$WORK"/gen/app/farol/*.java
"$JDK/bin/java" -cp "$KC:$KS:$TR:$AN:$CO" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -classpath "$SDK/platforms/android-34/android.jar:$KS:$WORK/classes" -d "$WORK/classes" android/app/src/main/java/app/farol/*.kt
(cd "$WORK/classes" && zip -qr "$WORK/classes.jar" .)
if [ "${FAROL_R8:-0}" = "1" ]; then
  echo "Dex pelo R8, com a guarda JNI de scripts/farol.pro"
  "$JDK/bin/java" -cp "$BT/lib/d8.jar" com.android.tools.r8.R8 --release --lib "$SDK/platforms/android-34/android.jar" --min-api 26 --pg-conf scripts/farol.pro --output "$WORK/dex" "$WORK/classes.jar" "$KS"
else
  "$JDK/bin/java" -cp "$BT/lib/d8.jar" com.android.tools.r8.D8 --lib "$SDK/platforms/android-34/android.jar" --min-api 26 --output "$WORK/dex" "$WORK/classes.jar" "$KS"
fi
cp "$WORK/base.apk" "$WORK/unsigned.apk"
(cd "$WORK/dex" && zip -q "$WORK/unsigned.apk" classes.dex)
mkdir -p "$WORK/lib/arm64-v8a"
cp android/app/src/main/jniLibs/arm64-v8a/libfarol.so "$WORK/lib/arm64-v8a/"
(cd "$WORK" && zip -q unsigned.apk lib/arm64-v8a/libfarol.so)
"$BT/zipalign" -f -p 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"
mkdir -p dist .tools
# Assinatura definitiva quando a chave local existir, em .tools,
# fora do Git. Sem ela, cai para a chave de depuração. O arquivo
# de senha tem a mesma senha em duas linhas, uma para a loja e
# outra para a chave, porque o apksigner lê o arquivo em sequência.
CHAVE="${FAROL_KEYSTORE:-.tools/farol-release.keystore}"
SENHA_ARQUIVO="${FAROL_KEYSTORE_PASS_FILE:-.tools/farol-release.pass}"
APELIDO="${FAROL_KEY_ALIAS:-farol}"
if [ -f "$CHAVE" ] && [ -f "$SENHA_ARQUIVO" ]; then
  SAIDA="dist/farol-$VERSAO-android.apk"
  "$BT/apksigner" sign --ks "$CHAVE" --ks-key-alias "$APELIDO" \
    --ks-pass "file:$SENHA_ARQUIVO" --key-pass "file:$SENHA_ARQUIVO" \
    --out "$SAIDA" "$WORK/aligned.apk"
else
  if [ ! -f .tools/debug.keystore ]; then
    "$JDK/bin/keytool" -genkeypair -keystore .tools/debug.keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
  fi
  SAIDA="dist/farol-$VERSAO-android-debug.apk"
  "$BT/apksigner" sign --ks .tools/debug.keystore --ks-pass pass:android --key-pass pass:android --out "$SAIDA" "$WORK/aligned.apk"
fi
rm -f dist/*.idsig
"$BT/apksigner" verify "$SAIDA"
echo "APK pronto: $SAIDA"
# Zip final para entregar o APK sem arquivo solto. O APK continua
# em dist com o nome dele, para a release e para a atualizacao.
ZIP="dist/farol-$VERSAO-android.zip"
rm -f "$ZIP"
zip -qj "$ZIP" "$SAIDA"
zip -Tq "$ZIP"
echo "Zip pronto: $ZIP"
