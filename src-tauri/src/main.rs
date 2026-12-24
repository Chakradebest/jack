// In the finished app, don't open a black console window as well.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    jack_lib::run()
}
