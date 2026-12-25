# Regras do R8 da release (isMinifyEnabled no build.gradle.kts).
# A ponte JNI é chamada pelo nome a partir do Rust, e o
# JobService do backup e o receiver da atualização entram pelo
# manifesto: manter o pacote inteiro evita quebrar a chamada
# nativa por ofuscação. O ganho do R8 fica no código das
# bibliotecas e no encolhimento de recursos.
-keep class app.farol.** { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}
-keepattributes Signature,InnerClasses,EnclosingMethod
