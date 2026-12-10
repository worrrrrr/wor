use anyhow::{Result, bail};

/// Two's-complement binary of `value` in `width` bits.
pub fn to_bits(value: i64, width: u32) -> Result<String> {
    if !(1..=64).contains(&width) {
        bail!("width must be in 1..=64");
    }
    let min = -(1i128 << (width - 1));
    let max = (1i128 << (width - 1)) - 1;
    if (value as i128) < min || (value as i128) > max {
        bail!("{value} does not fit in {width} signed bits");
    }
    let mask = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    let unsigned = (value as u64) & mask;
    Ok(format!("{unsigned:0width$b}", width = width as usize))
}

/// Interpret a binary string as two's complement; the length is the width.
pub fn from_bits(bits: &str) -> Result<i64> {
    let bits = bits.trim();
    if bits.is_empty() || bits.len() > 64 || !bits.chars().all(|c| c == '0' || c == '1') {
        bail!("expected 1..=64 binary digits");
    }
    let unsigned = u64::from_str_radix(bits, 2)?;
    if bits.len() == 64 {
        return Ok(unsigned as i64);
    }
    let sign_bit = 1u64 << (bits.len() - 1);
    if unsigned & sign_bit != 0 {
        Ok((unsigned as i128 - (1i128 << bits.len())) as i64)
    } else {
        Ok(unsigned as i64)
    }
}

pub fn to_hex(value: i64, width: u32) -> Result<String> {
    let binary = to_bits(value, width)?;
    let unsigned = u64::from_str_radix(&binary, 2)?;
    let digits = width.div_ceil(4) as usize;
    Ok(format!("{unsigned:0digits$x}"))
}

/// Amdahl's law: speedup from improving a fraction of the workload.
pub fn amdahl(improved_fraction: f64, part_speedup: f64) -> Result<f64> {
    if !(0.0..=1.0).contains(&improved_fraction) {
        bail!("improved fraction must be in [0, 1]");
    }
    if part_speedup <= 0.0 {
        bail!("part speedup must be > 0");
    }
    Ok(1.0 / ((1.0 - improved_fraction) + improved_fraction / part_speedup))
}

pub fn cpi(total_cycles: u64, instructions: u64) -> Result<f64> {
    if instructions == 0 {
        bail!("instruction count must be > 0");
    }
    Ok(total_cycles as f64 / instructions as f64)
}

pub fn mips(instructions: u64, seconds: f64) -> Result<f64> {
    if seconds <= 0.0 {
        bail!("seconds must be > 0");
    }
    Ok(instructions as f64 / seconds / 1_000_000.0)
}

/// Parse `1 MiB`, `512 MB`, `10GB` (binary = 1024, decimal = 1000).
pub fn parse_size(text: &str) -> Result<u64> {
    let trimmed = text.trim();
    let split = trimmed
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(trimmed.len());
    let (number, unit) = trimmed.split_at(split);
    let number: f64 = number
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid size number '{number}'"))?;
    if number < 0.0 {
        bail!("size must be non-negative");
    }
    let unit = unit.trim().to_lowercase();
    let multiplier = match unit.as_str() {
        "" | "b" => 1.0,
        "kb" => 1_000.0,
        "mb" => 1_000_000.0,
        "gb" => 1_000_000_000.0,
        "tb" => 1_000_000_000_000.0,
        "kib" => 1024.0,
        "mib" => 1024.0 * 1024.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        other => bail!("unknown size unit '{other}'"),
    };
    Ok((number * multiplier).round() as u64)
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [(&str, u64); 4] = [
        ("TiB", 1u64 << 40),
        ("GiB", 1u64 << 30),
        ("MiB", 1u64 << 20),
        ("KiB", 1u64 << 10),
    ];
    for (unit, scale) in UNITS {
        if bytes >= scale {
            let value = bytes as f64 / scale as f64;
            return if (value.fract()).abs() < 1e-9 {
                format!("{} {unit}", value as u64)
            } else {
                format!("{value:.2} {unit}")
            };
        }
    }
    format!("{bytes} B")
}
