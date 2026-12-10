# astro — chart calculations

Uses `pleiades-vsop87` (MIT/Apache, pure Rust) for tropical geocentric positions of the Sun,
Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune and Pluto, plus a low-precision Moon.

## Commands

```powershell
cargo run -p astro --bin astrox -- sun 3 21
cargo run -p astro --bin astrox -- animal 2024
cargo run -p astro --bin astrox -- bazi 2024-06-15 12:00 7
cargo run -p astro --bin astrox -- chart 2024-06-15 12:00 7 13.75 100.5
```

`chart` prints three reports:

| System | Contents | Limits |
|---|---|---|
| Western | 10 placements, signs, whole-sign houses, ascendant, major aspects | Ascendant uses mean sidereal time; no Placidus/koch; Moon ~0.3° |
| Vedic | sidereal longitudes (Lahiri approximation), nakshatra + pada | no dashas, divisional charts or transits |
| BaZi | year/month/day/hour pillars, elements, yin-yang, animal | Li Chun boundary by date, not minute; day boundary midnight |

## Verified

- `cargo test -p astro` — 8 tests (J2000 Sun 280.46°, placements in range, chart structure,
  2024 甲辰 / 2025 乙巳, 1949-10-01 甲子 day, Vedic nakshatra pada).
- `astrox bazi 2024-06-15 12:00 7` → 甲辰 / 庚午 / 庚戌 / 壬午.

## Not implemented

- Human Design (needs the 64-gate wheel and planetary activations).
- Vedic dashas, divisional charts, transits.
- Western Placidus/Koch houses and progressed charts.
- High-precision Moon and topocentric corrections.

These are separate calculation layers; nothing is faked.
