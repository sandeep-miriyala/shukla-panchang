# shukla-panchang

A `no_std`-ready Rust crate that computes Hindu luni-solar calendar
("panchangam" / పంచాంగం) quantities from first-principles astronomical
formulae: sun/moon longitude (Meeus, *Astronomical Algorithms*), Lahiri
ayanamsa, tithi, nakshatra, yoga, karana, rashi, paksha, weekday, sunrise/sunset,
Rahu kalam / Yamagandam / Gulika kalam, a sapta-dvipa (continent/region)
classification for sankalpa mantras, and the moment a
tithi/nakshatra/yoga/rashi next changes.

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

పక్షం (శుక్ల/కృష్ణ), వారం (ఆది..శని), మరియు రాహు కాలం, యమగండం, గుళిక కాలం
(సూర్యోదయ-అస్తమయాలను 8 భాగాలుగా విభజించే సంప్రదాయ పద్ధతిలో) కూడా ఇప్పుడు
లెక్కించవచ్చు. ఈ మూడు కాలాలు ప్రాంతాన్ని బట్టి స్వల్పంగా మారొచ్చు కాబట్టి,
ముఖ్యమైన కార్యాలకు స్థానిక పంచాంగంతో సరిచూసుకోవడం మంచిది.

సంకల్ప వాక్యంలో చెప్పే "జంబూద్వీపే, భరతవర్షే..." వంటి పంక్తికి, వాడుకరి
ఉన్న lat/lng ఆధారంగా సప్త ద్వీపాలలో (భారత్, అమెరికా, యూరప్ మొ.) ఏది
సరిపోతుందో కూడా ఈ ఇంజనే చెబుతుంది — `dvipa_index_of`.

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
| `paksha_of(tithi)` | 0 = Śukla paksha (waxing), 1 = Kṛṣṇa paksha (waning) |
| `vaara_of(local_noon_jd)` | Weekday, 0 = Sunday .. 6 = Saturday |
| `kalam_at(sunrise, sunset, weekday, kind)` | Pointer to `[start, end]` local hours for Rahu kalam (kind=0) / Yamagandam (1) / Gulika kalam (2) |
| `dvipa_index_of(lat, lon)` | Sapta-dvipa (continent/region) index 0..=7 for a sankalpa mantra's opening line |
| `engine_version()` | Version a caller can check before trusting a given build |

`kalam_at` divides the sunrise-to-sunset span into 8 equal parts and looks up
which part is inauspicious for the given weekday, following the commonly
published convention. Regional panchangams can differ slightly in this
convention, so cross-check against a local panchangam before relying on it
for scheduling an important event.

`dvipa_index_of` is a coarse, continent-level lat/lng classification (not a
precise geographic boundary — dvipa selection is a cultural/traditional
grouping) returning an index into this fixed list: 0 = India & South Asia,
1 = USA & Canada, 2 = South America, 3 = Europe & UK, 4 = Africa,
5 = Australia & New Zealand, 6 = East Asia, 7 = Middle East. The caller
supplies the display text (region name and sankalpa phrase) for each index;
this function only picks which one applies.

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
