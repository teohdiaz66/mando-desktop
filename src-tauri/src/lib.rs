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
        // v0.1.4: la ventana se crea en código (antes iba en tauri.conf.json)
        // para inyectar en la página el atajo F11 de pantalla completa: la
        // web es remota y no trae ese atajo. Con F11 se entra y se sale.
        .setup(|app| {
            let url: tauri::Url = "https://usomando.vercel.app/?shell=0.1.4"
                .parse()
                .expect("URL de Mando válida");
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                .title("Mando")
                .inner_size(1280.0, 860.0)
                .min_inner_size(380.0, 560.0)
                .center()
                .resizable(true)
                .initialization_script(F11_SCRIPT)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar Mando");
}

// F11 alterna la pantalla completa del contenido (API Fullscreen del
// propio motor web: funciona igual en WebView2 y en WebKitGTK).
const F11_SCRIPT: &str = r#"
document.addEventListener('keydown', (e) => {
  if (e.key !== 'F11') return;
  e.preventDefault();
  if (document.fullscreenElement) { document.exitFullscreen().catch(() => {}); }
  else { document.documentElement.requestFullscreen().catch(() => {}); }
}, true);
"#;
