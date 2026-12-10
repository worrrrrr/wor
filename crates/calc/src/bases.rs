use anyhow::{Result, bail};
use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::Zero;

fn digit_value(c: char) -> Option<u32> {
    c.to_digit(36)
}

/// Parse a number written in `base` (2-36), case-insensitive.
pub fn parse_in_base(text: &str, base: u32) -> Result<BigUint> {
    if !(2..=36).contains(&base) {
        bail!("base must be in 2..=36, got {base}");
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        bail!("empty number");
    }
    let mut value = BigUint::zero();
    for c in trimmed.chars() {
        let d = digit_value(c).ok_or_else(|| anyhow::anyhow!("invalid digit '{c}'"))?;
        if d >= base {
            bail!("digit '{c}' is not valid in base {base}");
        }
        value = value * base + d;
    }
    Ok(value)
}

/// Render a number in `base` (2-36), lowercase digits.
pub fn to_base(mut value: BigUint, base: u32) -> String {
    if !(2..=36).contains(&base) {
        return String::new();
    }
    if value.is_zero() {
        return "0".to_string();
    }
    let b = BigUint::from(base);
    let mut digits = Vec::new();
    while !value.is_zero() {
        let (q, r) = value.div_rem(&b);
        let d = r.to_u32_digits().first().copied().unwrap_or(0);
        digits.push(std::char::from_digit(d, base).unwrap_or('?'));
        value = q;
    }
    digits.iter().rev().collect()
}

pub fn round_trip(text: &str, base: u32) -> Result<String> {
    let value = parse_in_base(text, base)?;
    Ok(to_base(value, base))
}
