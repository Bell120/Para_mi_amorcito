//! Acto 2: un zorrito salta para juntar una estrella por recuerdo. No se puede perder.
use crate::{al_tocar, crear, despues, linea, pantalla, window, Historia};
use std::{cell::RefCell, f64::consts::PI, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d as Ctx, Element, HtmlCanvasElement};

const W: f64 = 360.0;
const H: f64 = 420.0;
const SUELO: f64 = 360.0;
const FX: f64 = 80.0;

struct Estado { y: f64, vy: f64, x: f64, alto: bool, juntos: usize, antes: f64 }

pub(crate) fn iniciar(h: Rc<Historia>) {
    let app = pantalla();
    let titulo = crear(&app, "h1", "titulo", "");
    for (clase, parte) in [("clave", "fn "), ("nombre", "juntar_estrellas"), ("signo", "()")] {
        crear(&titulo, "span", clase, parte);
    }
    crear(&app, "p", "instruccion", "Toca para que el zorrito salte y las atrape.");
    let marcador = crear(&app, "div", "marcador", "");
    let lienzo = crear(&app, "canvas", "juego", "");
    let canvas: HtmlCanvasElement = lienzo.clone().unchecked_into();
    canvas.set_width((W * 2.0) as u32);
    canvas.set_height((H * 2.0) as u32);
    let ctx: Ctx = canvas.get_context("2d").unwrap().unwrap().unchecked_into();
    ctx.scale(2.0, 2.0).unwrap();
    let aviso = crear(&app, "div", "aviso", "");
    let total = h.meses.len();
    marcar(&marcador, 0, total);

    let e = Rc::new(RefCell::new(Estado { y: SUELO, vy: 0.0, x: W + 40.0, alto: false, juntos: 0, antes: 0.0 }));
    let toque = e.clone();
    al_tocar(&lienzo, "pointerdown", move || {
        let mut s = toque.borrow_mut();
        if s.y >= SUELO { s.vy = -620.0; }
    });

    let cuadro: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let otro = cuadro.clone();
    *cuadro.borrow_mut() = Some(Closure::new(move |t: f64| {
        if !canvas.is_connected() { return; }
        let mut s = e.borrow_mut();
        let dt = if s.antes == 0.0 { 0.0 } else { ((t - s.antes) / 1000.0).min(0.05) };
        s.antes = t;
        s.vy += 1500.0 * dt;
        s.y = (s.y + s.vy * dt).min(SUELO);
        s.x -= 150.0 * dt;
        let hy = if s.alto { SUELO - 110.0 } else { SUELO - 70.0 };
        if (s.x - FX).abs() < 40.0 && (s.y - 20.0 - hy).abs() < 42.0 && s.juntos < total {
            s.juntos += 1;
            marcar(&marcador, s.juntos, total);
            aviso.set_text_content(None);
            let logro = crear(&aviso, "div", "logro", "");
            crear(&logro, "small", "", "Recuerdo desbloqueado");
            crear(&logro, "strong", "", &h.meses[s.juntos - 1].titulo);
            s.x = W + 120.0;
            s.alto = !s.alto;
            if s.juntos == total {
                let h = h.clone();
                despues(1400, move || linea(h));
            }
        }
        if s.x < -30.0 { s.x = W + 40.0; }
        dibujar(&ctx, s.y, (s.juntos < total).then_some((s.x, hy)), t);
        window().request_animation_frame(otro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
    }));
    window().request_animation_frame(cuadro.borrow().as_ref().unwrap().as_ref().unchecked_ref()).unwrap();
}

/// El marcador es una constelación: cada estrella atrapada se enciende y se une con la anterior
fn marcar(marcador: &Element, juntos: usize, total: usize) {
    let punto = |i: usize| {
        let x = 20.0 + i as f64 * 300.0 / (total.max(2) - 1) as f64;
        (x, [40.0, 20.0, 34.0, 16.0, 38.0, 22.0, 36.0][i % 7])
    };
    let mut svg = String::from("<svg viewBox='0 0 340 56' aria-hidden='true'>");
    for i in 1..total {
        let ((ax, ay), (bx, by)) = (punto(i - 1), punto(i));
        let clase = if i + 1 == juntos { "tramo si nueva" } else if i < juntos { "tramo si" } else { "tramo" };
        svg += &format!("<path class='{clase}' pathLength='1' d='M{ax} {ay}L{bx} {by}'/>");
    }
    for i in 0..total {
        let (x, y) = punto(i);
        let clase = if i + 1 == juntos { "astro si nueva" } else if i < juntos { "astro si" } else { "astro" };
        svg += &format!("<g transform='translate({x} {y})'><path class='{clase}' d='M0-13Q1.5-1.5 13 0Q1.5 1.5 0 13Q-1.5 1.5-13 0Q-1.5-1.5 0-13Z'/></g>");
    }
    marcador.set_inner_html(&(svg + "</svg>"));
    marcador.set_attribute("role", "img").unwrap();
    marcador.set_attribute("aria-label", &format!("{juntos} de {total} estrellas")).unwrap();
}

fn circulo(c: &Ctx, x: f64, y: f64, r: f64, color: &str) {
    c.set_fill_style_str(color);
    c.begin_path();
    c.arc(x, y, r, 0.0, 2.0 * PI).unwrap();
    c.fill();
}

fn estrella(c: &Ctx, x: f64, y: f64, r: f64) {
    c.set_fill_style_str("#fde68a");
    c.begin_path();
    c.move_to(x, y - r);
    for (px, py) in [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)] {
        c.quadratic_curve_to(x, y, x + px, y + py);
    }
    c.fill();
}

