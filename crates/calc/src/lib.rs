//! `calc`: exact arithmetic and discrete math for olympiad-style problems.
//!
//! Everything here is deterministic and exact. No floating point is used for
//! rational arithmetic: `0.1 + 0.2` is exactly `3/10`.

pub mod bases;
pub mod combinatorics;
pub mod computer;
pub mod expr;
pub mod solve;
pub mod modular;
pub mod number_theory;
pub mod rational;

pub use num_bigint::{BigInt, BigUint};
pub use num_rational::BigRational;
