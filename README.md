# Para_mi_amorcito

# 6 meses 🦀

- Textos: `privado/recuerdos.ron`
- Fotos: `privado/fotos/`
- Canción: el archivo que esté en `musica/` (.mp3, .m4a, .mp4 u .ogg)
- La página se publica desde la carpeta `docs/`

`privado/` y `musica/` no se suben a GitHub. Después de cambiar textos o fotos hay que volver a cifrar:

    CLAVE='la contraseña' node cifrar.mjs

Si cambias el código en `src/`:

    cargo build --release --target wasm32-unknown-unknown
    wasm-bindgen --target web --no-typescript --out-dir docs/pkg target/wasm32-unknown-unknown/release/aniversario.wasm

Al cambiar archivos de `docs/`, sube el número `?v=` en `docs/index.html` y `docs/candado.js` para que los celulares no usen la versión guardada.
