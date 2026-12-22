//! Acto 4: "te amo" en muchos idiomas cae como lluvia y va formando un corazón.
use crate::{al_tocar, carta, crear, despues, document, pantalla, window, Historia};
use std::{cell::RefCell, f64::consts::PI, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d as Ctx, Element, HtmlCanvasElement};

const IDIOMAS: &[&str] = &[
    // Europa
    "Te amo", "I love you", "Je t'aime", "Ti amo", "Eu te amo", "Ich liebe dich", "Ik hou van je",
    "Jag älskar dig", "Jeg elsker deg", "Jeg elsker dig", "Minä rakastan sinua", "Ég elska þig",
    "Eg elski teg", "Ma armastan sind", "Es tevi mīlu", "Aš tave myliu", "Kocham cię", "Miluji tě",
    "Ľúbim ťa", "Szeretlek", "Te iubesc", "Обичам те", "Я тебя люблю", "Я тебе кохаю", "Я цябе кахаю",
    "Волим те", "Volim te", "Ljubim te", "Те сакам", "Të dua", "Σ' αγαπώ", "T'estimo", "Ámote",
    "Maite zaitut", "Quiérote", "T'aimi", "Da garout a ran", "Dw i'n dy garu di", "Gráim thú",
    "Tha gaol agam ort", "Ech hunn dech gär", "Ik hâld fan dy", "Inħobbok", "Ti tengu caru",
    "T'istimo", "Ti vogghiu beni", "Te voglio bene", "Amo te", "Mi amas vin", "איך האָב דיך ליב",
    // Asia
    "Seni seviyorum", "Mən səni sevirəm", "Мен сені сүйемін", "Мен сени сүйөм", "Men seni sevaman",
    "Мин сине яратам", "Би чамд хайртай", "Ես քեզ սիրում եմ", "მიყვარხარ", "أحبك", "אני אוהבת אותך",
    "دوستت دارم", "Ez ji te hez dikim", "मैं तुमसे प्यार करती हूँ", "میں تم سے پیار کرتی ہوں",
    "ਮੈਂ ਤੈਨੂੰ ਪਿਆਰ ਕਰਦੀ ਹਾਂ", "আমি তোমাকে ভালোবাসি", "હું તને પ્રેમ કરું છું",
    "माझं तुझ्यावर प्रेम आहे", "म तिमीलाई माया गर्छु", "நான் உன்னை காதலிக்கிறேன்",
    "నేను నిన్ను ప్రేమిస్తున్నాను", "ನಾನು ನಿನ್ನನ್ನು ಪ್ರೀತಿಸುತ್ತೇನೆ", "ഞാൻ നിന്നെ സ്നേഹിക്കുന്നു",
    "මම ඔයාට ආදරෙයි", "愛してる", "我爱你", "我愛你", "사랑해", "Em yêu anh", "ฉันรักเธอ", "ຂ້ອຍຮັກເຈົ້າ",
    "ខ្ញុំស្រឡាញ់អ្នក", "ချစ်တယ်", "Aku cinta kamu", "Saya cintakan awak", "Aku tresna kowe",
    "Mahal kita", "Gihigugma ko ikaw", "Ay-ayaten ka",
    // África
    "Nakupenda", "Ngiyakuthanda", "Ndiyakuthanda", "Ndinokuda", "Ke a go rata", "Mo nífẹ̀ẹ́ rẹ",
    "A hụrụ m gị n'anya", "Ina son ka", "እወድሃለሁ", "Waan ku jeclahay", "Sin jaalladha",
    "Ndagukunda", "Nalingi yo", "Me dɔ wo", "Ek het jou lief", "Tiako ianao",
    // América y Pacífico
    "Nimitztlazohtla", "In yaakumech", "Nadxiie' lii", "Kuyayki", "Munakuyki", "Rohayhu", "Munsmawa",
    "Mwen renmen ou", "Ayóó áníínishní", "Aloha wau iā ʻoe", "Aroha ana au ki a koe",
    "Ou te alofa ia te oe", "Ua here vau ia ʻoe",
    // y su idioma favorito
    "te_amo!();", "impl Amor",
];

