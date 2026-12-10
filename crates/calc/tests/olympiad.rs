use calc::bases::{parse_in_base, to_base};
use calc::combinatorics::{binomial, catalan, factorial, fibonacci, permutations};
use calc::modular::{crt, mod_inverse, pow_mod};
use calc::number_theory::{divisors, gcd, is_prime, lcm, prime_factors, sieve};
use calc::rational::{eval_exact, format};
use num_bigint::BigUint;

fn n(v: u64) -> BigUint {
    BigUint::from(v)
}

#[test]
fn rational_arithmetic_is_exact() {
    assert_eq!(format(&eval_exact("1/3 + 1/6").unwrap()), "1/2");
    assert_eq!(format(&eval_exact("0.1 + 0.2").unwrap()), "3/10");
    assert_eq!(
        format(&eval_exact("2^100").unwrap()),
        "1267650600228229401496703205376"
    );
    assert_eq!(format(&eval_exact("(1/2)^-2").unwrap()), "4");
    assert_eq!(format(&eval_exact("(2+3)*(4-1)").unwrap()), "15");
    assert!(eval_exact("1/0").is_err());
    assert!(eval_exact("2^0.5").is_err());
}

#[test]
fn combinatorics_matches_known_values() {
    assert_eq!(factorial(10), n(3_628_800));
    assert_eq!(binomial(10, 3), n(120));
    assert_eq!(permutations(5, 2), n(20));
    assert_eq!(catalan(5), n(42));
    assert_eq!(
        fibonacci(100),
        "354224848179261915075".parse::<BigUint>().unwrap()
    );
}

#[test]
fn modular_arithmetic_and_crt() {
    assert_eq!(pow_mod(&n(2), &n(10), &n(1000)).unwrap(), n(24));
    assert_eq!(mod_inverse(&n(3), &n(11)).unwrap(), n(4));
    assert_eq!(
        crt(&[n(2), n(3), n(2)], &[n(3), n(5), n(7)]).unwrap(),
        n(23)
    );
    assert!(mod_inverse(&n(6), &n(9)).is_err());
}

#[test]
fn number_theory_helpers() {
    assert!(is_prime((1u64 << 61) - 1));
    assert!(!is_prime(1));
    assert_eq!(prime_factors(360), vec![(2, 3), (3, 2), (5, 1)]);
    assert_eq!(divisors(28), vec![1, 2, 4, 7, 14, 28]);
    assert_eq!(gcd(&n(48), &n(18)), n(6));
    assert_eq!(lcm(&n(4), &n(6)), n(12));
    assert_eq!(sieve(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
}

#[test]
fn base_conversion_round_trips() {
    assert_eq!(parse_in_base("ff", 16).unwrap(), n(255));
    assert_eq!(to_base(n(255), 16), "ff");
    assert_eq!(parse_in_base("101101", 2).unwrap(), n(45));
    assert_eq!(to_base(n(45), 2), "101101");
    assert!(parse_in_base("2", 2).is_err());
}
