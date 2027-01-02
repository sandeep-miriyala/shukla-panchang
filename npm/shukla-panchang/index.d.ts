export type PanchangWasm = {
  memory: WebAssembly.Memory;
  /** Version the loader checks before trusting the build. */
  engine_version(): number;
  /** Julian Day from a UTC instant in milliseconds since 1970 (JS `Date.getTime()`). */
  julian_day(ms: number): number;
  /** JD → milliseconds since 1970 (for `new Date(ms)` in JS). */
  jd_to_ms(jd: number): number;
  /** Tropical longitude of the sun, in degrees. */
  sun_lon(jd: number): number;
  /** Tropical longitude of the moon, in degrees. */
  moon_lon(jd: number): number;
  /** Lahiri ayanamsa, in degrees. */
  ayanamsa(jd: number): number;
  /** Tithi 0..29 (0 = Śukla Pādyami, 14 = Pūrṇima, 29 = Amāvāsya). */
  tithi_no(jd: number): number;
  /** Nakshatra 0..26. */
  nak_no(jd: number): number;
  /** Yoga 0..26. */
  yoga_no(jd: number): number;
  /** Sidereal rashi (zodiac sign) 0..11. */
  rashi_at(jd: number): number;
  /** Karana (60-step cycle: 4 fixed + 7 movable × 8). */
  karana_of(diff: number): number;
  /** Moment (JD) the given quantity (`kind`: 0=tithi, 1=nakshatra, 2=yoga, 3=rashi) next changes after `startJd`. */
  find_change(startJd: number, kind: number): number;
  /** Local sunrise/sunset as a fraction of the day. `which`: 0 = sunrise, 1 = sunset. `tz` is hours from UTC (IST = 5.5). */
  sun_rise_set(noonJd: number, lat: number, lon: number, tz: number, which: number): number;
  /**
   * Bundled panchang figures for one instant. Returns a pointer into
   * `memory` to 8 consecutive f64s:
   * [sun(sidereal), moon(sidereal), diff, tithi, nakshatra, yoga, karana, next karana]
   */
  panchang_at(jd: number): number;
  /** New-moon instants between `startJd` and `endJd`; returns the count found (values at `new_moons_ptr()`). */
  new_moons(startJd: number, endJd: number): number;
  /** Pointer (byte offset into `memory`) to the array `new_moons()` just filled. */
  new_moons_ptr(): number;
  /** Paksha for a given tithi: 0 = Śukla (waxing, tithi 0..14), 1 = Kṛṣṇa (waning, tithi 15..29). */
  paksha_of(tithi: number): number;
  /** Weekday at local-noon JD `localNoonJd`: 0 = Sunday .. 6 = Saturday. */
  vaara_of(localNoonJd: number): number;
  /**
   * Rahu kalam (`kind` = 0) / Yamagandam (1) / Gulika kalam (2): divides
   * the sunrise-to-sunset span into 8 equal parts and returns a pointer
   * into `memory` to 2 consecutive f64s, `[start, end]`, local decimal
   * hours, for the part that's inauspicious on the given weekday (per the
   * commonly published convention — regional panchangams can differ
   * slightly, so cross-check locally before relying on it for scheduling
   * an important event). `sunrise`/`sunset` come from `sun_rise_set`;
   * `weekday` from `vaara_of`.
   */
  kalam_at(sunrise: number, sunset: number, weekday: number, kind: number): number;
  /**
   * Sapta-dvipa (continent/region) classification for a sankalpa mantra's
   * opening line ("జంబూద్వీపే..."), from a lat/lng — a coarse,
   * continent-level lookup, not a precise geographic boundary (dvipa
   * selection is a cultural/traditional grouping, not a measurement).
   * Returns an index 0..=7: 0 = India & South Asia, 1 = USA & Canada,
   * 2 = South America, 3 = Europe & UK, 4 = Africa,
   * 5 = Australia & New Zealand, 6 = East Asia, 7 = Middle East.
   */
  dvipa_index_of(lat: number, lon: number): number;
};

/** Loads (once; cached) and instantiates the panchang WASM engine. */
export function loadPanchangWasm(): Promise<PanchangWasm>;

/** Reads the new-moon instants (JD) `new_moons()` wrote into WASM linear memory. */
export function wasmNewMoons(w: PanchangWasm, startJd: number, endJd: number): number[];

/** Reads the `[start, end]` (local decimal hours) pointer `kalam_at()` returns. */
export function wasmKalamAt(
  w: PanchangWasm,
  sunrise: number,
  sunset: number,
  weekday: number,
  kind: number
): [number, number];
