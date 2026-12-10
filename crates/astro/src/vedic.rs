use anyhow::Result;

use crate::positions::{BirthData, placements};
use crate::western::{format_dms, sign_index};

pub const NAKSHATRAS: [&str; 27] = [
    "Ashwini", "Bharani", "Krittika", "Rohini", "Mrigashira", "Ardra",
    "Punarvasu", "Pushya", "Ashlesha", "Magha", "Purva Phalguni",
    "Uttara Phalguni", "Hasta", "Chitra", "Swati", "Vishakha", "Anuradha",
    "Jyeshtha", "Mula", "Purva Ashadha", "Uttara Ashadha", "Shravana",
    "Dhanishta", "Shatabhisha", "Purva Bhadrapada", "Uttara Bhadrapada",
    "Revati",
];

pub fn ayanamsa(year: i32) -> f64 {
    // Lahiri approximation: ~23.85° at 2000, precessing ~50.3\"/year.
    23.85 + 0.01397 * (year as f64 - 2000.0)
}

#[derive(Debug, Clone)]
pub struct VedicPlacement {
    pub body: &'static str,
    pub sidereal: f64,
    pub nakshatra: &'static str,
    pub pada: u8,
}

pub fn placements_sidereal(data: &BirthData) -> Result<Vec<VedicPlacement>> {
    let ayan = ayanamsa(data.year);
    Ok(placements(data)?
        .into_iter()
        .map(|p| {
            let sidereal = (p.longitude - ayan).rem_euclid(360.0);
            let nak = (sidereal / (360.0 / 27.0)).floor() as usize % 27;
            let pada = ((sidereal % (360.0 / 27.0)) / (360.0 / 108.0)).floor() as u8 + 1;
            VedicPlacement { body: p.body, sidereal, nakshatra: NAKSHATRAS[nak], pada }
        })
        .collect())
}

pub fn report(data: &BirthData) -> Result<String> {
    let ayan = ayanamsa(data.year);
    let mut out = String::new();
    out.push_str(&format!("Vedic chart (Lahiri ayanamsa {ayan:.2}°)\n"));
    for p in placements_sidereal(data)? {
        let sign = crate::western::SIGNS[sign_index(p.sidereal)];
        out.push_str(&format!(
            "  {:<8} {} {:<12} {:<16} pada {}\n",
            p.body,
            format_dms(p.sidereal),
            sign,
            p.nakshatra,
            p.pada
        ));
    }
    Ok(out)
}
