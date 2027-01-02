//! తెలిసిన తేదీలతో పరీక్షలు (హైదరాబాద్, IST).
//! కొత్త పండుగ నియమం / సూత్రం మార్చినప్పుడు ఇవి పాస్ అవ్వాలి: `cargo test`

use vs_panchang::*;

/// IST తేదీ-సమయం → JD
fn ist(y: i32, m: u32, d: u32, h: f64) -> f64 {
    // days from civil (Howard Hinnant), UTC midnight
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 as i32 + 2) / 5 + d as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = (era * 146_097 + doe - 719_468) as f64;
    julian_day((days * 24.0 + h - 5.5) * 3_600_000.0)
}

#[test]
fn yajnavalkya_jayanti_2026_is_19_november() {
    // కార్తీక శుక్ల దశమి: 19 నవంబర్ మధ్యాహ్నం దశమి (index 9)
    assert_eq!(tithi_no(ist(2026, 11, 19, 12.0)), 9.0);
    // ఉదయం ఇంకా నవమి, కాబట్టి ఉదయ నియమం 20 అని తప్పుగా చెబుతుంది
    assert_eq!(tithi_no(ist(2026, 11, 19, 6.3)), 8.0);
    // 20 మధ్యాహ్నం దశమి కాదు
    assert_ne!(tithi_no(ist(2026, 11, 20, 12.0)), 9.0);
}

#[test]
fn karthika_purnima_2026() {
    // 24 నవంబర్ 2026 ఉదయం పూర్ణిమ (index 14)
    assert_eq!(tithi_no(ist(2026, 11, 24, 6.4)), 14.0);
}

#[test]
fn sunrise_hyderabad_in_range() {
    let noon = ist(2026, 11, 19, 12.0);
    let sr = sun_rise_set(noon, 17.385, 78.486, 5.5, 0);
    let ss = sun_rise_set(noon, 17.385, 78.486, 5.5, 1);
    assert!((6.2..6.5).contains(&sr), "sunrise {sr}");
    assert!((17.6..17.9).contains(&ss), "sunset {ss}");
}

#[test]
fn tithi_change_is_after_start_and_within_two_days() {
    let start = ist(2026, 11, 19, 6.3);
    let end = find_change(start, 0);
    assert!(end > start && end - start < 2.0);
    assert_ne!(tithi_no(end + 1e-6), tithi_no(start));
}

#[test]
fn new_moons_are_about_29_5_days_apart() {
    let n = new_moons(ist(2026, 1, 1, 0.0), ist(2027, 1, 1, 0.0)) as usize;
    assert!((12..=13).contains(&n));
    let p = new_moons_ptr();
    let v: Vec<f64> = (0..n).map(|i| unsafe { *p.add(i) }).collect();
    for w in v.windows(2) {
        let gap = w[1] - w[0];
        assert!((29.2..29.9).contains(&gap), "gap {gap}");
    }
}

#[test]
fn karana_cycle_fixed_points() {
    assert_eq!(karana_of(0.5), 10.0); // కింస్తుఘ్న
    assert_eq!(karana_of(57.0 * 6.0 + 1.0), 7.0); // శకుని
    assert_eq!(karana_of(59.0 * 6.0 + 1.0), 9.0); // నాగ
}

#[test]
fn vaara_matches_known_weekdays() {
    // JD 2451545.0 (2000-01-01 12:00 TT) is a known, well-documented Saturday.
    assert_eq!(vaara_of(2_451_545.0), 6);
    // 19 November 2026 is a Thursday.
    assert_eq!(vaara_of(ist(2026, 11, 19, 12.0)), 4);
    // 24 November 2026 is a Tuesday.
    assert_eq!(vaara_of(ist(2026, 11, 24, 12.0)), 2);
    // Consecutive civil days must cycle 0..6.
    let d0 = vaara_of(ist(2026, 11, 19, 12.0));
    let d1 = vaara_of(ist(2026, 11, 20, 12.0));
    assert_eq!((d0 + 1) % 7, d1);
}