fn ovalo(c: &Ctx, x: f64, y: f64, rx: f64, ry: f64, color: &str) {
    c.set_fill_style_str(color);
    c.begin_path();
    c.ellipse(x, y, rx, ry, 0.0, 0.0, 2.0 * PI).unwrap();
    c.fill();
}

fn triangulo(c: &Ctx, p: [(f64, f64); 3], color: &str) {
    c.set_fill_style_str(color);
    c.begin_path();
    c.move_to(p[0].0, p[0].1);
    c.line_to(p[1].0, p[1].1);
    c.line_to(p[2].0, p[2].1);
    c.fill();
}

/// Zorrito sentado sobre `y`, centrado en `x`, mirando a la derecha
fn zorro(c: &Ctx, x: f64, y: f64, t: f64) {
    let (naranja, crema, oscuro) = ("#fdba74", "#fff7ed", "#1e293b");
    // cola que se mueve
    let meneo = (t * 0.006).sin() * 6.0;
    ovalo(c, x - 27.0, y - 16.0 + meneo * 0.5, 19.0, 10.0, naranja);
    circulo(c, x - 42.0, y - 17.0 + meneo, 8.0, crema);
    ovalo(c, x - 2.0, y - 17.0, 18.0, 16.0, naranja);
    ovalo(c, x + 3.0, y - 13.0, 9.0, 10.0, crema);
    ovalo(c, x - 9.0, y - 2.0, 7.0, 4.0, "#c2703d");
    ovalo(c, x + 10.0, y - 2.0, 7.0, 4.0, "#c2703d");
    // cabeza
    let hy = y - 39.0;
    for l in [-1.0, 1.0] {
        let cx = x + 4.0;
        triangulo(c, [(cx + l * 19.0, hy - 4.0), (cx + l * 17.0, hy - 27.0), (cx + l * 3.0, hy - 14.0)], naranja);
        triangulo(c, [(cx + l * 15.0, hy - 9.0), (cx + l * 14.5, hy - 21.0), (cx + l * 7.0, hy - 13.0)], "#fecdd3");
    }
    ovalo(c, x + 4.0, hy, 21.0, 17.0, naranja);
    ovalo(c, x + 4.0, hy + 7.0, 14.0, 9.0, crema);
    for l in [-1.0, 1.0] {
        circulo(c, x + 4.0 + l * 9.0, hy - 2.0, 3.6, oscuro);
        circulo(c, x + 5.0 + l * 9.0, hy - 3.2, 1.3, "#fff");
        circulo(c, x + 4.0 + l * 15.0, hy + 5.0, 3.0, "#fb7185");
    }
    ovalo(c, x + 4.0, hy + 5.0, 3.0, 2.2, oscuro);
}

