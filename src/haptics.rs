use crate::settings::Settings;

pub(crate) fn vibrate(settings: &Settings, ms: u32) {
    if settings.vibration && ms > 0 {
        #[cfg(target_os = "android")]
        android_vibrate(ms as i64);
    }
}

#[cfg(target_os = "android")]
fn android_vibrate(ms: i64) {
    use jni::JavaVM;
    use jni::objects::{JObject, JValue};

    let Some(app) = bevy::android::ANDROID_APP.get() else {
        return;
    };
    let vm = match unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) } {
        Ok(vm) => vm,
        Err(_) => return,
    };
    let Ok(mut env) = vm.attach_current_thread() else {
        return;
    };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let Ok(name) = env.new_string("vibrator") else {
        return;
    };
    let service = env.call_method(
        &activity,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&name)],
    );
    let vibrator = match service.and_then(|v| v.l()) {
        Ok(v) if !v.is_null() => v,
        _ => {
            let _ = env.exception_clear();
            return;
        }
    };
    if env
        .call_method(&vibrator, "vibrate", "(J)V", &[JValue::Long(ms)])
        .is_err()
    {
        let _ = env.exception_clear();
    }
}
