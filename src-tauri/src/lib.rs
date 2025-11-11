// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use sysinfo::{Process, ProcessStatus, System};
use serde::{Serialize, Deserialize};

#[cfg(target_os = "macos")]
const APPLICATION_DIRS: &[&str] = &["/Applications", "/Users/*/Applications"];
#[cfg(target_os = "windows")]
const APPLICATION_DIRS: &[&str] = &["C:\\Program Files", "C:\\Program Files (x86)"];
#[cfg(target_os = "linux")]
const APPLICATION_DIRS: &[&str] = &["/usr/bin", "/usr/local/bin", "/opt"];

fn is_valid(process: &Process) -> bool {
    return true;
    let helper_keywords = vec!["helper", "daemon", "agent", "."];

    if let Some(exe_path) = process.exe() {
        if let Some(exe_str) = exe_path.to_str() {
            let is_in_app_dir = APPLICATION_DIRS.iter().any(|dir| exe_str.starts_with(dir));

            let is_helper = helper_keywords.iter().any(|keyword| process.name().to_string_lossy().to_ascii_lowercase().contains(keyword));

            return process.status() == ProcessStatus::Run && is_in_app_dir && !is_helper;
        }
        
    }
    false
}

fn format_running_time(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    format!("{:02} Days : {:02} Hours : {:02} Minutes : {:02} Seconds", days, hours, minutes, seconds)
}

#[derive(Serialize, Deserialize, Debug)]
struct AppInfo {
    id: String,
    name: String,
    running_time_formatted: String,
    memory_in_bytes: u64
}

#[tauri::command]
fn list_process() -> Vec<AppInfo> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let mut processes = sys.processes().iter().filter(|(_, process)| is_valid(process)).map(|(id, process)| AppInfo {
        id: id.to_string(),
        name: process.name().to_string_lossy().into_owned(),
        running_time_formatted: format_running_time(process.run_time()),
        memory_in_bytes: process.memory()
    }).collect::<Vec<AppInfo>>();

    processes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    processes
}

#[tauri::command]
fn max_memory_process() -> Option<AppInfo> {
    let mut sys = System::new_all();
    sys.refresh_all();

    sys.processes().iter().filter(|(_, process)| is_valid(process)).max_by_key(|(_, process)| process.memory()).map(|(id, process)| AppInfo {
        id: id.to_string(),
        name: process.name().to_string_lossy().into_owned(),
        running_time_formatted: format_running_time(process.run_time()),
        memory_in_bytes: process.memory()
    })
}

#[tauri::command]
fn max_running_process() -> Option<AppInfo> {
    let mut sys = System::new_all();
    sys.refresh_all();

    sys.processes().iter().filter(|(_, process)| is_valid(process)).max_by_key(|(_, process)| process.run_time()).map(|(id, process)| AppInfo {
        id: id.to_string(),
        name: process.name().to_string_lossy().into_owned(),
        running_time_formatted: format_running_time(process.run_time()),
        memory_in_bytes: process.memory()
    })
}



#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_process, max_memory_process, max_running_process])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
