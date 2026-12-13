//! The 5th Echelon launcher in Slint: the Tauri launcher's design with the project's own brand,
//! in one native window (ui.rs), on the `launcher` crate's logic (core.rs).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod beta_watch;
mod chat;
mod commands;
mod core;
mod docs_shots;
mod feedback;
mod host;
mod intel;
mod locale;
mod blacklistfix;
mod pages;
mod settings;
mod shell;
mod shots;
mod support;
mod tauri;
#[cfg(target_os = "windows")]
mod tray;
mod ui;
mod update;
mod whats_new;

fn main() {
    // Every screen in both looks at several sizes, on made-up data (build.sh slint-shots).
    let args: Vec<String> = std::env::args().collect();
    // The README's and the wiki's screenshots, on made-up data (build.sh slint-docs).
    if let Some(at) = args.iter().position(|a| a == "--shots-docs") {
        let dir = args.get(at + 1).map_or_else(|| "docs-shots".into(), std::path::PathBuf::from);
        if let Err(e) = docs_shots::run(dir) {
            eprintln!("shots: {e}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--shots") {
        let dir = args.get(at + 1).map_or_else(|| "shots".into(), std::path::PathBuf::from);
        if let Err(e) = shots::run(dir) {
            eprintln!("shots: {e}");
            std::process::exit(1);
        }
        return;
    }
    // Already running in the tray: that launcher shows its window, and this start ends (before
    // its log: starting one rotates the running launcher's).
    #[cfg(target_os = "windows")]
    if !launcher::autostart::started_in_tray() && tray::hand_over_to_running() {
        return;
    }
    launcher::logging::init();
    tracing::info!("5th Echelon launcher (Slint) {}", env!("FE_RELEASE"));
    // Preserve the upstream automatic fallback and manual override. On Windows,
    // use a narrowly scoped software-rendering policy for legacy Intel adapters.
    #[cfg(target_os = "windows")]
    blacklistfix::configure_launcher_renderer();
    #[cfg(not(target_os = "windows"))]
    if std::env::var("FE_RENDERER").as_deref() == Ok("software") && std::env::var_os("SLINT_BACKEND").is_none() {
        std::env::set_var("SLINT_BACKEND", "winit-software");
    }
    #[cfg(feature = "external-client")]
    if let Err(e) = launcher::dll_utils::prepare_external_client() {
        tracing::error!("Official external client unavailable: {e}");
        launcher::logging::show_msgbox(
            &format!("The official 5th Echelon 0.5.8 client could not be verified or downloaded.\nRestart the launcher with an internet connection to retry.\n\n{e}\n\nНе вдалося отримати або перевірити офіційний клієнт. Перезапустіть лаунчер із підключенням до Інтернету."),
            "BlacklistFix",
        );
    }
    if let Err(e) = ui::run() {
        tracing::error!("the launcher's window failed: {e}");
        launcher::logging::show_msgbox(
            &format!("The launcher couldn't open its window: {e}\n\nIf this is a virtual machine, turn on its 3D acceleration, or install its graphics driver."),
            "5th Echelon",
        );
        std::process::exit(1);
    }
}
