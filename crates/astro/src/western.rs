use anyhow::Result;

use crate::positions::{BirthData, Placement, placements};

pub const SIGNS: [&str; 12] = [
    "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo", "Libra", "Scorpio",
    "Sagittarius", "Capricorn", "Aquarius", "Pisces",
];

pub fn sign_index(longitude: f64) -> usize {
    (longitude.rem_euclid(360.0) / 30.0).floor() as usize % 12
}

pub fn sign_name(longitude: f64) -> &'static str {
    SIGNS[sign_index(longitude)]
}

pub fn degree_in_sign(longitude: f64) -> f64 {
    longitude.rem_euclid(30.0)
}

pub fn format_dms(longitude: f64) -> String {
    let deg = longitude.rem_euclid(30.0);
    let mut d = deg.floor() as u32;
    let mut m = ((deg - d as f64) * 60.0).floor() as u32;
    let mut s = (((deg - d as f64) * 60.0 - m as f64) * 60.0).round() as u32;
    if s >= 60 { s -= 60; m += 1; }
    if m >= 60 { m -= 60; d += 1; }
    format!("{d}°{m:02}'{s:02}\"")
}

/// Whole-sign ascendant (approximate; uses mean sidereal time and mean obliquity).
pub fn ascendant(data: &BirthData) -> f64 {
    let jd = data.julian_day_ut();
    let t = (jd - 2_451_545.0) / 36_525.0;
    let gmst = 280.46061837
        + 360.98564736629 * (jd - 2_451_545.0)
        + 0.000387933 * t * t
        - t * t * t / 38_710_000.0;
    let lst = (gmst + data.longitude).rem_euclid(360.0).to_radians();
    let eps = (23.439291 - 0.0130042 * t).to_radians();
    let lat = data.latitude.to_radians();
    let asc = lst
        .cos()
        .atan2(-(lst.sin() * eps.cos() + lat.tan() * eps.sin()));
    asc.to_degrees().rem_euclid(360.0)
}

#[derive(Debug, Clone)]
pub struct Aspect {
    pub a: &'static str,
    pub b: &'static str,
    pub kind: &'static str,
    pub orb: f64,
}

pub fn aspects(placements: &[Placement]) -> Vec<Aspect> {
    const KINDS: [(&str, f64, f64); 5] = [
        ("conjunction", 0.0, 8.0),
        ("opposition", 180.0, 8.0),
        ("trine", 120.0, 7.0),
        ("square", 90.0, 7.0),
        ("sextile", 60.0, 5.0),
    ];
    let mut out = Vec::new();
    for i in 0..placements.len() {
        for j in i + 1..placements.len() {
            let a = &placements[i];
            let b = &placements[j];
            let mut sep = (a.longitude - b.longitude).abs() % 360.0;
            if sep > 180.0 {
                sep = 360.0 - sep;
            }
            for (kind, angle, orb) in KINDS {
                let diff = (sep - angle).abs();
                if diff <= orb {
                    out.push(Aspect { a: a.body, b: b.body, kind, orb: diff });
                }
            }
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct WesternChart {
    pub placements: Vec<Placement>,
    pub ascendant: f64,
    pub houses: Vec<(usize, &'static str, Vec<String>)>,
    pub aspects: Vec<Aspect>,
}

pub fn chart(data: &BirthData) -> Result<WesternChart> {
    let placements = placements(data)?;
    let asc = ascendant(data);
    let asc_sign = sign_index(asc);
    let mut houses: Vec<(usize, &'static str, Vec<String>)> = (0..12)
        .map(|i| {
            let sign = SIGNS[(asc_sign + i) % 12];
            (i + 1, sign, Vec::new())
        })
        .collect();
    for p in &placements {
        let house = (sign_index(p.longitude) + 12 - asc_sign) % 12;
        houses[house].2.push(p.body.to_string());
    }
    Ok(WesternChart {
        aspects: aspects(&placements),
        placements,
        ascendant: asc,
        houses,
    })
}

pub fn report(data: &BirthData) -> Result<String> {
    let chart = chart(data)?;
    let mut out = String::new();
    out.push_str("Western natal chart (tropical, whole-sign houses)\n");
    out.push_str(&format!(
        "Ascendant: {} {}\n",
        format_dms(chart.ascendant),
        sign_name(chart.ascendant)
    ));
    for p in &chart.placements {
        out.push_str(&format!(
            "  {:<8} {:>10} {:<12} {}\n",
            p.body,
            format_dms(p.longitude),
            sign_name(p.longitude),
            if p.retrograde { "R" } else { "" }
        ));
    }
    out.push_str("Houses (whole sign):\n");
    for (n, sign, bodies) in &chart.houses {
        out.push_str(&format!(
            "  {n:>2}. {:<12} {}\n",
            sign,
            bodies.join(", ")
        ));
    }
    out.push_str("Aspects:\n");
    for a in &chart.aspects {
        out.push_str(&format!(
            "  {} {} {} (orb {:.1}°)\n",
            a.a, a.kind, a.b, a.orb
        ));
    }
    Ok(out)
}
