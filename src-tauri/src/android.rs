use std::error::Error;

use jni::{JavaVM, objects::JObject};

/// Lets Android itself check certificates. Must run before the first connection.
pub fn connect_certificate_checks() -> Result<(), Box<dyn Error>> {
    let android = ndk_context::android_context();
    // SAFETY: Tauri sets both pointers before the app starts and they stay valid while it runs.
    let java = unsafe { JavaVM::from_raw(android.vm().cast()) };
    java.attach_current_thread(|env| -> jni::errors::Result<()> {
        let context = unsafe { JObject::from_raw(env, android.context().cast()) };
        rustls_platform_verifier::android::init_with_env(env, context)
    })?;
    Ok(())
}
