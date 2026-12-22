// Pide la contraseña, descifra datos.bin en el celular y arranca la página.
import init from "./pkg/aniversario.js";
const app = document.getElementById("app");

async function abrir(clave) {
  const r = await fetch("datos.bin", { cache: "no-cache" });
  if (!r.ok) throw new Error("red");
  const b = new Uint8Array(await r.arrayBuffer());
  const base = await crypto.subtle.importKey("raw", new TextEncoder().encode(clave), "PBKDF2", false, ["deriveKey"]);
  const llave = await crypto.subtle.deriveKey({ name: "PBKDF2", hash: "SHA-256", salt: b.slice(0, 16), iterations: 1_000_000 }, base, { name: "AES-GCM", length: 256 }, false, ["decrypt"]);
  const plano = await crypto.subtle.decrypt({ name: "AES-GCM", iv: b.slice(16, 28) }, llave, b.slice(28));
  return JSON.parse(new TextDecoder().decode(plano));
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
  <div class="cmd">$ cargo login</div>
  <div class="comentario">// escribe la contraseña para compilar nuestro amor</div>
  <input type="password" id="clave" autocomplete="off" autocapitalize="off" aria-label="contraseña" required>
  <button class="boton">desbloquear</button>
  <div class="error" role="alert"></div>
</form>`;
const forma = app.querySelector("form"), aviso = forma.querySelector(".error"), boton = forma.querySelector("button");
forma.addEventListener("submit", async e => {
  e.preventDefault();
  boton.disabled = true;
  aviso.textContent = "descifrando...";
  try {
    entregar(await abrir(forma.querySelector("input").value.trim()));
    await init();
  } catch (err) {
    aviso.textContent = err.name === "OperationError" ? "error: contraseña incorrecta" : "error: no se pudo cargar, intenta de nuevo";
    boton.disabled = false;
  }
});
