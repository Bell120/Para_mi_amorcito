//! Acto 4: "te amo" en muchos idiomas cae como lluvia y va formando un corazón.
use crate::{al_tocar, carta, crear, document, noche_roja, pantalla, window, Historia};
use std::{cell::RefCell, f64::consts::PI, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d as Ctx, Element, HtmlCanvasElement, PointerEvent};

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
const CAIDA: f64 = 5.5; // segundos que tarda en bajar cada palabra
const LLENADO: f64 = 6.5; // segundos en que van saliendo, de la punta hacia arriba
const FORMADO: f64 = 0.2 + LLENADO + 1.6 + CAIDA;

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
        let c = pincel(&hoja);
        c.set_font(&fuente(11.0));
        c.fill_text(&l.to_string(), 8.0, 18.0).unwrap();
        hoja.to_data_url().unwrap()
    };
    foto(a) != foto(b)
}

thread_local! {
    /// Los idiomas que este celular sí puede mostrar; se averigua una sola vez
    static VISIBLES: Vec<&'static str> = IDIOMAS.iter().copied().filter(|t| se_ve(t)).collect();
}

fn pincel(hoja: &HtmlCanvasElement) -> Ctx { hoja.get_context("2d").unwrap().unwrap().unchecked_into() }

/// Todas las palabras, ya con su brillo, en una sola imagen: así el celular las mueve sin trabarse
struct Album { hoja: HtmlCanvasElement, c: Ctx, letra: f64, escala: f64, sellos: Vec<Sello>, listos: usize }

struct Sello { texto: &'static str, color: &'static str, ancho: f64, x: f64, y: f64 }

impl Album {
    fn nuevo(letra: f64, escala: f64) -> Self {
        let hoja: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
        let c = pincel(&hoja);
        c.set_font(&fuente(letra));
        Album { hoja, c, letra, escala, sellos: vec![], listos: 0 }
    }

    fn medir(&self, texto: &str) -> f64 { self.c.measure_text(texto).unwrap().width() }

    fn alto(&self) -> f64 { self.letra * ALTO + ORILLA * 2.0 }

    /// Aparta un lugar para la palabra, o reutiliza el que ya tiene
    fn pedir(&mut self, texto: &'static str, color: &'static str) -> usize {
        if let Some(i) = self.sellos.iter().position(|s| s.texto == texto && s.color == color) { return i; }
        let ancho = self.medir(texto);
        self.sellos.push(Sello { texto, color, ancho, x: 0.0, y: 0.0 });
        self.sellos.len() - 1
    }

    /// Reparte los lugares en renglones y prepara la imagen
    fn armar(&mut self) {
        let (total, renglon) = (2048.0 / self.escala, self.alto() + 1.0);
        let (mut x, mut y) = (0.0, 0.0);
        for s in &mut self.sellos {
            let w = s.ancho + ORILLA * 2.0 + 1.0;
            if x + w > total { x = 0.0; y += renglon; }
            (s.x, s.y) = (x, y);
            x += w;
        }
        self.hoja.set_width(2048);
        self.hoja.set_height(((y + renglon) * self.escala).ceil() as u32);
        self.c.scale(self.escala, self.escala).unwrap();
        self.c.set_font(&fuente(self.letra));
        self.c.set_text_baseline("middle");
    }

    /// Dibuja unas cuantas palabras por cuadro para no congelar la pantalla. true = ya están todas
    fn avanzar(&mut self) -> bool {
        let hasta = (self.listos + 10).min(self.sellos.len());
        for s in &self.sellos[self.listos..hasta] {
            let c = &self.c;
            c.save();
            c.begin_path();
            c.rect(s.x, s.y, s.ancho + ORILLA * 2.0, self.alto());
            c.clip();
            c.set_fill_style_str(s.color);
            c.set_shadow_color(s.color);
            for brillo in [8.0, 3.0] {
                c.set_shadow_blur(brillo * self.escala);
                c.fill_text(s.texto, s.x + ORILLA, s.y + self.alto() / 2.0).unwrap();
            }
            c.restore();
        }
        self.listos = hasta;
        hasta == self.sellos.len()
    }

