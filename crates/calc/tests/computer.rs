use calc::computer::*;

#[test]
fn twos_complement_round_trips() {
    assert_eq!(to_bits(-1, 8).unwrap(), "11111111");
    assert_eq!(to_bits(-128, 8).unwrap(), "10000000");
    assert_eq!(to_bits(127, 8).unwrap(), "01111111");
    assert_eq!(from_bits("11111111").unwrap(), -1);
    assert_eq!(from_bits("10000000").unwrap(), -128);
    assert_eq!(from_bits("01111111").unwrap(), 127);
    assert_eq!(to_hex(-1, 8).unwrap(), "ff");
    assert!(to_bits(128, 8).is_err());
    assert!(from_bits("102").is_err());
}

#[test]
fn performance_formulas() {
    let speedup = amdahl(0.5, 2.0).unwrap();
    assert!((speedup - 4.0 / 3.0).abs() < 1e-9);
    assert!((cpi(1_000_000_000, 200_000_000).unwrap() - 5.0).abs() < 1e-9);
    assert!((mips(1_000_000, 1.0).unwrap() - 1.0).abs() < 1e-9);
    assert!(amdahl(1.5, 2.0).is_err());
    assert!(cpi(1, 0).is_err());
}

#[test]
fn size_parsing_uses_binary_and_decimal_units() {
    assert_eq!(parse_size("1 MiB").unwrap(), 1_048_576);
    assert_eq!(parse_size("1.5 GB").unwrap(), 1_500_000_000);
    assert_eq!(parse_size("512").unwrap(), 512);
    assert_eq!(format_size(1_048_576), "1 MiB");
    assert_eq!(format_size(1_500_000_000), "1.40 GiB");
    assert!(parse_size("1 XB").is_err());
}
