mod corazon;
mod juego;

use serde::Deserialize;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Document, Element, Window};

/// Todo lo editable vive en docs/recuerdos.ron
#[derive(Deserialize)]
struct Historia {
    el: String,
    yo: String,
    warnings: Vec<String>,
    meses: Vec<Mes>,
    #[serde(default = "frase_final")]
    frase_final: String,
    carta: Vec<String>,
    /// Línea grande al final de la carta
    te_amo: String,
    firma: Vec<String>,
}

fn frase_final() -> String { "En cualquier idioma, siempre eres tú.".into() }

#[derive(Deserialize, Clone)]
pub struct Mes {
    pub titulo: String,
    pub fecha: String,
    pub foto: String,
    pub texto: String,
}

pub fn window() -> Window { web_sys::window().expect("sin window") }
pub fn document() -> Document { window().document().expect("sin document") }

/// Crea un elemento; el texto se inserta como texto, nunca como HTML.
pub fn crear(padre: &Element, tag: &str, clase: &str, texto: &str) -> Element {
    let e = document().create_element(tag).unwrap();
    e.set_class_name(clase);
    e.set_text_content(Some(texto));
    padre.append_child(&e).unwrap();
    e
}

pub fn al_tocar(e: &Element, evento: &str, f: impl FnMut() + 'static) {
    let c = Closure::<dyn FnMut()>::new(f);
    e.add_event_listener_with_callback(evento, c.as_ref().unchecked_ref()).unwrap();
    c.forget();
}

pub fn despues(ms: i32, f: impl FnOnce() + 'static) {
    let c = Closure::once_into_js(f);
    window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(c.unchecked_ref(), ms)
        .unwrap();
}

fn pantalla() -> Element {
    let app = document().get_element_by_id("app").unwrap();
    app.set_inner_html("");
    document().document_element().unwrap().set_class_name("");
    document().body().unwrap().set_scroll_top(0); // la página se desplaza dentro de body
    app
}

/// Fondo negro para el corazón y la carta
fn noche_roja() { document().document_element().unwrap().set_class_name("roja"); }

async fn cargar() -> Result<Historia, String> {
    let r = JsFuture::from(window().fetch_with_str("recuerdos.ron"))
        .await
        .map_err(|_| "no pude descargar recuerdos.ron".to_string())?;
    let r: web_sys::Response = r.unchecked_into();
    let t = JsFuture::from(r.text().map_err(|_| "respuesta vacía")?)
        .await
        .map_err(|_| "respuesta vacía")?;
    ron::from_str(&t.as_string().unwrap_or_default()).map_err(|e| format!("recuerdos.ron: {e}"))
}

#[wasm_bindgen(start)]
pub fn main() {
    spawn_local(async {
        match cargar().await {
            Ok(h) => {
                let h = Rc::new(h);
                // ?acto=2 a ?acto=5 sirven para revisar sin ver todo desde el inicio
                match window().location().search().unwrap_or_default().as_str() {
                    "?acto=2" => juego::iniciar(h),
                    "?acto=3" => linea(h),
                    "?acto=4" => corazon::iniciar(h),
                    "?acto=5" => carta(h),
                    _ => compilar(h),
                }
            }
            Err(e) => {
                crear(&pantalla(), "pre", "error", &format!("error[E0601]: {e}"));
            }
        }
    });
}

/// Acto 1: la compilación
fn compilar(h: Rc<Historia>) {
    let app = pantalla();
    let term = crear(&app, "div", "terminal", "");
    let mut lineas: Vec<(&str, String)> = vec![
        ("cmd", "$ cargo run --release".into()),
        ("ok", format!("   Compiling {} v0.6.0", h.el.to_lowercase())),
        ("ok", format!("   Compiling {} v0.6.0", h.yo.to_lowercase())),
        ("ok", "   Compiling primera_cita v1.0.0".into()),
        ("ok", "   Compiling mariposas_en_la_panza v6.0.0".into()),
    ];
    lineas.extend(h.warnings.iter().map(|w| ("warn", format!("warning: {w}"))));
    lineas.push(("ok", "    Finished `amor` profile [para siempre] in 6 meses".into()));
    let n = lineas.len() as i32;
    for (i, (clase, texto)) in lineas.into_iter().enumerate() {
        let term = term.clone();
        despues(500 + 700 * i as i32, move || {
            crear(&term, "div", clase, &texto).scroll_into_view_with_bool(false);
        });
    }
    despues(700 + 700 * n, move || {
        let b = crear(&app, "button", "boton", "▶ Ejecutar");
        al_tocar(&b, "click", move || juego::iniciar(h.clone()));
        b.scroll_into_view_with_bool(false);
    });
}

