//! `astro`: deterministic zodiac helpers.
//!
//! This crate deliberately starts with calculations that need **no ephemeris**:
//! western sun sign from a calendar date and the Chinese year animal.
//! BaZi, vedic/western natal charts and human design need planetary positions
//! (an ephemeris) and are not fabricated here.

pub mod bazi;
pub mod positions;
pub mod vedic;
pub mod western;
pub mod zodiac;
