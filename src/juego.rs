//! Acto 2: Ferris salta para juntar un corazón por mes. No se puede perder.
use crate::{al_tocar, crear, despues, linea, pantalla, window, Historia};
use std::{cell::RefCell, f64::consts::PI, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d as Ctx, HtmlCanvasElement};

const W: f64 = 360.0;
const H: f64 = 420.0;
const SUELO: f64 = 360.0;
const FX: f64 = 80.0;

struct Estado { y: f64, vy: f64, x: f64, alto: bool, juntos: usize, antes: f64 }

pub(crate) fn iniciar(h: Rc<Historia>) {
    let app = pantalla();
    crear(&app, "h1", "", "fn juntar_recuerdos()");
    crear(&app, "p", "comentario", "// toca para que Ferris salte y atrape los corazones");
    let marcador = crear(&app, "div", "codigo", "");
    let lienzo = crear(&app, "canvas", "juego", "");
    let canvas: HtmlCanvasElement = lienzo.clone().unchecked_into();
    canvas.set_width((W * 2.0) as u32);
    canvas.set_height((H * 2.0) as u32);
    let ctx: Ctx = canvas.get_context("2d").unwrap().unwrap().unchecked_into();
    ctx.scale(2.0, 2.0).unwrap();
    let aviso = crear(&app, "p", "aviso", "");
    let total = h.meses.len();
    marcador.set_text_content(Some(&format!("corazones: 0 / {total}")));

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
            marcador.set_text_content(Some(&format!("corazones: {} / {total}", s.juntos)));
            aviso.set_text_content(Some(&format!("✔ desbloqueado: {}", h.meses[s.juntos - 1].titulo)));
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

fn circulo(c: &Ctx, x: f64, y: f64, r: f64, color: &str) {
    c.set_fill_style_str(color);
    c.begin_path();
    c.arc(x, y, r, 0.0, 2.0 * PI).unwrap();
    c.fill();
}

fn dibujar(c: &Ctx, y: f64, corazon: Option<(f64, f64)>, t: f64) {
    c.set_fill_style_str("#0b1526");
    c.fill_rect(0.0, 0.0, W, H);
    for i in 0..30 {
        let x = (i as f64 * 97.0 - t * 0.01).rem_euclid(W);
        circulo(c, x, (i as f64 * 53.0) % 300.0, 1.3, "#3b82f6");
    }
    c.set_fill_style_str("#34d399");
    c.fill_rect(0.0, SUELO, W, 3.0);
    if let Some((x, hy)) = corazon {
        circulo(c, x - 8.0, hy - 5.0, 10.0, "#22d3ee");
        circulo(c, x + 8.0, hy - 5.0, 10.0, "#22d3ee");
        c.begin_path();
        c.move_to(x - 17.0, hy);
        c.line_to(x, hy + 19.0);
        c.line_to(x + 17.0, hy);
        c.fill();
    }
    // Ferris: patas, pinzas, cuerpo y ojos
    let naranja = "#f74c00";
    c.set_stroke_style_str(naranja);
    c.set_line_width(5.0);
    for d in [-24.0, -12.0, 12.0, 24.0] {
        c.begin_path();
        c.move_to(FX + d * 0.7, y - 14.0);
        c.line_to(FX + d * 1.3, y - 1.0);
        c.stroke();
    }
    for lado in [-1.0, 1.0] {
        circulo(c, FX + lado * 40.0, y - 34.0, 11.0, naranja);
        c.begin_path();
        c.move_to(FX + lado * 22.0, y - 20.0);
        c.line_to(FX + lado * 40.0, y - 34.0);
        c.stroke();
    }
    c.set_fill_style_str(naranja);
    c.begin_path();
    c.ellipse(FX, y - 22.0, 30.0, 20.0, 0.0, 0.0, 2.0 * PI).unwrap();
    c.fill();
    for lado in [-1.0, 1.0] {
        circulo(c, FX + lado * 9.0, y - 32.0, 6.0, "#fff");
        circulo(c, FX + lado * 9.0 + 1.5, y - 32.0, 3.0, "#111");
    }
}
