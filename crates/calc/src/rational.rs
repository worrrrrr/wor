use anyhow::{Result, bail};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};

const MAX_EXPONENT: i32 = 10_000;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(BigRational),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
}

fn parse_number(text: &str) -> Result<BigRational> {
    if let Some((int_part, frac_part)) = text.split_once('.') {
        let digits = format!("{int_part}{frac_part}");
        let numerator: BigInt = if digits.is_empty() {
            BigInt::zero()
        } else {
            digits.parse()?
        };
        let denominator = BigInt::from(10u32).pow(frac_part.len() as u32);
        Ok(BigRational::new(numerator, denominator))
    } else {
        Ok(BigRational::from_integer(text.parse::<BigInt>()?))
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>> {
    let chars: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                out.push(Token::Plus);
                i += 1;
            }
            '-' => {
                out.push(Token::Minus);
                i += 1;
            }
            '*' => {
                out.push(Token::Star);
                i += 1;
            }
            '/' => {
                out.push(Token::Slash);
                i += 1;
            }
            '^' => {
                out.push(Token::Caret);
                i += 1;
            }
            '(' => {
                out.push(Token::LParen);
                i += 1;
            }
            ')' => {
                out.push(Token::RParen);
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                let mut seen_dot = c == '.';
                i += 1;
                while i < chars.len() {
                    let d = chars[i];
                    if d.is_ascii_digit() {
                        i += 1;
                    } else if d == '.' && !seen_dot {
                        seen_dot = true;
                        i += 1;
                    } else {
                        break;
                    }
                }
                let text: String = chars[start..i].iter().collect();
                out.push(Token::Number(parse_number(&text)?));
            }
            other => bail!("unexpected character '{other}'"),
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn take(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn expr(&mut self) -> Result<BigRational> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.pos += 1;
                    value = value + self.term()?;
                }
                Some(Token::Minus) => {
                    self.pos += 1;
                    value = value - self.term()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<BigRational> {
        let mut value = self.factor()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.pos += 1;
                    value = value * self.factor()?;
                }
                Some(Token::Slash) => {
                    self.pos += 1;
                    let rhs = self.factor()?;
                    if rhs.is_zero() {
                        bail!("division by zero");
                    }
                    value = value / rhs;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn factor(&mut self) -> Result<BigRational> {
        let base = self.unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.pos += 1;
            let exponent = self.factor()?;
            if !exponent.is_integer() {
                bail!("exponent must be an integer, got {exponent}");
            }
            let e = exponent
                .to_integer()
                .to_i32()
                .ok_or_else(|| anyhow::anyhow!("exponent out of range"))?;
            if e.abs() > MAX_EXPONENT {
                bail!("exponent {e} exceeds the limit {MAX_EXPONENT}");
            }
            return Ok(rat_pow(&base, e));
        }
        Ok(base)
    }

    fn unary(&mut self) -> Result<BigRational> {
        match self.take() {
            Some(Token::Minus) => Ok(-self.unary()?),
            Some(Token::Plus) => self.unary(),
            Some(Token::Number(v)) => Ok(v),
            Some(Token::LParen) => {
                let value = self.expr()?;
                match self.take() {
                    Some(Token::RParen) => Ok(value),
                    _ => bail!("missing closing parenthesis"),
                }
            }
            Some(Token::RParen) => bail!("unexpected ')'"),
            Some(t) => bail!("unexpected token {t:?}"),
            None => bail!("unexpected end of expression"),
        }
    }
}

fn rat_pow(base: &BigRational, exp: i32) -> BigRational {
    if exp == 0 {
        return BigRational::one();
    }
    if exp < 0 {
        return rat_pow(&base.recip(), -exp);
    }
    let mut out = BigRational::one();
    for _ in 0..exp {
        out *= base;
    }
    out
}

/// Evaluate an exact expression: `+ - * / ^`, parentheses, decimals, fractions.
pub fn eval_exact(input: &str) -> Result<BigRational> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        bail!("empty expression");
    }
    let mut parser = Parser { tokens, pos: 0 };
    let value = parser.expr()?;
    if parser.pos != parser.tokens.len() {
        bail!("unexpected token at position {}", parser.pos);
    }
    Ok(value)
}

/// `3/10` or an integer like `42`.
pub fn format(value: &BigRational) -> String {
    if value.is_integer() {
        value.to_integer().to_string()
    } else {
        format!("{}/{}", value.numer(), value.denom())
    }
}