#[test]
fn paksha_matches_tithi_half() {
    assert_eq!(paksha_of(0.0), 0); // శుక్ల పాడ్యమి
    assert_eq!(paksha_of(14.0), 0); // పూర్ణిమకు ముందు తిథి, ఇంకా శుక్ల పక్షం
    assert_eq!(paksha_of(15.0), 1); // కృష్ణ పాడ్యమి
    assert_eq!(paksha_of(29.0), 1); // అమావాస్యకు ముందు తిథి
    // 24 నవంబర్ 2026 ఉదయం పూర్ణిమ (తిథి 14) → ఇంకా శుక్ల పక్షం.
    assert_eq!(paksha_of(tithi_no(ist(2026, 11, 24, 6.4))), 0);
}

#[test]
fn kalam_windows_are_one_eighth_of_daylight_and_in_range() {
    let noon = ist(2026, 11, 19, 12.0);
    let sr = sun_rise_set(noon, 17.385, 78.486, 5.5, 0);
    let ss = sun_rise_set(noon, 17.385, 78.486, 5.5, 1);
    let wd = vaara_of(noon); // 19 నవంబర్ 2026 = గురువారం (4)
    assert_eq!(wd, 4);

    for kind in 0..3u32 {
        let p = kalam_at(sr, ss, wd, kind);
        let (start, end) = unsafe { (*p, *p.add(1)) };
        assert!(start >= sr && end <= ss, "kind {kind}: {start}..{end} not within {sr}..{ss}");
        let eighth = (ss - sr) / 8.0;
        assert!((end - start - eighth).abs() < 1e-9);
    }

    // గురువారం: రాహు కాలం 6వ భాగం, యమగండం 1వ భాగం, గుళిక కాలం 3వ భాగం.
    let eighth = (ss - sr) / 8.0;
    let rahu = unsafe { *kalam_at(sr, ss, wd, 0) };
    let yama = unsafe { *kalam_at(sr, ss, wd, 1) };
    let gulika = unsafe { *kalam_at(sr, ss, wd, 2) };
    assert!((rahu - (sr + 5.0 * eighth)).abs() < 1e-9);
    assert!((yama - sr).abs() < 1e-9);
    assert!((gulika - (sr + 2.0 * eighth)).abs() < 1e-9);
}

#[test]
fn dvipa_index_matches_known_places() {
    // హైదరాబాద్ — భారత్ & దక్షిణాసియా
    assert_eq!(dvipa_index_of(17.385, 78.486), 0);
    // న్యూయార్క్ — అమెరికా & కెనడా
    assert_eq!(dvipa_index_of(40.7128, -74.0060), 1);
    // సావో పాలో — దక్షిణ అమెరికా
    assert_eq!(dvipa_index_of(-23.55, -46.63), 2);
    // లండన్ — యూరప్ & UK
    assert_eq!(dvipa_index_of(51.5074, -0.1278), 3);
    // జొహన్నెస్‌బర్గ్ — ఆఫ్రికా
    assert_eq!(dvipa_index_of(-26.2041, 28.0473), 4);
    // సిడ్నీ — ఆస్ట్రేలియా & న్యూజీలాండ్
    assert_eq!(dvipa_index_of(-33.8688, 151.2093), 5);
    // టోక్యో — తూర్పు ఆసియా
    assert_eq!(dvipa_index_of(35.6762, 139.6503), 6);
    // దుబాయ్ — మధ్యప్రాచ్యం, విశాల ఆసియా పరిధి కన్నా ముందే సరిపోలాలి
    assert_eq!(dvipa_index_of(25.2048, 55.2708), 7);
    // తెలియని మధ్య సముద్రం (దక్షిణ పసిఫిక్) — సంప్రదాయ default (0)కి పడిపోవాలి
    assert_eq!(dvipa_index_of(-40.0, -150.0), 0);
}