const ALTO: f64 = 1.18; // alto del renglón respecto a la letra
const ORILLA: f64 = 9.0;
const FORMADO: f64 = 8.5; // segundos hasta que el corazón está completo

struct Palabra { dibujo: HtmlCanvasElement, ancho: f64, x: f64, y: f64, z: f64, sale: f64 }

fn azar() -> f64 { js_sys::Math::random() }

/// Contorno del corazón (y crece hacia abajo): de -0.87 en los lóbulos a 1.21 en la punta
fn contorno() -> Vec<(f64, f64)> {
    (0..90).map(|i| {
        let a = i as f64 / 90.0 * 2.0 * PI;
        let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
        (16.0 * a.sin().powi(3) / 14.0, -y / 14.0)
    }).collect()
}

fn dentro(borde: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut si = false;
    for (i, a) in borde.iter().enumerate() {
        let b = borde[(i + 1) % borde.len()];
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { si = !si; }
    }
    si
}

/// Volumen: 0 en la orilla y máximo al centro, para que la silueta no se deforme al girar
fn volumen(borde: &[(f64, f64)], x: f64, y: f64) -> f64 {
    let (mut cerca, mut lejos) = (0.0, 1.0);
    for _ in 0..12 {
        let k = (cerca + lejos) / 2.0;
        if k > 0.0 && dentro(borde, x / k, y / k) { lejos = k } else { cerca = k }
    }
    (1.0 - lejos * lejos).max(0.0).sqrt()
}

/// Dibuja la palabra una sola vez, con su brillo, para que la animación sea ligera en el celular
fn brillante(texto: &str, ancho: f64, letra: f64, color: &str, escala: f64) -> HtmlCanvasElement {
    let l: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
    l.set_width(((ancho + ORILLA * 2.0) * escala).ceil() as u32);
    l.set_height(((letra * ALTO + ORILLA * 2.0) * escala).ceil() as u32);
    let c: Ctx = l.get_context("2d").unwrap().unwrap().unchecked_into();
    c.scale(escala, escala).unwrap();
    c.set_font(&fuente(letra));
    c.set_text_baseline("middle");
    c.set_fill_style_str(color);
    c.set_shadow_color(color);
    for brillo in [8.0, 3.0] {
        c.set_shadow_blur(brillo * escala);
        c.fill_text(texto, ORILLA, ORILLA + letra * ALTO / 2.0).unwrap();
    }
    l
}

fn fuente(letra: f64) -> String { format!("600 {letra}px ui-monospace, Menlo, Consolas, monospace") }

/// Hace que el navegador vaya cargando las letras de todos los idiomas mientras se ven las fotos
pub(crate) fn precargar(padre: &Element) {
    crear(padre, "div", "precarga", &IDIOMAS.join(" ")).set_attribute("aria-hidden", "true").unwrap();
}

/// Si el celular no tiene letras para un idioma, todas salen como el mismo cuadrito: esa se omite
fn se_ve(texto: &str) -> bool {
    let mut letras = texto.chars().filter(|l| *l as u32 > 0x24F && l.is_alphabetic());
    let Some(a) = letras.next() else { return true };
    let Some(b) = letras.find(|l| *l != a) else { return true };
    let foto = |l: char| {
        let hoja: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
        hoja.set_width(28);
        hoja.set_height(28);
        let c: Ctx = hoja.get_context("2d").unwrap().unwrap().unchecked_into();
        c.set_font(&fuente(11.0));
        c.fill_text(&l.to_string(), 8.0, 18.0).unwrap();
        hoja.to_data_url().unwrap()
    };
    foto(a) != foto(b)
}

