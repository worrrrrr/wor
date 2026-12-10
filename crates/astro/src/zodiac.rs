use anyhow::{Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SunSign {
    Capricorn,
    Aquarius,
    Pisces,
    Aries,
    Taurus,
    Gemini,
    Cancer,
    Leo,
    Virgo,
    Libra,
    Scorpio,
    Sagittarius,
}

impl SunSign {
    pub fn name_en(self) -> &'static str {
        match self {
            SunSign::Capricorn => "Capricorn",
            SunSign::Aquarius => "Aquarius",
            SunSign::Pisces => "Pisces",
            SunSign::Aries => "Aries",
            SunSign::Taurus => "Taurus",
            SunSign::Gemini => "Gemini",
            SunSign::Cancer => "Cancer",
            SunSign::Leo => "Leo",
            SunSign::Virgo => "Virgo",
            SunSign::Libra => "Libra",
            SunSign::Scorpio => "Scorpio",
            SunSign::Sagittarius => "Sagittarius",
        }
    }

    pub fn name_th(self) -> &'static str {
        match self {
            SunSign::Capricorn => "ราศีมังกร",
            SunSign::Aquarius => "ราศีกุมภ์",
            SunSign::Pisces => "ราศีมีน",
            SunSign::Aries => "ราศีเมษ",
            SunSign::Taurus => "ราศีพฤษภ",
            SunSign::Gemini => "ราศีเมถุน",
            SunSign::Cancer => "ราศีกรกฎ",
            SunSign::Leo => "ราศีสิงห์",
            SunSign::Virgo => "ราศีกันย์",
            SunSign::Libra => "ราศีตุลย์",
            SunSign::Scorpio => "ราศีพิจิก",
            SunSign::Sagittarius => "ราศีธนู",
        }
    }
}

fn days_in_month(month: u32, day: u32) -> Result<()> {
    if !(1..=12).contains(&month) {
        bail!("month must be in 1..=12");
    }
    let max = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 29,
        _ => unreachable!(),
    };
    if day < 1 || day > max {
        bail!("day {day} is invalid for month {month}");
    }
    Ok(())
}

/// Western sun sign for a calendar date (tropical boundaries).
pub fn sun_sign(month: u32, day: u32) -> Result<SunSign> {
    days_in_month(month, day)?;
    Ok(match (month, day) {
        (1, 1..=19) => SunSign::Capricorn,
        (1, 20..=31) => SunSign::Aquarius,
        (2, 1..=18) => SunSign::Aquarius,
        (2, 19..=29) => SunSign::Pisces,
        (3, 1..=20) => SunSign::Pisces,
        (3, 21..=31) => SunSign::Aries,
        (4, 1..=19) => SunSign::Aries,
        (4, 20..=30) => SunSign::Taurus,
        (5, 1..=20) => SunSign::Taurus,
        (5, 21..=31) => SunSign::Gemini,
        (6, 1..=20) => SunSign::Gemini,
        (6, 21..=30) => SunSign::Cancer,
        (7, 1..=22) => SunSign::Cancer,
        (7, 23..=31) => SunSign::Leo,
        (8, 1..=22) => SunSign::Leo,
        (8, 23..=31) => SunSign::Virgo,
        (9, 1..=22) => SunSign::Virgo,
        (9, 23..=30) => SunSign::Libra,
        (10, 1..=22) => SunSign::Libra,
        (10, 23..=31) => SunSign::Scorpio,
        (11, 1..=21) => SunSign::Scorpio,
        (11, 22..=30) => SunSign::Sagittarius,
        (12, 1..=21) => SunSign::Sagittarius,
        (12, 22..=31) => SunSign::Capricorn,
        _ => bail!("invalid date {day}/{month}"),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZodiacAnimal {
    Rat,
    Ox,
    Tiger,
    Rabbit,
    Dragon,
    Snake,
    Horse,
    Goat,
    Monkey,
    Rooster,
    Dog,
    Pig,
}

impl ZodiacAnimal {
    pub fn name_en(self) -> &'static str {
        match self {
            ZodiacAnimal::Rat => "Rat",
            ZodiacAnimal::Ox => "Ox",
            ZodiacAnimal::Tiger => "Tiger",
            ZodiacAnimal::Rabbit => "Rabbit",
            ZodiacAnimal::Dragon => "Dragon",
            ZodiacAnimal::Snake => "Snake",
            ZodiacAnimal::Horse => "Horse",
            ZodiacAnimal::Goat => "Goat",
            ZodiacAnimal::Monkey => "Monkey",
            ZodiacAnimal::Rooster => "Rooster",
            ZodiacAnimal::Dog => "Dog",
            ZodiacAnimal::Pig => "Pig",
        }
    }

    pub fn name_th(self) -> &'static str {
        match self {
            ZodiacAnimal::Rat => "หนู",
            ZodiacAnimal::Ox => "วัว",
            ZodiacAnimal::Tiger => "เสือ",
            ZodiacAnimal::Rabbit => "กระต่าย",
            ZodiacAnimal::Dragon => "มังกร",
            ZodiacAnimal::Snake => "งู",
            ZodiacAnimal::Horse => "ม้า",
            ZodiacAnimal::Goat => "แพะ",
            ZodiacAnimal::Monkey => "ลิง",
            ZodiacAnimal::Rooster => "ไก่",
            ZodiacAnimal::Dog => "หมา",
            ZodiacAnimal::Pig => "หมู",
        }
    }
}

/// Chinese year animal by Gregorian year.
///
/// **Boundary:** a person born in January/early February belongs to the previous
/// lunar year. This function does not apply the Chinese New Year boundary; use it
/// for year-level questions, not for birth charts.
pub fn animal_for_year(year: i32) -> Result<ZodiacAnimal> {
    if year < 1 {
        bail!("year must be positive");
    }
    let index = ((year - 4) % 12 + 12) % 12;
    Ok(match index {
        0 => ZodiacAnimal::Rat,
        1 => ZodiacAnimal::Ox,
        2 => ZodiacAnimal::Tiger,
        3 => ZodiacAnimal::Rabbit,
        4 => ZodiacAnimal::Dragon,
        5 => ZodiacAnimal::Snake,
        6 => ZodiacAnimal::Horse,
        7 => ZodiacAnimal::Goat,
        8 => ZodiacAnimal::Monkey,
        9 => ZodiacAnimal::Rooster,
        10 => ZodiacAnimal::Dog,
        _ => ZodiacAnimal::Pig,
    })
}
