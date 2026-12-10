use std::env;

use anyhow::{Result, bail};
use calc::bases::{parse_in_base, to_base};
use calc::combinatorics::{binomial, catalan, factorial, fibonacci};
use calc::computer::{amdahl, cpi, format_size, from_bits, mips, parse_size, to_bits, to_hex};
use calc::modular::{crt, mod_inverse, pow_mod};
use calc::number_theory::{divisors, is_prime, prime_factors, sieve};
use calc::expr::format_number;
use calc::rational::{eval_exact, format};
use calc::solve::{solve_linear, solve_numeric, variables_of};
use num_bigint::BigUint;

fn usage() {
    println!(
        "calcx <command> ...\n\
         eval <expr>              exact + - * / ^\n\
         fact <n> | fib <n> | catalan <n> | binom <n> <k>\n\
         factor <n> | divisors <n> | prime <n> | sieve <n>\n\
         base <value> <from> [to]\n\
         modpow <a> <e> <m> | inv <a> <m> | crt <r1,r2,..> <m1,m2,..>\n\
         bits <value> [width] | signed <binary> | hex <value> [width]\n\
         amdahl <fraction> <speedup> | cpi <cycles> <instructions> | mips <instructions> <seconds>\n\
         size <text> | human <bytes>\n\
         solve \"<equation>\" [lo] [hi]\n\
         linear \"<eq1>\" \"<eq2>\" ..."
    );
}

fn parse_list(text: &str) -> Result<Vec<BigUint>> {
    text.split(',')
        .map(|part| Ok(part.trim().parse::<BigUint>()?))
        .collect()
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return Ok(());
    }
    match args[0].as_str() {
        "eval" => {
            if args.len() < 2 {
                bail!("eval needs an expression");
            }
            println!("{}", format(&eval_exact(&args[1..].join(" "))?));
        }
        "fact" => println!("{}", factorial(args[1].parse()?)),
        "fib" => println!("{}", fibonacci(args[1].parse()?)),
        "catalan" => println!("{}", catalan(args[1].parse()?)),
        "binom" => println!("{}", binomial(args[1].parse()?, args[2].parse()?)),
        "factor" => {
            let n: u64 = args[1].parse()?;
            let parts: Vec<String> = prime_factors(n)
                .into_iter()
                .map(|(p, e)| {
                    if e == 1 {
                        format!("{p}")
                    } else {
                        format!("{p}^{e}")
                    }
                })
                .collect();
            println!("{}", parts.join(" * "));
        }
        "divisors" => {
            let list: Vec<String> = divisors(args[1].parse()?)
                .iter()
                .map(|d| d.to_string())
                .collect();
            println!("{}", list.join(", "));
        }
        "prime" => println!("{}", is_prime(args[1].parse()?)),
        "sieve" => {
            let list: Vec<String> = sieve(args[1].parse()?)
                .iter()
                .map(|p| p.to_string())
                .collect();
            println!("{}", list.join(", "));
        }
        "base" => {
            let value = parse_in_base(&args[1], args[2].parse()?)?;
            println!("{value}");
            if let Some(to) = args.get(3) {
                println!("{}", to_base(value, to.parse()?));
            }
        }
        "modpow" => {
            let a: BigUint = args[1].parse()?;
            let e: BigUint = args[2].parse()?;
            let m: BigUint = args[3].parse()?;
            println!("{}", pow_mod(&a, &e, &m)?);
        }
        "inv" => {
            let a: BigUint = args[1].parse()?;
            let m: BigUint = args[2].parse()?;
            println!("{}", mod_inverse(&a, &m)?);
        }
        "crt" => {
            let r = parse_list(&args[1])?;
            let m = parse_list(&args[2])?;
            println!("{}", crt(&r, &m)?);
        }
        "bits" => {
            let width = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(8);
            println!("{}", to_bits(args[1].parse()?, width)?);
        }
        "signed" => println!("{}", from_bits(&args[1])?),
        "hex" => {
            let width = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(8);
            println!("{}", to_hex(args[1].parse()?, width)?);
        }
        "amdahl" => println!("{:.4}", amdahl(args[1].parse()?, args[2].parse()?)?),
        "cpi" => println!("{:.4}", cpi(args[1].parse()?, args[2].parse()?)?),
        "mips" => println!("{:.4}", mips(args[1].parse()?, args[2].parse()?)?),
        "size" => println!("{}", parse_size(&args[1..].join(" "))?),
        "human" => println!("{}", format_size(args[1].parse()?)),
        "solve" => {
            let equation = &args[1];
            let vars = variables_of(std::slice::from_ref(equation))?;
            if vars.len() != 1 {
                bail!("solve expects exactly one variable, found {vars:?}");
            }
            let lo: f64 = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(0.0);
            let hi: f64 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(30.0);
            let roots = solve_numeric(equation, &vars[0], lo, hi, 20_000)?;
            if roots.is_empty() {
                println!("no roots in [{lo}, {hi}]");
            } else {
                for r in roots {
                    println!("{} = {}", vars[0], format_number(r));
                }
            }
        }
        "linear" => {
            let equations: Vec<String> = args[1..].to_vec();
            let vars = variables_of(&equations)?;
            let solution = solve_linear(&equations, &vars)?;
            for (var, value) in vars.iter().zip(solution.iter()) {
                println!("{var} = {}", format_number(*value));
            }
        }
        other => bail!("unknown command '{other}'; run calcx with no arguments for usage"),
    }
    Ok(())
}
