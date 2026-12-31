# shukla-panchang

A `no_std`-ready Rust crate that computes Hindu luni-solar calendar
("panchangam" / పంచాంగం) quantities from first-principles astronomical
formulae: sun/moon longitude (Meeus, *Astronomical Algorithms*), Lahiri
ayanamsa, tithi, nakshatra, yoga, karana, rashi, sunrise/sunset, and the
moment a tithi/nakshatra/yoga/rashi next changes.

No ephemeris files, no external data tables, no network access — every
quantity is derived purely from a Julian Day number, so the whole engine
compiles cleanly to WebAssembly for fully client-side (no server
round-trip) calendar apps, as well as to any native target.

## తెలుగులో

ఖగోళ గణిత సూత్రాల (Meeus, *Astronomical Algorithms*) ఆధారంగా హిందూ
చాంద్రమాన-సౌరమాన పంచాంగ అంశాలను (తిథి, నక్షత్రం, యోగం, కరణం, రాశి,
సూర్యోదయ-అస్తమయాలు, లాహిరి అయనాంశ, మార్పు జరిగే క్షణం) లెక్కించే Rust
క్రేట్. బయటి ఎఫెమెరిస్ ఫైళ్లు గానీ, డేటా టేబుల్స్ గానీ, ఇంటర్నెట్ కనెక్షన్
గానీ అవసరం లేదు — ప్రతి అంకెనూ కేవలం జూలియన్ దినము (Julian Day) నుంచే
లెక్కిస్తుంది. అందుకే ఇది WebAssembly కి క్లీన్‌గా కంపైల్ అవుతుంది —
సర్వర్ అవసరం లేకుండా, పూర్తిగా బ్రౌజర్‌లోనే పనిచేసే పంచాంగ యాప్‌ల కోసం —
అలాగే ఏ native target కైనా కంపైల్ చేసుకోవచ్చు.

## API

All functions are plain `extern "C"` exports (no `wasm-bindgen`), callable
directly from `WebAssembly.instantiate` with no JS glue code required:

| Function | What it returns |
|---|---|
| `julian_day(ms)` / `jd_to_ms(jd)` | Julian Day ⇄ UTC milliseconds (`Date.getTime()`) |
| `sun_lon(jd)` / `moon_lon(jd)` | Tropical longitude of sun / moon (degrees) |
| `ayanamsa(jd)` | Lahiri ayanamsa (degrees) |
| `tithi_no(jd)` | Tithi 0..29 (0 = Śukla Pādyami, 14 = Pūrṇima, 29 = Amāvāsya) |
| `nak_no(jd)` / `yoga_no(jd)` / `rashi_at(jd)` | Nakshatra / yoga / sidereal rashi, each 0..26 or 0..11 |
| `karana_of(diff)` | Karana (60-step cycle: 4 fixed + 7 movable × 8) |
| `find_change(start_jd, kind)` | Moment (JD) the given quantity next changes |
| `sun_rise_set(noon_jd, lat, lon, tz, which)` | Local sunrise/sunset, as a fraction of the day |
| `panchang_at(jd)` | Pointer to all of the above, bundled, for one instant |
| `new_moons(start_jd, end_jd)` / `new_moons_ptr()` | New-moon instants in a range |
| `engine_version()` | Version a caller can check before trusting a given build |

## Building for WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

## Testing

```bash
cargo test
```

`tests/known_dates.rs` checks the engine's output against known
tithi/nakshatra/sunrise values for specific dates.

## License

MIT
