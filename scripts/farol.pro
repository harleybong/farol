# Regras do R8 para a build manual do APK, usadas so quando
# FAROL_R8=1 no scripts/build-apk-manual.sh. Espelham a regra do
# android/app/proguard-rules.pro da build com Gradle.
#
# A ponte JNI e chamada pelo nome a partir do Rust, entao a
# classe RustCore e qualquer metodo native ficam fora de
# renomeacao e remocao. Sem isso o app abre e o nucleo nao liga.
-keep class app.farol.RustCore { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}

# Avisos de classes opcionais das bibliotecas empacotadas. Elas
# nao entram no caminho do app e nao devem travar a build manual.
-dontwarn org.jetbrains.annotations.**
-dontwarn kotlinx.coroutines.**

# Sem manifesto como entrada, o R8 manual precisa manter as
# classes do app chamadas pelo sistema, como a MainActivity.
-keep class app.farol.** { *; }
