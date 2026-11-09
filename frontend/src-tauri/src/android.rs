//! Android's background collection: WorkManager's job (SyncWorker.kt, through VogaNative.kt)
//! calls `runOnce` in the app's process, with or without the app open. It collects until nothing
//! is due or the budget runs out (scheduler::run_once) and returns the alerts to notify, as JSON.

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring};
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_voga_app_VogaNative_runOnce(mut env: JNIEnv, _class: JClass, data_dir: JString, metered: jboolean, budget_seconds: jint) -> jstring {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("voga"));
    let dir: String = match env.get_string(&data_dir) {
        Ok(dir) => dir.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    crate::collect::official::set_metered(metered != 0);
    let budget = std::time::Duration::from_secs(budget_seconds.max(30) as u64);
    let result = std::panic::catch_unwind(|| tauri::async_runtime::block_on(crate::collect::scheduler::run_once(dir.into(), budget)));
    crate::collect::official::set_metered(false);
    let json = match result {
        Ok(Ok(json)) => json,
        Ok(Err(e)) => {
            log::warn!("Background: {e}");
            "[]".to_string()
        }
        Err(_) => {
            log::error!("Background: the collection panicked");
            "[]".to_string()
        }
    };
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}
