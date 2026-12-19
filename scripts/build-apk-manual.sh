#!/usr/bin/env bash
# Monta o APK sem Gradle, para ambientes onde o daemon do Gradle
# não completa a conversa. Requer SDK 34, JDK 17, NDK, cargo-ndk e
# os jars do Kotlin indicados nas variáveis abaixo.
set -euo pipefail
cd "$(dirname "$0")/.."
SDK="${ANDROID_HOME:?defina ANDROID_HOME}"
JDK="${JAVA_HOME:?defina JAVA_HOME}"
CACHE="${KOTLIN_CACHE:?defina KOTLIN_CACHE com os jars do Kotlin}"
VERSAO="${1:-0.2.0}"
CODIGO="${2:-2}"
BT="$SDK/build-tools/34.0.0"
KC=$(find "$CACHE" -name "kotlin-compiler-embeddable-2.0.20.jar" | head -1)
KS=$(find "$CACHE" -name "kotlin-stdlib-2.0.20.jar" | head -1)
TR=$(find "$CACHE" -name "trove4j*.jar" | head -1)
AN=$(find "$CACHE" -name "annotations-13*.jar" | head -1)
CO=$(find "$CACHE" -name "kotlinx-coroutines-core-jvm-*.jar" | head -1)
export PATH="$HOME/.cargo/bin:$PATH"
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release -p farol-android
WORK=$(mktemp -d)
mkdir -p "$WORK/classes" "$WORK/dex" "$WORK/res"
sed 's|<manifest xmlns:android="http://schemas.android.com/apk/res/android">|<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="app.farol">|' android/app/src/main/AndroidManifest.xml > "$WORK/AndroidManifest.xml"
"$BT/aapt2" compile --dir android/app/src/main/res -o "$WORK/res/res.zip"
"$BT/aapt2" link -o "$WORK/base.apk" -I "$SDK/platforms/android-34/android.jar" --manifest "$WORK/AndroidManifest.xml" --min-sdk-version 26 --target-sdk-version 34 --version-code "$CODIGO" --version-name "$VERSAO" "$WORK/res/res.zip"
"$JDK/bin/java" -cp "$KC:$KS:$TR:$AN:$CO" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -classpath "$SDK/platforms/android-34/android.jar:$KS" -d "$WORK/classes" android/app/src/main/java/app/farol/*.kt
(cd "$WORK/classes" && zip -qr "$WORK/classes.jar" .)
"$JDK/bin/java" -cp "$BT/lib/d8.jar" com.android.tools.r8.D8 --lib "$SDK/platforms/android-34/android.jar" --min-api 26 --output "$WORK/dex" "$WORK/classes.jar" "$KS"
cp "$WORK/base.apk" "$WORK/unsigned.apk"
(cd "$WORK/dex" && zip -q "$WORK/unsigned.apk" classes.dex)
mkdir -p "$WORK/lib/arm64-v8a"
cp android/app/src/main/jniLibs/arm64-v8a/libfarol.so "$WORK/lib/arm64-v8a/"
(cd "$WORK" && zip -q unsigned.apk lib/arm64-v8a/libfarol.so)
"$BT/zipalign" -f -p 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"
mkdir -p dist .tools
if [ ! -f .tools/debug.keystore ]; then
  "$JDK/bin/keytool" -genkeypair -keystore .tools/debug.keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
fi
"$BT/apksigner" sign --ks .tools/debug.keystore --ks-pass pass:android --key-pass pass:android --out "dist/farol-$VERSAO-android-debug.apk" "$WORK/aligned.apk"
rm -f dist/*.idsig
"$BT/apksigner" verify "dist/farol-$VERSAO-android-debug.apk"
echo "APK pronto: dist/farol-$VERSAO-android-debug.apk"
