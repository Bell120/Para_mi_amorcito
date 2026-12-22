# Para_mi_amorcito

# 6 meses 🦀

- Textos: `privado/recuerdos.ron`
- Fotos: `privado/fotos/`
- Canción: `privado/cancion.mp3` (también .m4a u .ogg)
- La página se publica desde la carpeta `docs/`

`privado/` no se sube a GitHub. Después de cambiar textos o fotos hay que volver a cifrar:

    CLAVE='la contraseña' node cifrar.mjs

Si cambias el código en `src/`:

    cargo build --release --target wasm32-unknown-unknown
    wasm-bindgen --target web --no-typescript --out-dir docs/pkg target/wasm32-unknown-unknown/release/aniversario.wasm
