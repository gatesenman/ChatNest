mod updatecheck;
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    chatnest_lib::publish::prepare_env();
    chatnest_lib::publish::apply_aumid();
    chatnest_lib::diag::init();
    chatnest_lib::diag::line(&format!("args {}", std::env::args().collect::<Vec<_>>().join(" ")));
    chatnest_lib::run();
    chatnest_lib::diag::line("main return");
}
