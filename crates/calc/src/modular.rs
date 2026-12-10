use anyhow::{Result, bail};
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Zero};

/// `base^exp mod modulus` by square-and-multiply.
pub fn pow_mod(base: &BigUint, exp: &BigUint, modulus: &BigUint) -> Result<BigUint> {
    if modulus.is_zero() {
        bail!("modulus must be non-zero");
    }
    let mut result = BigUint::one() % modulus;
    let mut b = base % modulus;
    let mut e = exp.clone();
    while !e.is_zero() {
        if e.is_odd() {
            result = (result * &b) % modulus;
        }
        b = (&b * &b) % modulus;
        e >>= 1;
    }
    Ok(result)
}

fn extended_gcd(a: &BigInt, b: &BigInt) -> (BigInt, BigInt, BigInt) {
    if b.is_zero() {
        return (a.clone(), BigInt::one(), BigInt::zero());
    }
    let (g, x, y) = extended_gcd(b, &(a % b));
    (g, y.clone(), x - (a / b) * y)
}

/// Modular inverse of `a` modulo `m`, if it exists.
pub fn mod_inverse(a: &BigUint, m: &BigUint) -> Result<BigUint> {
    if m.is_zero() {
        bail!("modulus must be non-zero");
    }
    let a_int = BigInt::from(a.clone());
    let m_int = BigInt::from(m.clone());
    let (g, x, _) = extended_gcd(&a_int, &m_int);
    if !g.is_one() {
        bail!("inverse does not exist: gcd != 1");
    }
    Ok(((x % &m_int + &m_int) % &m_int)
        .to_biguint()
        .expect("non-negative"))
}

/// Chinese remainder theorem for pairwise-coprime moduli.
pub fn crt(residues: &[BigUint], moduli: &[BigUint]) -> Result<BigUint> {
    if residues.len() != moduli.len() || residues.is_empty() {
        bail!("residues and moduli must be non-empty and the same length");
    }
    let mut x = residues[0].clone() % &moduli[0];
    let mut m = moduli[0].clone();
    for (r, n) in residues.iter().zip(moduli.iter()).skip(1) {
        if m.gcd(n) != BigUint::one() {
            bail!("moduli are not pairwise coprime");
        }
        let diff = (r.clone() + n - (&x % n)) % n;
        let inv = mod_inverse(&(m.clone() % n), n)?;
        let t = (diff * inv) % n;
        x = &x + &m * t;
        m = &m * n;
        x %= &m;
    }
    Ok(x)
}
