//! JNI bridge: lets the Kotlin Android host call the shared Rust engine logic.
//! Java class: com.example.arelz.RustBridge (see RustBridge.kt).

use arelz_core::{build_url, ENGINES};
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring};
use jni::JNIEnv;
use std::ptr;

#[no_mangle]
pub extern "system" fn Java_com_example_arelz_RustBridge_engineCount(_env: JNIEnv, _class: JClass) -> jint {
    ENGINES.len() as jint
}

#[no_mangle]
pub extern "system" fn Java_com_example_arelz_RustBridge_engineName<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    index: jint,
) -> jstring {
    match ENGINES.get(index as usize) {
        Some(engine) => env
            .new_string(engine.name)
            .map(|s| s.into_raw())
            .unwrap_or(ptr::null_mut()),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_arelz_RustBridge_needsImageUrl(
    _env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jboolean {
    ENGINES
        .get(index as usize)
        .map_or(false, |engine| engine.needs_image_url) as jboolean
}

/// Returns the search URL, or null when the input is invalid.
#[no_mangle]
pub extern "system" fn Java_com_example_arelz_RustBridge_buildUrl<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    index: jint,
    query: JString<'local>,
) -> jstring {
    let query: String = match env.get_string(&query) {
        Ok(java_str) => java_str.into(),
        Err(_) => return ptr::null_mut(),
    };
    match build_url(index as usize, &query) {
        Ok(url) => env
            .new_string(url)
            .map(|s| s.into_raw())
            .unwrap_or(ptr::null_mut()),
        Err(_) => ptr::null_mut(),
    }
}
