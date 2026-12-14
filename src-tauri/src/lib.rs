#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Linux/WebKitGTK (v0.1.2): su renderizador DMABUF se cuelga con GPUs
    // NVIDIA — pantalla congelada o en negro dentro de la app. Se desactiva
    // antes de crear la ventana y el renderizado pasa a la vía estable.
    #[cfg(target_os = "linux")]
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error al arrancar Mando");
}
