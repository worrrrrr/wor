use anyhow::{Result, bail};

use crate::positions::{BirthData, sun_longitude};

pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = ["子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥"];
pub const STEM_ELEMENTS: [&str; 10] = [
    "Wood", "Wood", "Fire", "Fire", "Earth", "Earth", "Metal", "Metal", "Water", "Water",
];
pub const BRANCH_ANIMALS: [&str; 12] = [
    "Rat", "Ox", "Tiger", "Rabbit", "Dragon", "Snake", "Horse", "Goat", "Monkey", "Rooster",
    "Dog", "Pig",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Pillar {
    pub stem: &'static str,
    pub branch: &'static str,
    pub stem_index: usize,
    pub branch_index: usize,
}

impl Pillar {
    pub fn new(stem_index: usize, branch_index: usize) -> Self {
        Self {
            stem: STEMS[stem_index % 10],
            branch: BRANCHES[branch_index % 12],
            stem_index: stem_index % 10,
            branch_index: branch_index % 12,
        }
    }

    pub fn element(&self) -> &'static str {
        STEM_ELEMENTS[self.stem_index]
    }

    pub fn yin_yang(&self) -> &'static str {
        if self.stem_index % 2 == 0 { "Yang" } else { "Yin" }
    }

    pub fn animal(&self) -> &'static str {
        BRANCH_ANIMALS[self.branch_index]
    }
}

pub fn year_pillar(effective_year: i32) -> Result<Pillar> {
    if effective_year < 1 {
        bail!("year must be positive");
    }
    let index = ((effective_year - 4) % 60 + 60) % 60;
    Ok(Pillar::new(index as usize % 10, index as usize % 12))
}

fn effective_year(data: &BirthData) -> i32 {
    // Li Chun is around 4 February; before it the previous solar year applies.
    if (data.month, data.day) < (2, 4) {
        data.year - 1
    } else {
        data.year
    }
}

/// Month branch: 0 = 寅 (starts at solar longitude 315°).
pub fn month_pillar(year_stem: usize, sun_longitude: f64) -> Pillar {
    // month_no 0 = 寅 (Li Chun, 315°); branches are offset by 2 from 子.
    let month_no = ((sun_longitude - 315.0).rem_euclid(360.0) / 30.0).floor() as usize % 12;
    let branch = (month_no + 2) % 12;
    let stem = (year_stem % 5 * 2 + 2 + month_no) % 10;
    Pillar::new(stem, branch)
}

/// Day pillar from Julian Day Number; epoch verified with 1949-10-01 = 甲子.
pub fn day_pillar(jd_ut: f64) -> Pillar {
    let jdn = (jd_ut + 0.5).floor() as i64;
    let index = ((jdn + 49).rem_euclid(60)) as usize;
    Pillar::new(index % 10, index % 12)
}

/// Hour branch: 23:00-00:59 = 子, then 丑, ...
pub fn hour_pillar(day_stem: usize, hour: u32) -> Pillar {
    let branch = (((hour + 1) / 2) % 12) as usize;
    let stem = (day_stem % 5 * 2 + branch) % 10;
    Pillar::new(stem, branch)
}

pub fn four_pillars(data: &BirthData) -> Result<[Pillar; 4]> {
    data.validate()?;
    let year = year_pillar(effective_year(data))?;
    let sun = sun_longitude(data.julian_day_tt())?;
    let month = month_pillar(year.stem_index, sun);
    let day = day_pillar(data.julian_day_ut());
    let hour = hour_pillar(day.stem_index, data.hour);
    Ok([year, month, day, hour])
}

pub fn report(data: &BirthData) -> Result<String> {
    let pillars = four_pillars(data)?;
    let labels = ["年 Year", "月 Month", "日 Day", "時 Hour"];
    let mut out = String::new();
    out.push_str("BaZi four pillars (solar-term year, Li Chun boundary)\n");
    for (label, p) in labels.iter().zip(pillars.iter()) {
        out.push_str(&format!(
            "  {label:<8} {}{}  {} {} ({})\n",
            p.stem,
            p.branch,
            p.element(),
            p.yin_yang(),
            p.animal()
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::positions::julian_day;

    #[test]
    fn day_pillar_epoch_is_jiazi() {
        let jd = julian_day(1949, 10, 1, 0.0);
        assert_eq!(day_pillar(jd), Pillar::new(0, 0));
    }
}