    fn pintar(&self, en: &Ctx, i: usize, x: f64, y: f64, tam: f64, alfa: f64) {
        if alfa < 0.02 { return; }
        let s = &self.sellos[i];
        let (w, h) = (s.ancho + ORILLA * 2.0, self.alto());
        let e = self.escala;
        en.set_global_alpha(alfa.min(1.0));
        en.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            &self.hoja, s.x * e, s.y * e, w * e, h * e, x - w * tam / 2.0, y - h * tam / 2.0, w * tam, h * tam).unwrap();
    }
}

/// Lugar de una palabra en el corazón: x, y, z y el segundo en que empieza a caer
struct Palabra { sello: usize, x: f64, y: f64, z: f64, sale: f64, canto: bool }

/// Acomoda las palabras renglón por renglón dentro del corazón
fn acomodar(album: &mut Album, r: f64, frente: bool) -> Vec<Palabra> {
    let mut mazo: Vec<(&'static str, f64)> = VISIBLES.with(|v| v.iter().map(|t| (*t, album.medir(t))).collect());
    for i in (1..mazo.len()).rev() {
        mazo.swap(i, (azar() * (i + 1) as f64) as usize);
    }
    let borde = contorno();
    let renglon = album.letra * ALTO;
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
            let mut fila: Vec<(&'static str, f64)> = vec![];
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
                let fondo = 0.62 * r * volumen(&borde, cx / r, y / r);
                palabras.push(Palabra {
                    sello: album.pedir(texto, color),
                    x: cx,
                    y: y - 0.10 * r, // con palabras se ve de -0.87r a 1.07r: así gira sobre su centro
                    z: if frente { fondo } else { -fondo },
                    sale: 0.2 + (1.0 - alto) * LLENADO + azar() * 1.6, // se llena desde la punta
                    canto: false,
                });
                px += ancho + hueco;
            }
        }
        y += renglon;
    }
    palabras
}

/// Palabras de los costados: solo se notan al girarlo, para que de lado se vea macizo
fn costados(album: &mut Album, r: f64) -> Vec<Palabra> {
    let cortas: Vec<&'static str> = VISIBLES.with(|v| v.iter().copied()
        .filter(|t| (0.3 * r..0.75 * r).contains(&album.medir(t))).collect());
    if cortas.is_empty() { return vec![]; }
    let borde = contorno();
    let mut palabras = vec![];
    let mut y = -0.80 * r;
    while y < 1.12 * r {
        let orilla = (0..120).rev().map(|i| i as f64 / 100.0).find(|x| dentro(&borde, *x, y / r)).unwrap_or(0.0);
        let alto = (y / r + 0.87) / 2.08;
        let color = if alto < 0.35 { "#ff4a3d" } else if alto < 0.7 { "#ff2442" } else { "#ff4672" };
        for lado in [-1.0, 1.0] {
            let texto = cortas[(azar() * cortas.len() as f64) as usize];
            palabras.push(Palabra {
                sello: album.pedir(texto, color), x: lado * orilla * 0.95 * r, y: y - 0.10 * r,
                z: (azar() - 0.5) * 0.16 * r, sale: 0.2 + (1.0 - alto) * LLENADO + azar() * 1.6, canto: true,
            });
        }
        y += album.letra * ALTO;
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
    let c = pincel(&canvas);
    c.scale(escala, escala).unwrap();
    Hoja { canvas, c, w, alto, escala }
}

/// Lluvia de fondo: sello, columna, altura, velocidad y transparencia
struct Gota { sello: usize, x: f64, y: f64, v: f64, alfa: f64 }

fn gotas(album: &mut Album, cuantas: usize) -> Vec<Gota> {
    (0..cuantas).map(|_| {
        let texto = VISIBLES.with(|v| v[(azar() * v.len() as f64) as usize]);
        let color = ["#ff4a3d", "#ff2442", "#ff4672"][(azar() * 3.0) as usize];
        Gota { sello: album.pedir(texto, color), x: azar(), y: azar(), v: 18.0 + azar() * 34.0, alfa: 0.12 + azar() * 0.22 }
    }).collect()
}

