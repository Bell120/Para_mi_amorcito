// Fondo: estrellas que parpadean, constelaciones que se van trazando y peces que nadan por el cielo
const lienzo = document.createElement("canvas");
lienzo.id = "cielo";
lienzo.setAttribute("aria-hidden", "true");
document.body.prepend(lienzo);
const c = lienzo.getContext("2d");
const quieto = matchMedia("(prefers-reduced-motion: reduce)").matches;
const estrellas = Array.from({ length: 90 }, () => [Math.random(), Math.random(), Math.random() * 1.4 + 0.4, Math.random() * 6]);
const peces = [["#a5f3fc", 0.18, 1, 0], ["#bfdbfe", 0.55, -1, 300], ["#a7f3d0", 0.84, 1, 620]];

// Cada constelación: estrellas (x, y de 0 a 1) y los trazos que las unen
const FORMAS = {
  osaMayor: { e: [[0, .3], [.2, .12], [.37, .2], [.55, .28], [.62, .56], [.93, .52], [.98, .2]], t: [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [6, 3]] },
  orion: { e: [[.24, .16], [.48, 0], [.72, .2], [.41, .53], [.5, .5], [.59, .46], [.32, .95], [.8, .9]], t: [[0, 1], [1, 2], [2, 5], [5, 4], [4, 3], [3, 0], [3, 6], [6, 7], [7, 5]] },
  casiopea: { e: [[0, .2], [.24, .72], [.5, .42], [.73, .85], [1, .28]], t: [[0, 1], [1, 2], [2, 3], [3, 4]] },
  piscis: { e: [[.34, 0], [.2, .1], [.36, .2], [.22, .42], [.13, .66], [.04, .92], [.28, .84], [.48, .75], [.66, .68], [.76, .56], [.88, .54], [.98, .64], [.92, .77], [.78, .78]],
    t: [[0, 1], [1, 2], [2, 0], [2, 3], [3, 4], [4, 5], [5, 6], [6, 7], [7, 8], [8, 9], [9, 10], [10, 11], [11, 12], [12, 13], [13, 8]] },
  cancer: { e: [[.55, 0], [.52, .4], [.46, .58], [.08, 1], [.92, .94]], t: [[0, 1], [1, 2], [2, 3], [2, 4]] },
  cisne: { e: [[.05, .05], [.36, .34], [.66, .62], [1, .95], [.74, .04], [.08, .76]], t: [[0, 1], [1, 2], [2, 3], [4, 1], [1, 5]] },
};
// Dónde va cada una (x, y del centro) en computadora y en celular
const ANCHO = [["osaMayor", .15, .17], ["piscis", .13, .52], ["casiopea", .17, .86], ["orion", .86, .2], ["cancer", .89, .56], ["cisne", .84, .86]];
const ANGOSTO = [["osaMayor", .25, .09], ["cancer", .84, .15], ["casiopea", .2, .56], ["orion", .84, .5], ["piscis", .27, .87], ["cisne", .82, .84]];

function constelaciones(w, h, t) {
  const ancha = w > 800;
  const tam = ancha ? Math.min(w * 0.19, h * 0.27, 260) : Math.min(w * 0.36, h * 0.24, 190);
  (ancha ? ANCHO : ANGOSTO).forEach(([nombre, px, py], i) => {
    if (enJuego && !ancha && py < .2) return; // en celular taparían el título del minijuego
    const { e, t: trazos } = FORMAS[nombre];
    // ciclo de 18 s: se traza, brilla y se desvanece; cada una empieza en otro momento
    const seg = quieto ? 8 : (t / 1000 + i * 3.1) % 18;
    const avance = Math.min(seg / 4, 1) * trazos.length;
    const luz = seg > 14 ? 1 - (seg - 14) / 4 : 1;
    const mx = quieto ? 0 : Math.sin(t / 5000 + i) * 6, my = quieto ? 0 : Math.cos(t / 6000 + i) * 5;
    const p = e.map(([x, y]) => [px * w + (x - .5) * tam + mx, py * h + (y - .5) * tam * .8 + my]);
    c.strokeStyle = ["#a5f3fc", "#bfdbfe", "#a7f3d0"][i % 3];
    c.lineWidth = 1.2;
    c.globalAlpha = 0.5 * luz;
    c.beginPath();
    trazos.forEach(([a, b], k) => {
      const f = Math.min(Math.max(avance - k, 0), 1);
      if (!f) return;
      c.moveTo(...p[a]);
      c.lineTo(p[a][0] + (p[b][0] - p[a][0]) * f, p[a][1] + (p[b][1] - p[a][1]) * f);
    });
    c.stroke();
    p.forEach(([x, y], k) => {
      const brillo = 0.65 + 0.35 * Math.sin(t / 700 + k * 1.7 + i);
      c.fillStyle = c.strokeStyle;
      c.globalAlpha = 0.16 * brillo;
      c.beginPath(); c.arc(x, y, 7, 0, 7); c.fill();
      c.fillStyle = "#fff";
      c.globalAlpha = brillo;
      c.beginPath(); c.arc(x, y, k % 3 ? 1.7 : 2.4, 0, 7); c.fill();
    });
  });
  c.globalAlpha = 1;
}

