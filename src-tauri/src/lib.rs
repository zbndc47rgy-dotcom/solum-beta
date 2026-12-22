mod ely;
mod instances;
mod java;
mod launch;
mod msa;

use serde::Serialize;
use std::path::PathBuf;
use tauri::Manager;

fn data(app: &tauri::AppHandle, sub: &str) -> Result<PathBuf, String> {
    app.path().app_data_dir().map(|p| p.join(sub)).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_instances(app: tauri::AppHandle) -> Result<Vec<instances::Instance>, String> {
    instances::list(&data(&app, "instances")?)
}

#[tauri::command]
fn create_instance(app: tauri::AppHandle, name: String, version: String, loader: String, memory_gb: u8) -> Result<instances::Instance, String> {
    instances::create(&data(&app, "instances")?, &name, &version, &loader, memory_gb)
}

#[tauri::command]
fn remove_instance(app: tauri::AppHandle, id: String) -> Result<(), String> {
    instances::remove(&data(&app, "instances")?, &data(&app, "trash")?, &id)
}

#[tauri::command]
async fn play_instance(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let root = data(&app, "")?;
    let session = app.state::<msa::State>().lock().map_err(|e| e.to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let item = instances::list(&root.join("instances"))?.into_iter().find(|i| i.id == id).ok_or("Сборка не найдена")?;
        launch::play(&root, &item, session.as_ref())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ely_login(app: tauri::AppHandle, client_id: String, client_secret: String) -> Result<ely::Account, String> {
    let root = data(&app, "")?;
    tauri::async_runtime::spawn_blocking(move || ely::login(&root, &client_id, &client_secret)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn ely_account(app: tauri::AppHandle) -> Result<Option<ely::Account>, String> {
    Ok(ely::current(&data(&app, "")?))
}

#[tauri::command]
fn ely_logout(app: tauri::AppHandle) -> Result<(), String> {
    ely::logout(&data(&app, "")?)
}

#[tauri::command]
async fn ms_start(client_id: String) -> Result<msa::Code, String> {
    tauri::async_runtime::spawn_blocking(move || msa::start(&client_id)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ms_finish(app: tauri::AppHandle, client_id: String, device_code: String, interval: u64) -> Result<String, String> {
    let session = tauri::async_runtime::spawn_blocking(move || msa::finish(&client_id, &device_code, interval)).await.map_err(|e| e.to_string())??;
    let name = session.name.clone();
    *app.state::<msa::State>().lock().map_err(|e| e.to_string())? = Some(session);
    Ok(name)
}

#[tauri::command]
async fn detect_java() -> Vec<java::Java> {
    java::detect()
}

#[derive(Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    platform: &'static str,
    stage: &'static str,
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        name: "SOLUM",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
        stage: "Prototype",
    }
}

#[tauri::command]
fn get_runtime_status() -> &'static str {
    "SOLUM desktop bridge is connected. Minecraft runtime is not configured yet."
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(msa::State::default())
        .invoke_handler(tauri::generate_handler![get_app_info, get_runtime_status, list_instances, create_instance, remove_instance, detect_java, play_instance, ely_login, ely_account, ely_logout, ms_start, ms_finish])
        .run(tauri::generate_context!())
        .expect("error while running SOLUM");
}
