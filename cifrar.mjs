// Junta privado/recuerdos.ron y privado/fotos/ en docs/datos.bin, cifrado con AES-GCM.
// Si existe privado/cancion.mp3 (o .m4a, .ogg) también cifra docs/cancion.bin.
// Uso: CLAVE='tu contraseña' node cifrar.mjs
import { existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
const clave = process.env.CLAVE;
if (!clave) throw new Error("falta CLAVE");
const fotos = {};
for (const f of readdirSync("privado/fotos")) fotos["fotos/" + f] = readFileSync("privado/fotos/" + f).toString("base64");
const TIPOS = { mp3: "audio/mpeg", m4a: "audio/mp4", ogg: "audio/ogg" };
const ext = Object.keys(TIPOS).find(e => existsSync("privado/cancion." + e));
const datos = new TextEncoder().encode(JSON.stringify({ ron: readFileSync("privado/recuerdos.ron", "utf8"), fotos, cancion: ext && TIPOS[ext] }));
const sal = crypto.getRandomValues(new Uint8Array(16)), iv = crypto.getRandomValues(new Uint8Array(12));
const base = await crypto.subtle.importKey("raw", new TextEncoder().encode(clave), "PBKDF2", false, ["deriveKey"]);
const llave = await crypto.subtle.deriveKey({ name: "PBKDF2", hash: "SHA-256", salt: sal, iterations: 1_000_000 }, base, { name: "AES-GCM", length: 256 }, false, ["encrypt"]);
const cifrado = new Uint8Array(await crypto.subtle.encrypt({ name: "AES-GCM", iv }, llave, datos));
writeFileSync("docs/datos.bin", Buffer.concat([sal, iv, cifrado]));
console.log("docs/datos.bin listo:", Object.keys(fotos).length, "fotos");
if (ext) {
  const iv2 = crypto.getRandomValues(new Uint8Array(12));
  const audio = new Uint8Array(await crypto.subtle.encrypt({ name: "AES-GCM", iv: iv2 }, llave, readFileSync("privado/cancion." + ext)));
  writeFileSync("docs/cancion.bin", Buffer.concat([iv2, audio]));
  console.log("docs/cancion.bin listo");
} else rmSync("docs/cancion.bin", { force: true });