fn rosa(c: &Ctx, x: f64, y: f64, t: f64) {
    let vaiven = (t * 0.002).sin() * 4.0;
    c.set_stroke_style_str("#6ee7b7");
    c.set_line_width(3.0);
    c.begin_path();
    c.move_to(x, y);
    c.quadratic_curve_to(x - 7.0, y - 24.0, x + vaiven, y - 46.0);
    c.stroke();
    ovalo(c, x - 11.0, y - 20.0, 9.0, 4.0, "#6ee7b7");
    circulo(c, x + vaiven, y - 52.0, 13.0, "#f9a8d4");
    circulo(c, x + vaiven, y - 53.0, 8.0, "#f472b6");
    circulo(c, x + vaiven + 1.0, y - 54.0, 3.0, "#be185d");
}

const OSA_MAYOR: [(f64, f64); 8] =
    [(0.0, 0.3), (0.2, 0.12), (0.37, 0.2), (0.55, 0.28), (0.62, 0.56), (0.93, 0.52), (0.98, 0.2), (0.55, 0.28)];
const CASIOPEA: [(f64, f64); 5] = [(0.0, 0.2), (0.24, 0.72), (0.5, 0.42), (0.73, 0.85), (1.0, 0.28)];

/// Une las estrellas en orden con una línea tenue
fn constelacion(c: &Ctx, x: f64, y: f64, w: f64, h: f64, puntos: &[(f64, f64)], t: f64) {
    c.set_global_alpha(0.32 + 0.14 * (t * 0.0012).sin());
    c.set_stroke_style_str("#a5f3fc");
    c.set_line_width(1.0);
    c.begin_path();
    for (px, py) in puntos { c.line_to(x + px * w, y + py * h); }
    c.stroke();
    c.set_global_alpha(1.0);
    for (i, (px, py)) in puntos.iter().enumerate() {
        circulo(c, x + px * w, y + py * h, 1.8 + 0.6 * (t * 0.003 + i as f64 * 1.7).sin(), "#fff");
    }
}

fn dibujar(c: &Ctx, y: f64, meta: Option<(f64, f64)>, t: f64) {
    c.set_fill_style_str("#10203f");
    c.fill_rect(0.0, 0.0, W, H);
    for i in 0..40 {
        let x = (i as f64 * 97.0 - t * 0.01).rem_euclid(W);
        let r = 0.7 + (t * 0.003 + i as f64).sin().abs();
        circulo(c, x, (i as f64 * 53.0) % 320.0, r, "#fef3c7");
    }
    constelacion(c, 28.0, 45.0, 165.0, 95.0, &OSA_MAYOR, t);
    constelacion(c, 222.0, 150.0, 108.0, 62.0, &CASIOPEA, t + 900.0);
    // el planetita
    circulo(c, W / 2.0, SUELO + 620.0, 622.0, "#7fb8d8");
    ovalo(c, 55.0, 395.0, 16.0, 7.0, "#6aa3c6");
    ovalo(c, 210.0, 385.0, 24.0, 9.0, "#6aa3c6");
    if let Some((x, hy)) = meta {
        estrella(c, x, hy, 20.0);
    }
    rosa(c, 310.0, SUELO + 2.0, t);
    zorro(c, FX + 4.0, y, t);
}