/// Acomoda las palabras renglón por renglón dentro del corazón
fn acomodar(medir: &Ctx, r: f64, letra: f64, frente: bool, escala: f64) -> Vec<Palabra> {
    let mut mazo: Vec<(&str, f64)> = IDIOMAS.iter().filter(|t| se_ve(t)).map(|t| (*t, medir.measure_text(t).unwrap().width())).collect();
    for i in (1..mazo.len()).rev() {
        mazo.swap(i, (azar() * (i + 1) as f64) as usize);
    }
    let borde = contorno();
    let renglon = letra * ALTO;
    let mut palabras = vec![];
    let mut y = -0.84 * r + if frente { 0.0 } else { renglon / 2.0 };
    while y < 1.21 * r {
        // tramos del renglón que caen dentro del corazón (arriba son dos, uno por lóbulo)
        let mut tramos: Vec<(f64, f64)> = vec![];
        let mut x = -1.2 * r;
        let mut inicio = None;
        while x <= 1.2 * r {
            match (dentro(&borde, x / r, y / r), inicio) {
                (true, None) => inicio = Some(x),
                (false, Some(i)) => { tramos.push((i, x)); inicio = None; }
                _ => {}
            }
            x += 1.0;
        }
        for (a, b) in tramos {
            let mut fila: Vec<(&str, f64)> = vec![];
            let mut libre = b - a;
            while let Some(i) = mazo.iter().position(|p| p.1 <= libre) {
                let p = mazo.remove(i);
                libre -= p.1 + 6.0;
                fila.push(p);
                mazo.push(p); // vuelve al final: se repite hasta que pasaron las demás
            }
            let sobra = b - a - fila.iter().map(|p| p.1).sum::<f64>();
            let hueco = if fila.len() > 1 { sobra / (fila.len() - 1) as f64 } else { 0.0 };
            let mut px = if fila.len() == 1 { a + sobra / 2.0 } else { a };
            for (texto, ancho) in fila {
                let alto = (y / r + 0.87) / 2.08; // 0 arriba, 1 en la punta
                let color = if alto < 0.35 { "#ff4a3d" } else if alto < 0.7 { "#ff2442" } else { "#ff4672" };
                let cx = px + ancho / 2.0;
                let fondo = 0.5 * r * volumen(&borde, cx / r, y / r);
                palabras.push(Palabra {
                    dibujo: brillante(texto, ancho, letra, color, escala),
                    ancho, x: cx, y,
                    z: if frente { fondo } else { -fondo },
                    sale: 0.3 + (1.0 - alto) * 5.0 + azar() * 1.6, // se llena desde la punta
                });
                px += ancho + hueco;
            }
        }
        y += renglon;
    }
    palabras
}

struct Hoja { canvas: HtmlCanvasElement, c: Ctx, w: f64, alto: f64, escala: f64 }

fn medida(v: Result<JsValue, JsValue>) -> f64 { v.ok().and_then(|v| v.as_f64()).unwrap_or(360.0) }

fn ancho_ventana() -> f64 { medida(window().inner_width()) }

fn alto_visible() -> f64 { medida(window().inner_height()) }

/// Prepara un lienzo del tamaño de la pantalla
fn hoja(lienzo: Element) -> Hoja {
    let canvas: HtmlCanvasElement = lienzo.unchecked_into();
    // el alto sale del CSS (100lvh): no cambia cuando el celular esconde la barra del navegador
    let (w, alto) = (ancho_ventana(), canvas.client_height().max(1) as f64);
    let escala = window().device_pixel_ratio().clamp(1.0, 2.0);
    canvas.set_width((w * escala) as u32);
    canvas.set_height((alto * escala) as u32);
    let c: Ctx = canvas.get_context("2d").unwrap().unwrap().unchecked_into();
    c.scale(escala, escala).unwrap();
    Hoja { canvas, c, w, alto, escala }
}

/// Contorno del corazón como trazo SVG, para el corazón que late en la carta
pub(crate) fn trazo() -> String {
    let puntos: Vec<String> = contorno().iter().map(|(x, y)| format!("{:.1} {:.1}", x * 40.0, y * 40.0)).collect();
    format!("M{}Z", puntos.join("L"))
}

