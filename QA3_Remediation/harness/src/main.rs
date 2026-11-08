//! QA3 harness entry point.
//! Usage: qa3-harness <out_dir> <db_dir> [scenario,...]
//! Every scenario uses its own disposable file-backed SQLite database under <db_dir>.
mod flow;
mod infra;
mod scen_m2;
mod scen_m456;
mod scen_m789;
mod scoped_dependencies;

use infra::*;
use serde_json::json;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::PathBuf::from(&args[1]);
    let dbdir = std::path::PathBuf::from(&args[2]);
    let only: Vec<String> = args.get(3).map(|s| s.split(',').map(str::to_owned).collect()).unwrap_or_default();
    std::fs::create_dir_all(&out).unwrap();
    std::fs::create_dir_all(&dbdir).unwrap();
    let want = |n: &str| only.is_empty() || only.iter().any(|o| o == n);
    let rec = Recorder::new();
    if only.iter().any(|x|x=="scoped_dependencies") { scoped_dependencies::run(&out,rec).await;return; }

    let db = |n: &str| { let p = dbdir.join(format!("{n}.db")); let _ = std::fs::remove_file(&p); format!("sqlite://{}?mode=rwc", p.display()) };
    macro_rules! run { ($name:literal, |$env:ident, $url:ident| $body:expr) => {
        if want($name) {
            let $url = db($name);
            let $env = Env::open(&$url, rec.clone()).await;
            let r = tokio::spawn(async move { $body.await; }).await;
            if let Err(e) = r { rec.rec(&format!("QA3-HARNESS-{}", $name), "Harness", 0, "", &format!("Scenario {} aborted", $name), "", "scenario completes", json!({"panic": e.to_string()}), "BLOCKED", std::time::Instant::now(), "Harness/contract error; results recorded before the abort remain valid."); }
            write(&out, &rec);
        }
    }}
    run!("def012", |env, url| async move { let _ = &url; scen_m2::def012(&env).await });
    run!("def013", |env, url| async move { scen_m2::def013(&env, &url).await });
    run!("mocked_ai", |env, url| async move { let _ = &url; scen_m2::mocked_ai(&env).await });
    run!("def005", |env, url| async move { let _ = &url; scen_m456::def005(&env).await });
    run!("def002", |env, url| async move { let _ = &url; scen_m456::def002(&env).await });
    run!("def001", |env, url| async move { scen_m456::def001(&env, &url).await });
    run!("def001b", |env, url| async move { let _ = &url; scen_m456::def001_double(&env).await });
    run!("def010", |env, url| async move { let _ = &url; scen_m456::def010(&env).await });
    run!("def011", |env, url| async move { let _ = &url; scen_m456::def011(&env).await });
    run!("def006", |env, url| async move { let _ = &url; scen_m789::def006(&env).await });
    run!("main", |env, url| async move { scen_m789::main_workflow(&env, &url).await });
    run!("def009", |env, url| async move { let _ = &url; scen_m789::def009(&env).await });
    if let Ok(dbpath) = std::env::var("QA3_DEF007_DB") {
        if want("def007prep") || only.iter().any(|o| o == "def007prep") {
            let env = Env::open(&format!("sqlite://{dbpath}"), rec.clone()).await;
            let p = std::env::var("QA3_DEF007_PROJECT").unwrap();
            scen_m789::def007_prep(&env, &p).await;
        }
    }
    write(&out, &rec);
}
fn write(out: &std::path::Path, rec: &Recorder) {
    std::fs::write(out.join("harness_results.json"), serde_json::to_string_pretty(&*rec.results.lock().unwrap()).unwrap()).unwrap();
    std::fs::write(out.join("harness_requests.json"), serde_json::to_string_pretty(&*rec.requests.lock().unwrap()).unwrap()).unwrap();
}
