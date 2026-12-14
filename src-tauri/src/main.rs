// Evita que aparezca una ventana de consola en Windows en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mando_desktop_lib::run()
}