let enJuego = false; // en el minijuego no hay peces
let roja = false, dibujando = true;
const tema = document.querySelector("meta[name=theme-color]");

let ultimo = 0;
function cuadro(t) {
  if (roja) { dibujando = false; return; } // el corazón y la carta tienen su propio fondo
  // en celular basta la mitad de los cuadros: gasta menos batería y deja libre el teléfono
  if (!quieto && innerWidth <= 800 && t - ultimo < 28) { requestAnimationFrame(cuadro); return; }
  ultimo = t;
  const w = innerWidth, h = lienzo.clientHeight, d2 = Math.min(devicePixelRatio || 1, 2);
  if (lienzo.width !== Math.round(w * d2) || lienzo.height !== Math.round(h * d2)) { lienzo.width = Math.round(w * d2); lienzo.height = Math.round(h * d2); }
  c.setTransform(d2, 0, 0, d2, 0, 0);
  c.clearRect(0, 0, w, h);
  constelaciones(w, h, t);
  for (const [x, y, r, f] of estrellas) {
    c.globalAlpha = 0.4 + 0.6 * Math.abs(Math.sin(t / 900 + f));
    c.fillStyle = "#fef3c7";
    c.beginPath(); c.arc(x * w, y * h, r, 0, 7); c.fill();
  }
  c.globalAlpha = 0.55;
  for (const [color, alto, d, salida] of enJuego ? [] : peces) {
    const avance = (salida + t * 0.03) % (w + 80);
    const x = d > 0 ? avance - 40 : w + 40 - avance, y = alto * h + Math.sin(t / 600 + salida) * 10;
    c.fillStyle = color;
    c.beginPath(); c.ellipse(x, y, 14, 8, 0, 0, 7); c.fill();
    const cola = Math.sin(t / 150 + salida) * 3;
    c.beginPath(); c.moveTo(x - d * 11, y); c.lineTo(x - d * 24, y - 8 + cola); c.lineTo(x - d * 24, y + 8 + cola); c.fill();
    c.fillStyle = "#0b1026";
    c.beginPath(); c.arc(x + d * 7, y - 2, 2, 0, 7); c.fill();
  }
  c.globalAlpha = 1;
  if (!quieto) requestAnimationFrame(cuadro);
}
requestAnimationFrame(cuadro);

// Las tarjetas de la línea del tiempo aparecen conforme se baja
const vigia = new IntersectionObserver(entradas => {
  for (const e of entradas) if (e.isIntersecting) { e.target.classList.add("visto"); vigia.unobserve(e.target); }
}, { threshold: 0.08 });
new MutationObserver(() => {
  document.querySelectorAll(".tarjeta:not(.visto)").forEach(t => vigia.observe(t));
  enJuego = !!document.querySelector(".juego");
  roja = document.documentElement.classList.contains("roja");
  tema.content = roja ? "#000000" : "#0a1128";
  if (quieto || (!roja && !dibujando)) { dibujando = true; requestAnimationFrame(cuadro); }
})
  .observe(document.getElementById("app"), { childList: true, subtree: true });
