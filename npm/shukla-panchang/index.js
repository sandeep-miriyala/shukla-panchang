// వాజసనేయీ సంధ్యావందనం పంచాంగ engine — WASM loader.
//
// Works unmodified in Node.js (reads the .wasm file from disk) and in a
// browser/bundler environment (fetches it as a relative asset). The engine
// itself exposes plain `extern "C"` exports — no wasm-bindgen glue needed.

const EXPECTED_VERSION = 3;
const WASM_URL = new URL("./vs_panchang.wasm", import.meta.url);

/** @type {Promise<import('./index.d.ts').PanchangWasm> | null} */
let wasmPromise = null;

/**
 * Loads (once; cached) and instantiates the panchang WASM engine.
 * @returns {Promise<import('./index.d.ts').PanchangWasm>}
 */
export function loadPanchangWasm() {
  if (!wasmPromise) {
    wasmPromise = instantiate().then((exports) => {
      if (exports.engine_version() !== EXPECTED_VERSION) {
        wasmPromise = null;
        throw new Error(
          `shukla-panchang: unexpected engine_version ` +
            `(got ${exports.engine_version()}, expected ${EXPECTED_VERSION}) — ` +
            `the .wasm file and this JS loader are out of sync.`,
        );
      }
      return exports;
    });
    wasmPromise.catch(() => {
      wasmPromise = null;
    });
  }
  return wasmPromise;
}

async function instantiate() {
  let bytes;
  if (typeof fetch === "function" && typeof window !== "undefined") {
    // Browser / edge runtime: fetch relative to this module's own URL so
    // bundlers that copy the .wasm file alongside the JS still resolve it.
    const res = await fetch(WASM_URL);
    if (!res.ok) {
      throw new Error(`shukla-panchang: failed to fetch ${WASM_URL} (${res.status})`);
    }
    bytes = await res.arrayBuffer();
  } else {
    // Node.js (or any CommonJS-free server runtime with fs/promises).
    const { readFile } = await import("node:fs/promises");
    bytes = await readFile(WASM_URL);
  }
  const { instance } = await WebAssembly.instantiate(bytes);
  return /** @type {import('./index.d.ts').PanchangWasm} */ (instance.exports);
}

/**
 * Reads the new-moon instants `new_moons()` wrote into WASM linear memory.
 * @param {import('./index.d.ts').PanchangWasm} w
 * @param {number} startJd
 * @param {number} endJd
 * @returns {number[]}
 */
export function wasmNewMoons(w, startJd, endJd) {
  const n = w.new_moons(startJd, endJd);
  const p = w.new_moons_ptr() / 8;
  return Array.from(new Float64Array(w.memory.buffer).slice(p, p + n));
}

/**
 * Reads the `[start, end]` (local decimal hours) pointer `kalam_at()`
 * returns — Rahu kalam (kind=0) / Yamagandam (1) / Gulika kalam (2).
 * @param {import('./index.d.ts').PanchangWasm} w
 * @param {number} sunrise
 * @param {number} sunset
 * @param {number} weekday
 * @param {number} kind
 * @returns {[number, number]}
 */
export function wasmKalamAt(w, sunrise, sunset, weekday, kind) {
  const p = w.kalam_at(sunrise, sunset, weekday, kind) / 8;
  const out = new Float64Array(w.memory.buffer).slice(p, p + 2);
  return [out[0], out[1]];
}
