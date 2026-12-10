# calc — exact math for olympiad-style problems

All results are exact big integers / rationals. No floating point in rational arithmetic:
`0.1 + 0.2` is exactly `3/10`.

## Modules

| Module | Functions |
|---|---|
| `rational` | `eval_exact` (`+ - * / ^`, parentheses, decimals, fractions), `format` |
| `combinatorics` | `factorial`, `binomial`, `permutations`, `catalan`, `fibonacci` |
| `modular` | `pow_mod`, `mod_inverse`, `crt` |
| `number_theory` | `gcd`, `lcm`, `is_prime` (deterministic 64-bit Miller-Rabin), `prime_factors` (Pollard rho), `divisors`, `sieve` |
| `bases` | `parse_in_base`, `to_base` (2-36) |

## Example

```rust
use calc::rational::{eval_exact, format};
assert_eq!(format(&eval_exact("1/3 + 1/6").unwrap()), "1/2");
assert_eq!(format(&eval_exact("2^100").unwrap()), "1267650600228229401496703205376");
```

## Computer engineering

| Function | Purpose |
|---|---|
| `to_bits(value, width)` / `from_bits(bits)` | two's complement binary |
| `to_hex(value, width)` | fixed-width hex |
| `amdahl(fraction, speedup)` | Amdahl's law |
| `cpi(cycles, instructions)` | cycles per instruction |
| `mips(instructions, seconds)` | million instructions per second |
| `parse_size("1.5 GB")` / `format_size(bytes)` | decimal and binary units |

## CLI

```powershell
cargo run -p calc --bin calcx -- eval "1/3 + 1/6"        # 1/2
cargo run -p calc --bin calcx -- eval "0.1 + 0.2"        # 3/10
cargo run -p calc --bin calcx -- factor 360              # 2^3 * 3^2 * 5
cargo run -p calc --bin calcx -- base ff 16 10           # 255, then 255
cargo run -p calc --bin calcx -- binom 10 3              # 120
cargo run -p calc --bin calcx -- modpow 2 10 1000        # 24
cargo run -p calc --bin calcx -- crt 2,3,2 3,5,7         # 23
cargo run -p calc --bin calcx -- bits -1 8                # 11111111
cargo run -p calc --bin calcx -- signed 11111111          # -1
cargo run -p calc --bin calcx -- amdahl 0.5 2             # 1.3333
cargo run -p calc --bin calcx -- size "1.5 GB"            # 1500000000
```

## Limits

- `eval_exact` exponent must be an integer with |e| <= 10,000.
- `prime_factors` handles full 64-bit inputs; it is not a general big-integer factorizer.
- No symbolic algebra (variables, polynomial simplification) yet.
