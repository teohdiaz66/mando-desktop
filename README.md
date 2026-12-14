# Mando — App de escritorio

Ventana nativa (Tauri v2) que carga la web oficial de Mando:
**https://usomando.vercel.app/**

No es una copia de la app: es la misma web dentro de su propia ventana,
con su icono (M naranja neón sobre negro), su nombre y sus instaladores.
Todo lo que se actualice en la web se ve en la app de escritorio sin
recompilar nada.

Genera instaladores para:

- **Windows**: `.msi` y `.exe` (NSIS)
- **Linux**: `.deb` y `.AppImage`

## Cómo sacar los instaladores (pasos para Teo)

No hace falta compilar nada en tu PC: lo compila GitHub solo.

1. **Crea un repo nuevo en GitHub** (p. ej. `mando-desktop`), sin README
   ni nada marcado, y déjalo vacío.
2. **Sube esta carpeta entera** al repo. Desde la web de GitHub:
   «uploading an existing file» y arrastra todos los archivos y carpetas
   (incluidos `src-tauri/` y `.github/`), o por terminal si lo prefieres:
   `git init && git add . && git commit -m "Mando desktop" && git remote add origin <URL del repo> && git push -u origin main`
3. **Crea un tag de versión** para disparar la compilación:
   en el repo, ve a **Releases → Draft a new release → Choose a tag**,
   escribe `v0.1.0` y créalo (o por terminal: `git tag v0.1.0 && git push --tags`).
4. Ve a la pestaña **Actions** del repo: verás el trabajo
   «Build Mando Desktop» corriendo en Windows y en Linux.
5. Cuando acabe, en **Releases** quedará publicada (no en borrador)
   la release «Mando v0.1.0» con los instaladores adjuntos:
   `.msi`, `.exe`, `.deb` y `.AppImage`. Descarga el de tu sistema.
6. Instala y listo: se abre Mando en su ventana, con la M en el escritorio.

Para una versión nueva, repite solo el paso 3 con otro tag (`v0.1.1`, …).

> Aviso honesto: los instaladores **no van firmados**. Windows puede
> mostrar «Windows protegió su PC» (pulsa «Más información → Ejecutar de
> todas formas») y macOS ni se incluye de momento. Firmar cuesta dinero
> al año; se decide cuando haya usuarios de pago.

## Desarrollo local (opcional)

Requiere Node 20 y Rust instalados:

```bash
npm install
npm run dev     # abre la ventana en modo desarrollo
npm run build   # compila el instalador de tu sistema en local
```

## Estructura

- `src-tauri/tauri.conf.json` — nombre, ventana (carga la URL oficial),
  identificador `es.mandoapp.desktop` y configuración de instaladores.
- `src-tauri/icons/` — iconos generados desde `icon-source.svg`
  (la M naranja neón sobre negro) con `npx tauri icon`. El workflow
  los regenera solo en cada compilación, así que no hace falta que
  los binarios estén en el repo.
- `src-tauri/capabilities/default.json` — permisos mínimos: la web remota
  no recibe acceso a APIs nativas del sistema.
- `.github/workflows/build.yml` — compilación automática al crear un tag.
- `src/index.html` — pantalla de carga local (solo se ve si la web tarda).

## Seguridad

- La ventana solo carga `https://usomando.vercel.app/`.
- Sin claves ni secretos en el repo: la app usa la misma sesión web
  de Mando (Supabase) que ya usa el navegador.
