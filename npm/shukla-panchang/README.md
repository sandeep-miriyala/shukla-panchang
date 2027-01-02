# shukla-panchang

A Hindu luni-solar calendar ("panchangam" / పంచాంగం) engine, precompiled
to WebAssembly — computes tithi, nakshatra, yoga, karana, rashi, paksha,
weekday, sunrise/sunset, Rahu kalam/Yamagandam/Gulika kalam, a sapta-dvipa
(region) lookup for sankalpa mantras, Lahiri ayanamsa, and the moment each
of those next changes, from first-principles astronomical formulae
(Meeus, *Astronomical Algorithms*). No server round-trip, no native
dependencies, no ephemeris data files — just a `.wasm` file and a small JS
loader.

The Rust source is published separately as the
[`shukla-panchang`](https://crates.io/crates/shukla-panchang) crate on
crates.io.

## తెలుగులో

హిందూ చాంద్రమాన-సౌరమాన పంచాంగాన్ని (తిథి, నక్షత్రం, యోగం, కరణం, రాశి,
పక్షం, వారం, సూర్యోదయ-అస్తమయాలు, రాహు కాలం/యమగండం/గుళిక కాలం, సంకల్ప
వాక్యం కోసం సప్త ద్వీప వర్గీకరణ, లాహిరి అయనాంశ, మార్పు జరిగే క్షణం) ఖగోళ
సూత్రాల ఆధారంగా లెక్కించే WebAssembly ఇంజన్ ఇది. సర్వర్ అవసరం లేదు,
native డిపెండెన్సీలు లేవు, ఎఫెమెరిస్ డేటా ఫైళ్లు కూడా అవసరం లేదు —
కేవలం `.wasm` ఫైలు + చిన్న JS లోడర్ చాలు.

## Install

```bash
npm install shukla-panchang
```

## Usage

```js
import { loadPanchangWasm, wasmKalamAt } from "shukla-panchang";

const w = await loadPanchangWasm();

const jd = w.julian_day(Date.now());
console.log("తిథి:", w.tithi_no(jd));     // 0..29
console.log("నక్షత్రం:", w.nak_no(jd));    // 0..26
console.log("యోగం:", w.yoga_no(jd));       // 0..26
console.log("పక్షం:", w.paksha_of(w.tithi_no(jd))); // 0 = శుక్ల, 1 = కృష్ణ

// Hyderabad: lat 17.385, lon 78.4867, IST = UTC+5.5
const noonJd = Math.floor(jd) + 0.5 - 5.5 / 24; // local noon for this JD's civil day
const sunrise = w.sun_rise_set(noonJd, 17.385, 78.4867, 5.5, 0);
const sunset = w.sun_rise_set(noonJd, 17.385, 78.4867, 5.5, 1);
const weekday = w.vaara_of(noonJd); // 0 = ఆది .. 6 = శని

const [rahuStart, rahuEnd] = wasmKalamAt(w, sunrise, sunset, weekday, 0); // రాహు కాలం
console.log("రాహు కాలం:", rahuStart.toFixed(2), "-", rahuEnd.toFixed(2));

// సంకల్ప వాక్యం కోసం ద్వీప వర్గీకరణ (0 = భారత్ & దక్షిణాసియా, ...)
console.log("దీవి index:", w.dvipa_index_of(17.385, 78.4867));
```

Works in Node.js (reads the `.wasm` file from disk) and in a
browser/bundler build (fetches it relative to the module) with the same
import — see `index.js`. If your bundler doesn't automatically copy
`.wasm` files that are only referenced via `new URL(...)`, add
`shukla-panchang/vs_panchang.wasm` as a static asset.

All exported functions are plain numbers (f64/u32) — there's no
`wasm-bindgen` glue, so the whole API surface is in `index.d.ts`.
`wasmNewMoons` and `wasmKalamAt` are the only two helpers in `index.js`
itself, since those are the functions that hand back a raw memory
pointer rather than a plain number.

## License

MIT
