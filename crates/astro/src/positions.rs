use anyhow::{Context, Result, bail};
use pleiades_backend::{EphemerisBackend, EphemerisRequest};
use pleiades_types::{CelestialBody, Instant, JulianDay, TimeScale};
use pleiades_vsop87::Vsop87Backend;

#[derive(Debug, Clone)]
pub struct BirthData {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// UTC offset in hours (e.g. +7 for Bangkok).
    pub tz_offset: f64,
    pub latitude: f64,
    pub longitude: f64,
}

impl BirthData {
    pub fn validate(&self) -> Result<()> {
        if !(1..=12).contains(&self.month) || self.day < 1 || self.day > 31 {
            bail!("invalid date {}-{}-{}", self.year, self.month, self.day);
        }
        if self.hour > 23 || self.minute > 59 {
            bail!("invalid time {}:{}", self.hour, self.minute);
        }
        if !(-90.0..=90.0).contains(&self.latitude) {
            bail!("latitude must be in [-90, 90]");
        }
        if !(-180.0..=180.0).contains(&self.longitude) {
            bail!("longitude must be in [-180, 180]");
        }
        Ok(())
    }

    /// Parse `YYYY-MM-DD`, `HH:MM`, timezone, latitude, longitude.
    pub fn parse(date: &str, time: &str, tz_offset: f64, latitude: f64, longitude: f64) -> Result<Self> {
        let mut d = date.split('-');
        let year: i32 = d.next().unwrap_or("").parse()?;
        let month: u32 = d.next().unwrap_or("").parse()?;
        let day: u32 = d.next().unwrap_or("").parse()?;
        if d.next().is_some() {
            bail!("date must be YYYY-MM-DD");
        }
        let mut t = time.split(':');
        let hour: u32 = t.next().unwrap_or("").parse()?;
        let minute: u32 = t.next().unwrap_or("0").parse()?;
        let data = Self { year, month, day, hour, minute, tz_offset, latitude, longitude };
        data.validate()?;
        Ok(data)
    }

    /// Julian day in UT for the local civil time.
    pub fn julian_day_ut(&self) -> f64 {
        let local_hour = self.hour as f64 + self.minute as f64 / 60.0;
        julian_day(self.year, self.month, self.day, local_hour - self.tz_offset)
    }

    pub fn julian_day_tt(&self) -> f64 {
        self.julian_day_ut() + delta_t_seconds(self.year) / 86_400.0
    }
}

/// Gregorian calendar to Julian Day (UT). `hour` is a fractional UT hour.
pub fn julian_day(year: i32, month: u32, day: u32, hour: f64) -> f64 {
    let (y, m) = if month <= 2 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor()
        + (30.6001 * (m as f64 + 1.0)).floor()
        + day as f64
        + b
        - 1524.5
        + hour / 24.0
}

/// Polynomial approximation of Delta T (TT - UT) in seconds.
pub fn delta_t_seconds(year: i32) -> f64 {
    let t = (year as f64 - 2000.0) / 100.0;
    if (2005..=2050).contains(&year) {
        62.92 + 0.32217 * (year as f64 - 2000.0) + 0.005589 * (year as f64 - 2000.0).powi(2)
    } else if (1900..2005).contains(&year) {
        -2.79 + 1.494119 * t - 0.0598939 * t * t + 0.0061966 * t.powi(3) - 0.000197 * t.powi(4)
    } else {
        69.0
    }
}

/// Low-precision lunar longitude (Meeus ch. 47, truncated). About 0.3 degrees.
pub fn moon_longitude(jd_tt: f64) -> f64 {
    let d = jd_tt - 2_451_545.0;
    let l = 218.316 + 13.176396 * d;
    let m = 134.963 + 13.064993 * d;
    (l + 6.289 * m.to_radians().sin()).rem_euclid(360.0)
}

#[derive(Debug, Clone)]
pub struct Placement {
    pub body: &'static str,
    pub longitude: f64,
    pub retrograde: bool,
}

const BODIES: [(&str, CelestialBody); 9] = [
    ("Sun", CelestialBody::Sun),
    ("Mercury", CelestialBody::Mercury),
    ("Venus", CelestialBody::Venus),
    ("Mars", CelestialBody::Mars),
    ("Jupiter", CelestialBody::Jupiter),
    ("Saturn", CelestialBody::Saturn),
    ("Uranus", CelestialBody::Uranus),
    ("Neptune", CelestialBody::Neptune),
    ("Pluto", CelestialBody::Pluto),
];

fn tropical_longitude(backend: &Vsop87Backend, body: CelestialBody, jd_tt: f64) -> Result<f64> {
    let request = EphemerisRequest::new(
        body.clone(),
        Instant::new(JulianDay::from_days(jd_tt), TimeScale::Tt),
    );
    let position = backend
        .position(&request)
        .with_context(|| format!("ephemeris failed for {body:?}"))?;
    let ecliptic = position
        .ecliptic
        .ok_or_else(|| anyhow::anyhow!("no ecliptic coordinates for {body:?}"))?;
    Ok(ecliptic.longitude.degrees())
}

/// Tropical geocentric longitudes for Sun, Moon and the major planets.
pub fn placements(data: &BirthData) -> Result<Vec<Placement>> {
    data.validate()?;
    let jd_tt = data.julian_day_tt();
    let backend = Vsop87Backend::new();
    let mut out = Vec::new();
    out.push(Placement {
        body: "Moon",
        longitude: moon_longitude(jd_tt),
        retrograde: false,
    });
    for (name, body) in BODIES {
        let longitude = tropical_longitude(&backend, body.clone(), jd_tt)?;
        let next = tropical_longitude(&backend, body, jd_tt + 1.0)?;
        let retrograde = matches!(name, "Mercury" | "Venus" | "Mars" | "Jupiter" | "Saturn" | "Uranus" | "Neptune" | "Pluto")
            && ((next - longitude + 360.0) % 360.0) > 180.0;
        out.push(Placement { body: name, longitude, retrograde });
    }
    Ok(out)
}

pub fn sun_longitude(jd_tt: f64) -> Result<f64> {
    let backend = Vsop87Backend::new();
    tropical_longitude(&backend, CelestialBody::Sun, jd_tt)
}