/// Fondo de la carta: la misma lluvia de "te amo", más tenue y lenta
pub(crate) fn fondo(padre: &Element) {
    let lienzo = crear(padre, "canvas", "fondo", "");
    lienzo.set_attribute("aria-hidden", "true").unwrap();
    let Hoja { canvas, c, w, alto, escala } = hoja(lienzo);
    let letra = (w / 70.0).clamp(12.0, 16.0);
    c.set_font(&fuente(letra));
    let visibles: Vec<&str> = IDIOMAS.iter().copied().filter(|t| se_ve(t)).collect();
    let gotas: Vec<(HtmlCanvasElement, f64, [f64; 4])> = (0..(w / 14.0).clamp(26.0, 70.0) as usize)
        .map(|_| {
            let texto = visibles[(azar() * visibles.len() as f64) as usize];
            let ancho = c.measure_text(texto).unwrap().width();
            let color = ["#ff4a3d", "#ff2442", "#ff4672"][(azar() * 3.0) as usize];
            (brillante(texto, ancho, letra, color, escala), ancho, [azar(), azar(), 25.0 + azar() * 60.0, 0.10 + azar() * 0.22])
        })
        .collect();
    let cuadro: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let otro = cuadro.clone();
    *cuadro.borrow_mut() = Some(Closure::new(move |ahora: f64| {
        if !canvas.is_connected() { return; }
        let t = ahora / 1000.0;
        c.set_global_alpha(1.0);
        c.set_fill_style_str("#000");
        c.fill_rect(0.0, 0.0, w, alto);
        for (dibujo, ancho, [gx, gy, v, alfa]) in &gotas {
            let total = gy * alto + v * t;
            let vuelta = (total / (alto + 80.0)).floor();
            let (aw, ah) = (ancho + ORILLA * 2.0, letra * ALTO + ORILLA * 2.0);
            c.set_global_alpha(*alfa);
            c.draw_image_with_html_canvas_element_and_dw_and_dh(
                dibujo, (gx + vuelta * 0.618).fract() * w - aw / 2.0, total % (alto + 80.0) - 50.0, aw, ah).unwrap();
        }
        window().request_animation_frame(otro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
    }));
    window().request_animation_frame(cuadro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
}

pub(crate) fn iniciar(h: Rc<Historia>) {
    let app = pantalla();
    let escena = crear(&app, "section", "lluvia", "");
    let lienzo = crear(&escena, "canvas", "", "");
    lienzo.set_attribute("role", "img").unwrap();
    lienzo.set_attribute("aria-label", "un corazón hecho con te amo en muchos idiomas").unwrap();
    let Hoja { canvas, c, w, alto, escala } = hoja(lienzo);

    // en pantallas grandes crecen el corazón y sus letras
    let visible = alto_visible();
    let pie = if visible < 480.0 { 72.0 } else { 175.0 }; // espacio de la frase y el botón
    let r = (w * 0.86 / 2.3).min(visible * 0.58 / 2.1).min((visible / 2.0 - pie) / 1.06);
    let letra = (r / 14.0).clamp(11.5, 19.0);
    c.set_font(&fuente(letra));
    let centro = move || alto_visible() / 2.0 - 0.10 * r;
    let (cx, mut cy) = (w / 2.0, centro()); // con palabras se ve de -0.87r a 1.07r
    let mut palabras = acomodar(&c, r, letra, false, escala); // capa de atrás primero
    palabras.extend(acomodar(&c, r, letra, true, escala));
    // lluvia de fondo: columna, altura, velocidad, transparencia
    let gotas: Vec<[f64; 4]> = (0..(w / 9.0).min(90.0) as usize)
        .map(|_| [azar(), azar(), 70.0 + azar() * 170.0, 0.10 + azar() * 0.22])
        .collect();

    let (frase, otra_vez) = (h.frase_final.clone(), h.clone());
    let escena2 = escena.clone();
    despues((FORMADO * 1000.0) as i32 + 800, move || {
        if !escena2.is_connected() { return; }
        let pie = crear(&escena2, "div", "pie", "");
        crear(&pie, "p", "frase", &frase);
        let b = crear(&pie, "button", "boton rojo", "Abrir la última carta 💌");
        al_tocar(&b, "click", move || carta(h.clone()));
    });

    let cuadro: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let otro = cuadro.clone();
    let mut inicio = None;
    *cuadro.borrow_mut() = Some(Closure::new(move |ahora: f64| {
        if !canvas.is_connected() { return; }
        // si giran el celular, se vuelve a formar con el tamaño nuevo
        if (ancho_ventana() - w).abs() > 2.0 { return iniciar(otra_vez.clone()); }
        let t = (ahora - *inicio.get_or_insert(ahora)) / 1000.0;
        c.set_global_composite_operation("source-over").unwrap();
        c.set_global_alpha(1.0);
        c.set_fill_style_str("#000");
        c.fill_rect(0.0, 0.0, w, alto);
        c.set_global_composite_operation("lighter").unwrap();

        let pinta = |p: &Palabra, x: f64, y: f64, s: f64, alfa: f64| {
            let (aw, ah) = ((p.ancho + ORILLA * 2.0) * s, (letra * ALTO + ORILLA * 2.0) * s);
            c.set_global_alpha(alfa.clamp(0.0, 1.0));
            c.draw_image_with_html_canvas_element_and_dw_and_dh(&p.dibujo, x - aw / 2.0, y - ah / 2.0, aw, ah).unwrap();
        };

        for (i, [gx, gy, v, a]) in gotas.iter().enumerate() {
            let total = gy * alto + v * t;
            let vuelta = (total / (alto + 80.0)).floor();
            let p = &palabras[(i * 7 + vuelta as usize * 13) % palabras.len()];
            let x = (gx + vuelta * 0.618).fract() * w;
            pinta(p, x, total % (alto + 80.0) - 40.0, 0.85, a * (t / 1.5).min(1.0));
        }

        cy += (centro() - cy) * 0.12; // sigue centrado si aparece o se esconde la barra

        // giro suave en 3D y latido cuando ya está completo
        let listo = ((t - FORMADO) / 1.5).clamp(0.0, 1.0);
        let giro = (t * 0.7).sin() * 0.45;
        let fase = (t * 0.9).fract();
        let golpe = |centro: f64| (-((fase - centro) / 0.07).powi(2)).exp();
        let latido = listo * (golpe(0.12) + 0.6 * golpe(0.34));
        let s0 = 1.0 + 0.05 * latido;
        for p in &palabras {
            let e = (t - p.sale) / 1.3;
            if e <= 0.0 { continue; }
            let x3 = p.x * giro.cos() + p.z * giro.sin();
            let z3 = p.z * giro.cos() - p.x * giro.sin();
            let s = s0 / (1.0 - z3 / (6.0 * r));
            let (x, y) = (cx + x3 * s, cy + p.y * s);
            let luz = (0.62 + 0.9 * z3 / r).clamp(0.16, 1.0);
            if e < 1.0 {
                // cae acelerando y deja una estela
                let recorrido = y + 40.0;
                for k in 0..4 {
                    let ek = (e - k as f64 * 0.035).max(0.0);
                    pinta(p, x, -40.0 + recorrido * ek.powf(1.7), s, 0.9 / (1.0 + 2.2 * k as f64));
                }
            } else {
                pinta(p, x, y, s, luz);
                // destello al llegar, brillo que recorre el corazón y latido
                let llegada = (-(e - 1.0) * 3.0).exp();
                let ola = listo * 0.35 * (t * 1.8 + p.y / r * PI).sin().max(0.0);
                let extra = llegada + ola * luz + 0.5 * latido * luz;
                if extra > 0.04 { pinta(p, x, y, s, extra); }
            }
        }
        window().request_animation_frame(otro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
    }));
    window().request_animation_frame(cuadro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
}
