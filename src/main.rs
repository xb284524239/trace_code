#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use slint::ComponentHandle;
use std::env;
use trace_code::{slint_gen_code::Application, util};

fn main() {
    let app = Application::new().unwrap();
    app.set_app_title(format!("清风追溯码 v{} - Developed by Paul Xu", env!("CARGO_PKG_VERSION")).into());
    let app_weak = app.as_weak();
    app.on_generate_code(move || util::generate_code(app_weak.clone()));

    let app_weak = app.as_weak();
    app.on_verify_code(move || util::verify_code(app_weak.clone()));

    app.run().unwrap();
}
