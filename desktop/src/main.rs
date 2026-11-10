#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fs2::FileExt;
use pcb_server::{AppState, CredentialPersistence, app, store::ProjectStore};
use std::{
    fs::OpenOptions,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

fn service() -> &'static str {
    if cfg!(debug_assertions) && std::env::var_os("PCB_DESKTOP_TEST_DATA").is_some() {
        "com.pcbarchitect.ai.release-test"
    } else {
        "com.pcbarchitect.ai"
    }
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SavedProvider {
    config: ai_providers::ProviderConfig,
    api_key: String,
}
impl Drop for SavedProvider {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.api_key);
    }
}
struct Credentials;
impl CredentialPersistence for Credentials {
    fn clear(&self) -> Result<(), &'static str> {
        let entry = keyring::Entry::new(service(), "provider")
            .map_err(|_| "Credential store unavailable")?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err("Credential store unavailable"),
        }
    }

    fn save(&self, config: &ai_providers::ProviderConfig, key: &str) -> Result<(), &'static str> {
        let entry = keyring::Entry::new(service(), "provider")
            .map_err(|_| "Credential store unavailable")?;
        let value = zeroize::Zeroizing::new(
            serde_json::to_string(&SavedProvider {
                config: config.clone(),
                api_key: key.into(),
            })
            .map_err(|_| "Cannot encode settings")?,
        );
        entry
            .set_password(&value)
            .map_err(|_| "Credential store unavailable")
    }
}
struct Lifecycle {
    directory: PathBuf,
    _lock: std::fs::File,
    shutdown: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    task: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
}
async fn startup(
    directory: PathBuf,
) -> Result<(AppState, tokio::net::TcpListener, String), Box<dyn std::error::Error>> {
    let file = directory.join("projects.db");
    let database = format!("sqlite://{}", file.to_string_lossy().replace('\\', "/"));
    if file.exists() {
        let backups = directory.join("backups");
        std::fs::create_dir_all(&backups)?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        // SQLite's backup copy includes committed WAL data; never copy a live DB file alone.
        let pool = sqlx::SqlitePool::connect(&database).await?;
        sqlx::query("VACUUM INTO ?")
            .bind(
                backups
                    .join(format!("projects-{stamp}.db"))
                    .to_string_lossy()
                    .as_ref(),
            )
            .execute(&pool)
            .await?;
        pool.close().await;
    }
    let store = ProjectStore::connect(&database).await?;
    let state = AppState::new(store);
    match keyring::Entry::new(service(), "provider").and_then(|entry| entry.get_password()) {
        Ok(value) => {
            let value = zeroize::Zeroizing::new(value);
            let mut saved: SavedProvider = serde_json::from_str(&value)?;
            let key = std::mem::take(&mut saved.api_key);
            state.configure(saved.config.clone(), key).await.map_err(
                |_| "Saved provider settings are invalid; restore access to the credential store",
            )?;
        }
        Err(keyring::Error::NoEntry) => {
            // Preserve explicit development/operator startup configuration when no OS entry exists.
            if let Some(path) = std::env::var_os("PCB_CONFIG") {
                if let Some(config) = pcb_server::config::load(std::path::Path::new(&path))?.ai {
                    state
                        .configure(config, std::env::var("PCB_AI_API_KEY").unwrap_or_default())
                        .await
                        .map_err(|_| "Invalid startup provider configuration")?;
                }
            }
        }
        Err(_) => {
            tracing::warn!(
                "OS credential storage unavailable; manual engineering remains available; unlock it before saving AI settings"
            );
        }
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    Ok((
        state.with_credentials(Arc::new(Credentials)),
        listener,
        token,
    ))
}
fn main() {
    tracing_subscriber::fmt().init();
    let result=tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|application| {
            let result=(|| -> Result<(),Box<dyn std::error::Error>> {
                let directory=if cfg!(debug_assertions) { std::env::var_os("PCB_DESKTOP_TEST_DATA").map(PathBuf::from).unwrap_or(application.path().app_data_dir()?) } else { application.path().app_data_dir()? };
                std::fs::create_dir_all(&directory)?;
                #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&directory,std::fs::Permissions::from_mode(0o700))?; }
                let lock=OpenOptions::new().create(true).truncate(false).read(true).write(true).open(directory.join("desktop.lock"))?;
                lock.try_lock_exclusive().map_err(|_| "PCB Architect AI is already running. Close the other instance first.")?;
                let (state,listener,token)=tauri::async_runtime::block_on(startup(directory.clone()))?;
                let address=format!("http://{}",listener.local_addr()?);
                let (tx,rx)=tokio::sync::oneshot::channel();
                let task=tauri::async_runtime::spawn({let token=token.clone();async move {
                    if axum::serve(listener,pcb_server::release::desktop_api(app(state),token)).with_graceful_shutdown(async {let _=rx.await;}).await.is_err(){tracing::error!("Desktop API stopped unexpectedly");}
                }});
                application.manage(Lifecycle{directory:directory.clone(),_lock:lock,shutdown:Mutex::new(Some(tx)),task:Mutex::new(Some(task))});
                tauri::async_runtime::block_on(async {
                    let client=reqwest::Client::builder().timeout(Duration::from_secs(2)).build()?;
                    for _ in 0..30 {
                        if client.get(format!("{address}/api/health")).bearer_auth(&token).send().await.is_ok_and(|r|r.status().is_success()){return Ok::<(),Box<dyn std::error::Error>>(());}
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                    Err("Local backend did not become ready".into())
                })?;
                let first_run=!directory.join("onboarding-complete").exists();
                let bootstrap=serde_json::json!({"apiBaseUrl":address,"sessionToken":token,"version":env!("CARGO_PKG_VERSION"),"firstRun":first_run});
                let handle=application.handle().clone();
                let new_window_handle=handle.clone();
                let url=if tauri::is_dev(){WebviewUrl::External("http://127.0.0.1:5173".parse()?)}else{WebviewUrl::App("index.html".into())};
                WebviewWindowBuilder::new(application,"main",url)
                    .title("PCB Architect AI").inner_size(1180.0,860.0).min_inner_size(390.0,600.0)
                    .initialization_script(format!("Object.defineProperty(window,'__PCB_DESKTOP__',{{value:Object.freeze({bootstrap}),writable:false}});"))
                    .on_new_window(move |url, _| {
                        if url.scheme() == "https" { let _ = new_window_handle.opener().open_url(url.as_str(), None::<&str>); }
                        tauri::webview::NewWindowResponse::Deny
                    })
                    .on_navigation(move |url| {
                        let local=matches!(url.scheme(),"tauri"|"about"|"blob") || matches!(url.host_str(),Some("tauri.localhost")) || (tauri::is_dev()&&url.host_str()==Some("127.0.0.1")&&url.port()==Some(5173));
                        if !local&&url.scheme()=="https" {let _=handle.opener().open_url(url.as_str(),None::<&str>);}
                        local
                    })
                    .build()?;
                Ok(())
            })();
            if let Err(error)=result {
                // Do not display underlying provider/config/DB contents or any credential.
                tracing::error!("Desktop startup failed");
                let message=if error.to_string().contains("already running"){ "PCB Architect AI is already running. Close the other instance first." }else{"Could not start PCB Architect AI. Unlock your OS credential store and check free disk space and application-data permissions. Your projects have not been deleted. See the User Guide for backup recovery."};
                application.dialog().message(message).title("PCB Architect AI — startup failed").blocking_show();
                return Err("Desktop startup failed".into());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![finish_onboarding, save_export])
        .build(tauri::generate_context!());
    match result {
        Ok(application) => application.run(|handle, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = &event {
                if let Some(window) = handle.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }

            if let tauri::RunEvent::Exit = event {
                if let Some(lifecycle) = handle.try_state::<Lifecycle>() {
                    if let Some(tx) = lifecycle.shutdown.lock().unwrap().take() {
                        let _ = tx.send(());
                    }
                    if let Some(task) = lifecycle.task.lock().unwrap().take() {
                        tauri::async_runtime::block_on(async {
                            let _ = tokio::time::timeout(Duration::from_secs(5), task).await;
                        });
                    }
                }
            }
        }),
        Err(_) => std::process::exit(1),
    }
}
#[tauri::command]
fn finish_onboarding(app: tauri::AppHandle) -> Result<(), String> {
    let path = app.state::<Lifecycle>().directory.clone();
    std::fs::write(path.join("onboarding-complete"), b"1")
        .map_err(|_| "Could not save setup preference".into())
}

/// Only a user-confirmed native Save dialog determines the writable destination.
#[tauri::command]
async fn save_export(app: tauri::AppHandle, name: String, bytes: Vec<u8>) -> Result<bool, String> {
    if bytes.len() > 100 * 1024 * 1024 {
        return Err("Export exceeds desktop transfer limit".into());
    }
    let name = std::path::Path::new(&name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("engineering-export");
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name(name)
        .save_file(move |file| {
            let _ = tx.send(file);
        });
    let Some(file) = rx.await.map_err(|_| "Save dialog unavailable")? else {
        return Ok(false);
    };
    let path = file
        .into_path()
        .map_err(|_| "Choose a local file destination")?;
    std::fs::write(path, bytes)
        .map_err(|_| "Could not write export; check destination permissions and free space")?;
    Ok(true)
}
