//! Ponte JNI do cliente ZimaOS (cliente independente para ZimaOS).
//!
//! Mesmo padrão do Recomp Save Sync e do TVRemoteFree: a interface
//! Android continua em Kotlin e o Rust entra via NDK, com a
//! fronteira em JSON e uma sessão de longa vida no Rust.
//!
//! Lado Kotlin, em app.farol.RustCore:
//! ```kotlin
//! object RustCore {
//!     init { System.loadLibrary("farol") }
//!     @JvmStatic external fun nativeCreate(): Long
//!     @JvmStatic external fun nativeDestroy(id: Long)
//!     @JvmStatic external fun nativeCommand(id: Long, json: String): String?
//!     @JvmStatic external fun nativeVersion(): String?
//! }
//! ```

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use farol_core::Session;
use jni::objects::{JClass, JString};
use jni::sys::{jlong, jstring};
use jni::JNIEnv;

fn sessions() -> &'static Mutex<HashMap<u64, Arc<Session>>> {
    static SESSIONS: OnceLock<Mutex<HashMap<u64, Arc<Session>>>> = OnceLock::new();
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn return_string(env: &JNIEnv, value: String) -> jstring {
    match env.new_string(value) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_app_farol_RustCore_nativeCreate(_env: JNIEnv, _class: JClass) -> jlong {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut mapa) = sessions().lock() {
        mapa.insert(id, Arc::new(Session::new()));
        id as jlong
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_app_farol_RustCore_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    id: jlong,
) {
    if let Ok(mut mapa) = sessions().lock() {
        mapa.remove(&(id as u64));
    }
}

#[no_mangle]
pub extern "system" fn Java_app_farol_RustCore_nativeCommand(
    mut env: JNIEnv,
    _class: JClass,
    id: jlong,
    json: JString,
) -> jstring {
    let entrada: String = match env.get_string(&json) {
        Ok(s) => s.into(),
        Err(_) => return return_string(&env, r#"{"ok":false,"error":"Comando ilegível."}"#.into()),
    };
    let session = sessions()
        .lock()
        .ok()
        .and_then(|mapa| mapa.get(&(id as u64)).cloned());
    let resposta = match session {
        Some(session) => session.handle_command(&entrada),
        None => r#"{"ok":false,"error":"Sessão não encontrada."}"#.into(),
    };
    return_string(&env, resposta)
}

#[no_mangle]
pub extern "system" fn Java_app_farol_RustCore_nativeVersion(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    return_string(&env, farol_core::VERSION.to_string())
}
