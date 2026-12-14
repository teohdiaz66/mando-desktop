#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Linux/WebKitGTK (v0.1.2): su renderizador DMABUF se cuelga con GPUs
    // NVIDIA — pantalla congelada o en negro dentro de la app. Se desactiva
    // antes de crear la ventana y el renderizado pasa a la vía estable.
    #[cfg(target_os = "linux")]
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    tauri::Builder::default()
        // v0.1.3: abrir enlaces externos (el instalador nuevo) en el navegador
        // del sistema, para el aviso de actualización dentro de la app.
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error al arrancar Mando");
}