fn llover(c: &Ctx, album: &Album, gotas: &[Gota], w: f64, alto: f64, t: f64, fuerza: f64) {
    for g in gotas {
        let total = g.y * (alto + 80.0) + g.v * t;
        let vuelta = (total / (alto + 80.0)).floor();
        album.pintar(c, g.sello, (g.x + vuelta * 0.618).fract() * w, total % (alto + 80.0) - 40.0, 0.9, g.alfa * fuerza);
    }
}

/// Repite `f` en cada cuadro hasta que devuelva false. Recibe los segundos desde el cuadro anterior
fn animar(mut f: impl FnMut(f64) -> bool + 'static) {
    let cuadro: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let otro = cuadro.clone();
    let mut antes = None;
    *cuadro.borrow_mut() = Some(Closure::new(move |ahora: f64| {
        let dt = (ahora - antes.replace(ahora).unwrap_or(ahora)) / 1000.0;
        if f(dt.max(0.0)) {
            window().request_animation_frame(otro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
        }
    }));
    window().request_animation_frame(cuadro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
}

/// Contorno del corazón como trazo SVG, para el corazón que late en la carta
pub(crate) fn trazo() -> String {
    let puntos: Vec<String> = contorno().iter().map(|(x, y)| format!("{:.1} {:.1}", x * 40.0, y * 40.0)).collect();
    format!("M{}Z", puntos.join("L"))
}

/// Fondo de la carta: la misma lluvia de "te amo", más tenue
pub(crate) fn fondo(padre: &Element) {
    let lienzo = crear(padre, "canvas", "fondo", "");
    lienzo.set_attribute("aria-hidden", "true").unwrap();
    let Hoja { canvas, c, w, alto, escala } = hoja(lienzo);
    let mut album = Album::nuevo((w / 70.0).clamp(12.0, 16.0), escala);
    let gotas = gotas(&mut album, (w / 15.0).clamp(22.0, 60.0) as usize);
    album.armar();
    let mut t = 0.0;
    animar(move |dt| {
        if !canvas.is_connected() {
            album.hoja.set_width(0); // libera la memoria de las palabras
            canvas.set_width(0);
            return false;
        }
        c.set_global_alpha(1.0);
        c.set_fill_style_str("#000");
        c.fill_rect(0.0, 0.0, w, alto);
        if album.avanzar() {
            t += dt.min(0.034);
            llover(&c, &album, &gotas, w, alto, t, (t / 2.0).min(0.9));
        }
        true
    });
}

/// Hacia dónde mira el corazón y cómo lo está moviendo el dedo
struct Giro {
    lado: f64, arriba: f64,     // ángulos
    vlado: f64, varriba: f64,   // impulso que queda al soltarlo
    dlado: f64, darriba: f64,   // lo que movió el dedo desde el último cuadro
    tam: f64,                   // acercamiento, con dos dedos
    dedos: Vec<(i32, f64, f64)>,
    suelto: f64,                // segundos desde que lo soltaron
}

fn al_mover(e: &Element, evento: &str, f: impl FnMut(PointerEvent) + 'static) {
    let c = Closure::<dyn FnMut(PointerEvent)>::new(f);
    e.add_event_listener_with_callback(evento, c.as_ref().unchecked_ref()).unwrap();
    c.forget();
}

fn separacion(d: &[(i32, f64, f64)]) -> f64 { (d[0].1 - d[1].1).hypot(d[0].2 - d[1].2).max(1.0) }

fn hacer_girable(lienzo: &Element, r: f64) -> Rc<RefCell<Giro>> {
    let giro = Rc::new(RefCell::new(Giro {
        lado: 0.0, arriba: 0.0, vlado: 0.0, varriba: 0.0, dlado: 0.0, darriba: 0.0, tam: 1.0, dedos: vec![], suelto: 99.0,
    }));
    let (g, e) = (giro.clone(), lienzo.clone());
    al_mover(lienzo, "pointerdown", move |p| {
        let _ = e.set_pointer_capture(p.pointer_id());
        g.borrow_mut().dedos.push((p.pointer_id(), p.client_x() as f64, p.client_y() as f64));
    });
    let g = giro.clone();
    al_mover(lienzo, "pointermove", move |p| {
        let mut g = g.borrow_mut();
        let Some(i) = g.dedos.iter().position(|d| d.0 == p.pointer_id()) else { return };
        let (x, y) = (p.client_x() as f64, p.client_y() as f64);
        let antes = g.dedos.clone();
        g.dedos[i] = (antes[i].0, x, y);
        if antes.len() == 1 {
            g.dlado += (x - antes[i].1) / r;
            g.darriba -= (y - antes[i].2) / r;
        } else {
            g.tam = (g.tam * separacion(&g.dedos) / separacion(&antes)).clamp(0.6, 1.9);
        }
    });
    for evento in ["pointerup", "pointercancel"] {
        let g = giro.clone();
        al_mover(lienzo, evento, move |p| {
            let mut g = g.borrow_mut();
            g.dedos.retain(|d| d.0 != p.pointer_id());
            g.suelto = 0.0;
        });
    }
    giro
}

impl Giro {
    fn avanzar(&mut self, dt: f64, t: f64) {
        if dt <= 0.0 { return; }
        if !self.dedos.is_empty() {
            self.lado += self.dlado;
            self.arriba += self.darriba;
            self.vlado = self.vlado * 0.6 + self.dlado / dt * 0.4;
            self.varriba = self.varriba * 0.6 + self.darriba / dt * 0.4;
        } else {
            self.suelto += dt;
            let freno = (-1.3 * dt).exp();
            self.lado += self.vlado * dt;
            self.arriba += self.varriba * dt;
            self.vlado *= freno;
            self.varriba *= freno;
            // después de un rato regresa al frente y se mece solo
            let k = 1.0 - (-1.1 * dt * ((self.suelto - 3.0) / 2.0).clamp(0.0, 1.0)).exp();
            let vueltas = |a: f64| (a / (2.0 * PI)).round() * 2.0 * PI;
            self.lado += (vueltas(self.lado) + 0.42 * (t * 0.45).sin() - self.lado) * k;
            self.arriba += (vueltas(self.arriba) + 0.10 * (t * 0.33).sin() - self.arriba) * k;
            self.tam += (1.0 - self.tam) * k;
        }
        (self.dlado, self.darriba) = (0.0, 0.0);
    }
}

pub(crate) fn iniciar(h: Rc<Historia>) {
    let app = pantalla();
    noche_roja();
    let escena = crear(&app, "section", "lluvia", "");
    let lienzo = crear(&escena, "canvas", "", "");
    lienzo.set_attribute("role", "img").unwrap();
    lienzo.set_attribute("aria-label", "un corazón hecho con te amo en muchos idiomas").unwrap();
    let Hoja { canvas, c, w, alto, escala } = hoja(lienzo.clone());

    // en pantallas grandes crecen el corazón y sus letras
    let visible = alto_visible();
    let pie = if visible < 480.0 { 72.0 } else { 175.0 }; // espacio de la frase y el botón
    let r = (w * 0.86 / 2.3).min(visible * 0.58 / 2.1).min((visible / 2.0 - pie) / 1.06);
    let mut album = Album::nuevo((r / 14.0).clamp(11.5, 19.0), escala);
    let mut palabras = acomodar(&mut album, r, false); // capa de atrás primero
    palabras.extend(costados(&mut album, r));
    palabras.extend(acomodar(&mut album, r, true));
    let gotas = gotas(&mut album, (w / 13.0).clamp(24.0, 70.0) as usize);
    album.armar();
    let giro = hacer_girable(&lienzo, r);

    let mut t = 0.0;
    let mut ritmo = 1.0 / 60.0; // promedio de lo que tarda cada cuadro
    let mut ligero = false;
    let mut dicho = false;
    let mut cy = visible / 2.0;
    animar(move |dt| {
        if !canvas.is_connected() {
            album.hoja.set_width(0); // libera la memoria de las palabras
            canvas.set_width(0);
            return false;
        }
        // si giran el celular, se vuelve a formar con el tamaño nuevo
        if (ancho_ventana() - w).abs() > 2.0 { iniciar(h.clone()); return false; }
        c.set_global_composite_operation("source-over").unwrap();
        c.set_global_alpha(1.0);
        c.set_fill_style_str("#000");
        c.fill_rect(0.0, 0.0, w, alto);
        if !album.avanzar() { return true; }

        // si el celular se atrasa, la animación va más lento en vez de dar brincos
        t += dt.min(0.034);
        ritmo += (dt.min(0.1) - ritmo) * 0.03;
        if t > 1.5 && ritmo > 0.028 { ligero = true; }
        cy += (alto_visible() / 2.0 - cy) * 0.12;
        let mut g = giro.borrow_mut();
        g.avanzar(dt.min(0.05), t);
        let ((sl, cl), (sa, ca)) = (g.lado.sin_cos(), g.arriba.sin_cos());

        c.set_global_composite_operation("lighter").unwrap();
        let cuantas = if ligero { gotas.len() / 2 } else { gotas.len() };
        llover(&c, &album, &gotas[..cuantas], w, alto, t, (t / 2.0).min(1.0));

        // latido cuando ya está completo
        let listo = ((t - FORMADO) / 2.0).clamp(0.0, 1.0);
        let fase = (t * 0.75).fract();
        let golpe = |centro: f64| (-((fase - centro) / 0.08).powi(2)).exp();
        let latido = listo * (golpe(0.15) + 0.6 * golpe(0.38));
        let tam = g.tam * (1.0 + 0.045 * latido);
        for (i, p) in palabras.iter().enumerate() {
            let e = (t - p.sale) / CAIDA;
            if e <= 0.0 { continue; }
            // giro en 3D y perspectiva: lo cercano se ve más grande y más brillante
            let (x1, z1) = (p.x * cl + p.z * sl, p.z * cl - p.x * sl);
            let (y2, z2) = (p.y * ca - z1 * sa, p.y * sa + z1 * ca);
            let s = tam / (1.0 - z2 / (3.4 * r));
            let (x, y) = (w / 2.0 + x1 * s, cy + y2 * s);
            let ola = listo * 0.18 * (t * 1.4 + p.y / r * PI).sin();
            let mut luz = (0.55 + 0.75 * z2 / r + ola + 0.25 * latido).clamp(0.13, 1.0);
            if p.canto {
                luz *= ((sl.abs() - 0.35) / 0.45).clamp(0.0, 1.0);
                if luz < 0.02 { continue; }
            }
            if e < 1.0 {
                // baja como pluma: suelta al principio, frena al llegar y se mece un poco
                let avance = (e * PI / 2.0).sin();
                let mece = (t * 1.1 + i as f64).sin() * 9.0 * (1.0 - avance);
                let ya = -40.0 + (y + 40.0) * avance;
                let brillo = (luz + (1.0 - luz) * (1.0 - e)) * (e * 6.0).min(1.0);
                album.pintar(&c, p.sello, x + mece, ya, s, brillo);
                if !ligero && e < 0.85 {
                    album.pintar(&c, p.sello, x + mece, ya - 11.0, s, brillo * 0.28);
                    album.pintar(&c, p.sello, x + mece, ya - 22.0, s, brillo * 0.12);
                }
            } else {
                album.pintar(&c, p.sello, x, y, s, luz);
            }
        }

        if t > FORMADO + 0.6 && !dicho {
            dicho = true;
            let pie = crear(&escena, "div", "pie", "");
            crear(&pie, "p", "pista", "Gíralo con el dedo");
            crear(&pie, "p", "frase", &h.frase_final);
            let b = crear(&pie, "button", "boton rojo", "Abrir la última carta 💌");
            let h = h.clone();
            al_tocar(&b, "click", move || carta(h.clone()));
        }
        true
    });
}
