use std::collections::{HashMap, HashSet};

use anyhow::{Result, bail};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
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
            '+' => { out.push(Token::Plus); i += 1; }
            '-' => { out.push(Token::Minus); i += 1; }
            '*' => { out.push(Token::Star); i += 1; }
            '/' => { out.push(Token::Slash); i += 1; }
            '^' => { out.push(Token::Caret); i += 1; }
            '(' => { out.push(Token::LParen); i += 1; }
            ')' => { out.push(Token::RParen); i += 1; }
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
                out.push(Token::Num(text.parse()?));
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                out.push(Token::Ident(chars[start..i].iter().collect()));
            }
            other => bail!("unexpected character '{other}'"),
        }
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    vars: &'a HashMap<String, f64>,
}

impl<'a> Parser<'a> {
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

    fn starts_primary(t: Option<&Token>) -> bool {
        matches!(t, Some(Token::Num(_)) | Some(Token::Ident(_)) | Some(Token::LParen))
    }

    fn expr(&mut self) -> Result<f64> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => { self.pos += 1; value += self.term()?; }
                Some(Token::Minus) => { self.pos += 1; value -= self.term()?; }
                _ => break,
            }
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<f64> {
        let mut value = self.unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => { self.pos += 1; value *= self.unary()?; }
                Some(Token::Slash) => {
                    self.pos += 1;
                    let rhs = self.unary()?;
                    if rhs == 0.0 {
                        bail!("division by zero");
                    }
                    value /= rhs;
                }
                Some(t) if Self::starts_primary(Some(t)) => {
                    value *= self.unary()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn unary(&mut self) -> Result<f64> {
        match self.peek() {
            Some(Token::Plus) => { self.pos += 1; self.unary() }
            Some(Token::Minus) => { self.pos += 1; Ok(-self.unary()?) }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Result<f64> {
        let base = self.primary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.pos += 1;
            let exponent = self.unary()?;
            return Ok(base.powf(exponent));
        }
        Ok(base)
    }

    fn primary(&mut self) -> Result<f64> {
        match self.take() {
            Some(Token::Num(v)) => Ok(v),
            Some(Token::LParen) => {
                let value = self.expr()?;
                match self.take() {
                    Some(Token::RParen) => Ok(value),
                    _ => bail!("missing closing parenthesis"),
                }
            }
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.pos += 1;
                    let arg = self.expr()?;
                    match self.take() {
                        Some(Token::RParen) => apply_function(&name, arg),
                        _ => bail!("missing closing parenthesis after {name}("),
                    }
                } else {
                    match name.as_str() {
                        "pi" => Ok(std::f64::consts::PI),
                        "e" => Ok(std::f64::consts::E),
                        _ => self
                            .vars
                            .get(&name)
                            .copied()
                            .ok_or_else(|| anyhow::anyhow!("unknown variable '{name}'")),
                    }
                }
            }
            Some(t) => bail!("unexpected token {t:?}"),
            None => bail!("unexpected end of expression"),
        }
    }
}

fn apply_function(name: &str, arg: f64) -> Result<f64> {
    Ok(match name {
        "sin" => arg.sin(),
        "cos" => arg.cos(),
        "tan" => arg.tan(),
        "ln" => {
            if arg <= 0.0 {
                bail!("ln domain error");
            }
            arg.ln()
        }
        "log" => {
            if arg <= 0.0 {
                bail!("log domain error");
            }
            arg.log10()
        }
        "exp" => arg.exp(),
        "sqrt" => {
            if arg < 0.0 {
                bail!("sqrt domain error");
            }
            arg.sqrt()
        }
        "abs" => arg.abs(),
        other => bail!("unknown function '{other}'"),
    })
}

/// Evaluate an expression with variables, `+ - * / ^`, parentheses, functions and implicit
/// multiplication (`2x`, `3(x+1)`).
pub fn eval(input: &str, vars: &HashMap<String, f64>) -> Result<f64> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        bail!("empty expression");
    }
    let mut parser = Parser { tokens, pos: 0, vars };
    let value = parser.expr()?;
    if parser.pos != parser.tokens.len() {
        bail!("unexpected token at position {}", parser.pos);
    }
    if !value.is_finite() {
        bail!("expression is not finite");
    }
    Ok(value)
}

/// Identifiers that are not functions or constants, in first-seen order.
pub fn variables(input: &str) -> Result<Vec<String>> {
    let tokens = tokenize(input)?;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if let Token::Ident(name) = token {
            let is_function = matches!(tokens.get(i + 1), Some(Token::LParen));
            if !is_function && !matches!(name.as_str(), "pi" | "e") && seen.insert(name.clone()) {
                out.push(name.clone());
            }
        }
    }
    Ok(out)
}

pub fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-10 {
        return format!("{}", value.round() as i64);
    }
    let mut s = format!("{value:.10}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}