fn dias_juntos() -> i64 {
    let inicio = js_sys::Date::new_with_year_month_day(2026, 5, 22); // mes 5 = junio
    ((js_sys::Date::now() - inicio.get_time()) / 86_400_000.0).floor() as i64
}

fn dibujo(padre: &Element) {
    let d = crear(padre, "img", "dibujo", "");
    d.set_attribute("src", "dibujo.svg").unwrap();
    d.set_attribute("alt", "un principito y su rosa en un planeta").unwrap();
}

/// Acto 3: la línea del tiempo
fn linea(h: Rc<Historia>) {
    let app = pantalla();
    dibujo(&app);
    corazon::precargar(&app);
    crear(&app, "h1", "", &format!("impl Amor for ({}, {})", h.el, h.yo));
    crear(&app, "p", "comentario", &format!("// {} días juntos desde el 22/06/2026", dias_juntos()));
    for (i, m) in h.meses.iter().enumerate() {
        let c = crear(&app, "section", "tarjeta", "");
        crear(&c, "div", "codigo", &format!("let mes_{} = Recuerdo {{", i + 1));
        crear(&c, "h2", "", &m.titulo);
        crear(&c, "p", "comentario", &format!("// {}", m.fecha));
        let marco = crear(&c, "div", "marco", "");
        crear(&marco, "span", "", &format!("fotos/{}", m.foto));
        let img = crear(&marco, "img", "", "");
        img.set_attribute("src", &format!("fotos/{}", m.foto)).unwrap();
        img.set_attribute("alt", &m.titulo).unwrap();
        let rota = img.clone();
        al_tocar(&img, "error", move || rota.remove());
        crear(&c, "p", "", &m.texto);
        crear(&c, "div", "codigo", "};");
    }
    let b = crear(&app, "button", "boton", "▶ Ejecutar te_amo()");
    al_tocar(&b, "click", move || corazon::iniciar(h.clone()));
}

/// Acto 5: la última carta
fn carta(h: Rc<Historia>) {
    let app = pantalla();
    noche_roja();
    corazon::fondo(&app);
    let carta = crear(&app, "section", "carta", "");
    let late = crear(&carta, "div", "late", "");
    late.set_inner_html(&format!("<svg viewBox='-50 -40 100 94' aria-hidden='true'><path pathLength='1' d='{}'/></svg>", corazon::trazo()));
    // cada palabra se enciende después de la anterior; si la carta es larga, van más rápido
    let palabras: usize = h.carta.iter().map(|p| p.split_whitespace().count()).sum();
    let paso = (16_000 / palabras.max(1)).min(130);
    let mut espera = 1800;
    for parrafo in &h.carta {
        let p = crear(&carta, "p", "", "");
        for palabra in parrafo.split_whitespace() {
            let s = crear(&p, "span", "", palabra);
            despues(espera as i32, move || s.set_class_name("si"));
            p.append_with_str_1(" ").unwrap();
            espera += paso;
        }
        espera += 450;
    }
    for (clase, texto) in std::iter::once(("grande", &h.te_amo)).chain(h.firma.iter().map(|f| ("firma", f))) {
        let p = crear(&carta, "p", clase, texto);
        despues(espera as i32, move || p.set_class_name(&format!("{clase} si")));
        espera += 900;
    }
    let fin = crear(&app, "button", "boton rojo", "loop { amarte(); }");
    fin.set_attribute("style", &format!("animation-delay:0s,{}ms", espera + 600)).unwrap();
    let zona = app.clone();
    let veces = Cell::new(0u32);
    al_tocar(&fin, "click", move || {
        veces.set(veces.get() + 1);
        for k in 0..14u32 {
            let s = crear(&zona, "span", "corazon", ["❤️", "🌹", "⭐", "🦊"][(k % 4) as usize]);
            let x = (k * 37 + veces.get() * 13) % 95;
            s.set_attribute("style", &format!("left:{x}vw;animation-delay:{}ms", k * 90)).unwrap();
            despues(3800, move || s.remove());
        }
    });
}
