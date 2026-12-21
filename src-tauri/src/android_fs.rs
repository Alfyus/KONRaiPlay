use tauri::plugin::{Builder, TauriPlugin};
use tauri::Wry;

#[cfg(target_os = "android")]
pub struct KonFs(pub tauri::plugin::PluginHandle<Wry>);

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("konfs")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle = _api.register_android_plugin("com.koncommunity.konraiplay", "KonFsPlugin")?;
                _app.manage(KonFs(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
pub async fn call(app: &tauri::AppHandle, command: &str) -> Result<serde_json::Value, String> {
    use tauri::Manager;
    let fs = app.state::<KonFs>();
    fs.0.run_mobile_plugin_async::<serde_json::Value>(command, serde_json::json!({}))
        .await
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
pub async fn call(_app: &tauri::AppHandle, _command: &str) -> Result<serde_json::Value, String> {
    Err("disponibile solo su Android".into())
}
