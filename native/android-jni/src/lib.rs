//! JNI transport for `io.github.noureldin.francox.keyboard.engine.NativeBridge`.
//!
//! This layer holds no conversion logic. It:
//! - owns the `Engine` behind an opaque `jlong` handle,
//! - converts strings across the boundary,
//! - stops every panic at the boundary (`catch_unwind`) and silences the
//!   panic hook, because std panic messages can quote string contents and
//!   typed text must never be logged,
//! - reports results as a `String[]`: `[status, candidate...]`, where status
//!   is `ok`, `no_conversion` or `error:<code>`.
//!
//! The Kotlin side calls every function from a single worker thread, so a
//! handle is never used concurrently with its destruction.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Once;

use francox_engine::{Engine, EngineError, Request, Scope, Status};
use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jint, jlong, jobjectArray, jstring, JNI_FALSE};
use jni::JNIEnv;

static QUIET_PANICS: Once = Once::new();

fn silence_panics() {
    QUIET_PANICS.call_once(|| std::panic::set_hook(Box::new(|_| {})));
}

fn status_code(status: Status) -> &'static str {
    match status {
        Status::Ok => "ok",
        Status::NoConversion => "no_conversion",
        Status::Error(EngineError::InvalidInput) => "error:invalid_input",
        Status::Error(EngineError::OversizedInput) => "error:oversized_input",
        Status::Error(EngineError::UnsupportedLocale) => "error:unsupported_locale",
        Status::Error(EngineError::InvalidRange) => "error:invalid_range",
    }
}

/// # Safety
/// `handle` must be 0 or a live pointer returned by `nativeCreate`.
unsafe fn engine_ref<'a>(handle: jlong) -> Option<&'a Engine> {
    (handle as *const Engine).as_ref()
}

#[no_mangle]
pub extern "system" fn Java_io_github_noureldin_francox_keyboard_engine_NativeBridge_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    silence_panics();
    catch_unwind(|| match Engine::new() {
        Ok(engine) => Box::into_raw(Box::new(engine)) as jlong,
        Err(_) => 0,
    })
    .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_io_github_noureldin_francox_keyboard_engine_NativeBridge_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    let _ = catch_unwind(|| {
        // SAFETY: the handle came from nativeCreate and Kotlin destroys it once.
        drop(unsafe { Box::from_raw(handle as *mut Engine) });
    });
}

#[no_mangle]
pub extern "system" fn Java_io_github_noureldin_francox_keyboard_engine_NativeBridge_nativeVersion(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: see engine_ref.
        let Some(engine) = (unsafe { engine_ref(handle) }) else {
            return std::ptr::null_mut();
        };
        env.new_string(engine.version())
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_io_github_noureldin_francox_keyboard_engine_NativeBridge_nativeConvert(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    request_id: jlong,
    text: JString,
    phrase: jboolean,
    max_candidates: jint,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        convert(
            &mut env,
            handle,
            request_id,
            &text,
            phrase != JNI_FALSE,
            max_candidates,
        )
        .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

fn convert(
    env: &mut JNIEnv,
    handle: jlong,
    request_id: jlong,
    text: &JString,
    phrase: bool,
    max_candidates: jint,
) -> jni::errors::Result<jobjectArray> {
    // SAFETY: see engine_ref.
    let out: Vec<String> = match unsafe { engine_ref(handle) } {
        None => vec!["error:not_ready".to_owned()],
        Some(engine) => {
            let text: String = env.get_string(text)?.into();
            let scope = if phrase { Scope::Phrase } else { Scope::Word };
            let mut request = Request::new(request_id as u64, text, scope);
            request.max_candidates = usize::try_from(max_candidates).unwrap_or(0);
            let response = engine.convert(&request);
            std::iter::once(status_code(response.status).to_owned())
                .chain(response.candidates.into_iter().map(|c| c.text))
                .collect()
        }
    };
    let array = env.new_object_array(out.len() as jint, "java/lang/String", JObject::null())?;
    for (i, s) in out.iter().enumerate() {
        let js = env.new_string(s)?;
        env.set_object_array_element(&array, i as jint, &js)?;
        env.delete_local_ref(js)?;
    }
    Ok(array.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_has_a_stable_code() {
        assert_eq!(status_code(Status::Ok), "ok");
        assert_eq!(status_code(Status::NoConversion), "no_conversion");
        assert_eq!(
            status_code(Status::Error(EngineError::OversizedInput)),
            "error:oversized_input"
        );
    }

    #[test]
    fn null_handle_is_not_dereferenced() {
        // SAFETY: 0 is explicitly allowed.
        assert!(unsafe { engine_ref(0) }.is_none());
    }
}
