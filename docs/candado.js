// Pide la contraseña, descifra datos.bin en el celular y arranca la página.
import init from "./pkg/aniversario.js?v=3";
const app = document.getElementById("app");

async function abrir(clave) {
  const r = await fetch("datos.bin", { cache: "no-cache" });
  if (!r.ok) throw new Error("red");
  const b = new Uint8Array(await r.arrayBuffer());
  const base = await crypto.subtle.importKey("raw", new TextEncoder().encode(clave), "PBKDF2", false, ["deriveKey"]);
  const llave = await crypto.subtle.deriveKey({ name: "PBKDF2", hash: "SHA-256", salt: b.slice(0, 16), iterations: 1_000_000 }, base, { name: "AES-GCM", length: 256 }, false, ["decrypt"]);
  const plano = await crypto.subtle.decrypt({ name: "AES-GCM", iv: b.slice(16, 28) }, llave, b.slice(28));
  return { ...JSON.parse(new TextDecoder().decode(plano)), llave };
}

// Los celulares solo dejan sonar música si empezó con un toque: el reproductor
// arranca en silencio al tocar "despegar" y la canción entra en cuanto se descifra.
const musica = new Audio();
musica.loop = true;
musica.volume = 0.6; // de fondo
const SILENCIO = "data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=";

async function sonar({ cancion, llave }) {
  if (!cancion) return;
  const r = await fetch("cancion.bin", { cache: "no-cache" });
  if (!r.ok) return;
  const b = new Uint8Array(await r.arrayBuffer());
  const audio = await crypto.subtle.decrypt({ name: "AES-GCM", iv: b.slice(0, 12) }, llave, b.slice(12));
  musica.src = URL.createObjectURL(new Blob([audio], { type: cancion }));
  const b2 = document.createElement("button");
  b2.className = "musica";
  const pintar = () => {
    b2.textContent = musica.paused ? "🔇" : "🎵";
    b2.setAttribute("aria-label", musica.paused ? "poner música" : "pausar música");
  };
  b2.addEventListener("click", () => musica.paused ? musica.play() : musica.pause());
  musica.addEventListener("play", pintar);
  musica.addEventListener("pause", pintar);
  pintar();
  document.body.append(b2);
  // se esconde al bajar para no tapar el texto y regresa al subir
  let antes = 0;
  document.body.addEventListener("scroll", () => {
    const y = Math.max(document.body.scrollTop, 0);
    if (Math.abs(y - antes) < 6) return;
    b2.classList.toggle("oculta", y > antes && y > 40);
    antes = y;
  }, { passive: true });
  await musica.play().catch(() => {}); // si el navegador no deja, queda el botón
}

// El código Rust pide "recuerdos.ron" y "fotos/...": se le entregan las versiones descifradas
function entregar({ ron, fotos }) {
  const urls = {};
  for (const [nombre, b64] of Object.entries(fotos))
    urls[nombre] = URL.createObjectURL(new Blob([Uint8Array.from(atob(b64), c => c.charCodeAt(0))], { type: "image/jpeg" }));
  const pedir = window.fetch.bind(window);
  window.fetch = (recurso, ...resto) => recurso === "recuerdos.ron" ? Promise.resolve(new Response(ron)) : pedir(recurso, ...resto);
  const poner = Element.prototype.setAttribute;
  Element.prototype.setAttribute = function (n, v) { poner.call(this, n, n === "src" && urls[v] ? urls[v] : v); };
}

app.innerHTML = `<form class="terminal candado">
  <img class="dibujo" src="dibujo.svg" alt="un principito y su rosa en un planeta">
  <p>Escribe la contraseña para viajar a nuestro planeta.</p>
  <div class="campo">
    <input type="password" id="clave" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" aria-label="contraseña" placeholder="• • •" required>
    <button type="button" class="ojo" aria-label="mostrar contraseña" aria-pressed="false">👁️</button>
  </div>
  <button class="boton">Despegar 🚀</button>
  <div class="error" role="alert"></div>
  <small class="version">v3</small>
</form>`;
const campo = app.querySelector("#clave"), ojo = app.querySelector(".ojo");

ojo.addEventListener("click", () => {
  const ver = campo.type === "password";
  campo.type = ver ? "text" : "password";
  ojo.textContent = ver ? "🙈" : "👁️";
  ojo.setAttribute("aria-label", ver ? "ocultar contraseña" : "mostrar contraseña");
  ojo.setAttribute("aria-pressed", ver);
});

// cada letra hace latir el campo y suelta estrellitas
campo.addEventListener("input", () => {
  campo.classList.remove("tecla");
  void campo.offsetWidth;
  campo.classList.add("tecla");
  const r = campo.getBoundingClientRect();
  const x = r.left + r.width / 2 + Math.min(campo.value.length * 5, r.width / 2 - 60);
  for (let i = 0; i < 5; i++) {
    const s = document.createElement("span");
    s.className = "chispa";
    s.textContent = "✦";
    s.style.cssText = `left:${x}px;top:${r.top + r.height / 2}px;color:${["#a7f3d0", "#a5f3fc", "#bfdbfe", "#fde68a"][Math.floor(Math.random() * 4)]};--dx:${Math.random() * 90 - 45}px;--dy:${-20 - Math.random() * 60}px`;
    document.body.append(s);
    setTimeout(() => s.remove(), 900);
  }
});
const forma = app.querySelector("form"), aviso = forma.querySelector(".error"), boton = forma.querySelector(".boton");
forma.addEventListener("submit", async e => {
  e.preventDefault();
  boton.disabled = true;
  aviso.textContent = "Descifrando…";
  musica.src = SILENCIO;
  musica.play().catch(() => {});
  try {
    const datos = await abrir(forma.querySelector("input").value.trim());
    entregar(datos);
    sonar(datos).catch(() => {});
    await init({ module_or_path: new URL("./pkg/aniversario_bg.wasm?v=3", import.meta.url) });
  } catch (err) {
    aviso.textContent = err.name === "OperationError" ? "Contraseña incorrecta. Inténtalo otra vez." : "No se pudo cargar. Inténtalo de nuevo.";
    boton.disabled = false;
    forma.classList.remove("mal");
    void forma.offsetWidth;
    forma.classList.add("mal");
  }
});
