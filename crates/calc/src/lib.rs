use num_complex::Complex64;
use std::{collections::HashMap, fmt};

#[derive(Debug, Clone, PartialEq)]
pub enum MathError {
    Parse(String),
    UnknownVariable(String),
    UnknownFunction(String),
    DivisionByZero,
    NonFiniteResult,
    NotPolynomial,
    NoRoots,
    DidNotConverge,
}
impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for MathError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Constant(f64),
    Variable(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    Function(String, Box<Expr>),
}
use Expr::*;
impl Expr {
    pub fn derivative(&self, v: &str) -> Expr {
        let c = |x| Constant(x);
        match self {
            Constant(_) => c(0.),
            Variable(n) => c(if n == v { 1. } else { 0. }),
            Add(a, b) => Add(Box::new(a.derivative(v)), Box::new(b.derivative(v))),
            Sub(a, b) => Sub(Box::new(a.derivative(v)), Box::new(b.derivative(v))),
            Mul(a, b) => Add(
                Box::new(Mul(Box::new(a.derivative(v)), b.clone())),
                Box::new(Mul(a.clone(), Box::new(b.derivative(v)))),
            ),
            Div(a, b) => Div(
                Box::new(Sub(
                    Box::new(Mul(Box::new(a.derivative(v)), b.clone())),
                    Box::new(Mul(a.clone(), Box::new(b.derivative(v)))),
                )),
                Box::new(Pow(b.clone(), Box::new(c(2.)))),
            ),
            Pow(a, b) => {
                if let Constant(n) = **b {
                    Mul(
                        Box::new(Mul(
                            Box::new(c(n)),
                            Box::new(Pow(a.clone(), Box::new(c(n - 1.)))),
                        )),
                        Box::new(a.derivative(v)),
                    )
                } else {
                    Mul(
                        Box::new(Pow(a.clone(), b.clone())),
                        Box::new(Add(
                            Box::new(Mul(
                                Box::new(b.derivative(v)),
                                Box::new(Function("ln".into(), a.clone())),
                            )),
                            Box::new(Div(
                                Box::new(Mul(b.clone(), Box::new(a.derivative(v)))),
                                a.clone(),
                            )),
                        )),
                    )
                }
            }
            Neg(a) => Neg(Box::new(a.derivative(v))),
            Function(n, a) => {
                let d = a.derivative(v);
                let o = match n.as_str() {
                    "sin" => Function("cos".into(), a.clone()),
                    "cos" => Neg(Box::new(Function("sin".into(), a.clone()))),
                    "tan" => Div(
                        Box::new(c(1.)),
                        Box::new(Pow(
                            Box::new(Function("cos".into(), a.clone())),
                            Box::new(c(2.)),
                        )),
                    ),
                    "exp" => Function("exp".into(), a.clone()),
                    "ln" => Div(Box::new(c(1.)), a.clone()),
                    "sqrt" => Div(
                        Box::new(c(0.5)),
                        Box::new(Function("sqrt".into(), a.clone())),
                    ),
                    _ => c(f64::NAN),
                };
                Mul(Box::new(o), Box::new(d))
            }
        }
    }
    pub fn simplify(self) -> Expr {
        match self {
            Add(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Constant(x), Constant(y)) = (&a, &b) {
                    Constant(x + y)
                } else if matches!(&a,Constant(x) if *x==0.) {
                    b
                } else if matches!(&b,Constant(x) if *x==0.) {
                    a
                } else {
                    Add(Box::new(a), Box::new(b))
                }
            }
            Sub(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Constant(x), Constant(y)) = (&a, &b) {
                    Constant(x - y)
                } else if matches!(&b,Constant(x) if *x==0.) {
                    a
                } else {
                    Sub(Box::new(a), Box::new(b))
                }
            }
            Mul(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if matches!(&a,Constant(x) if *x==0.) || matches!(&b,Constant(x) if *x==0.) {
                    Constant(0.)
                } else if matches!(&a,Constant(x) if *x==1.) {
                    b
                } else if matches!(&b,Constant(x) if *x==1.) {
                    a
                } else if let (Constant(x), Constant(y)) = (&a, &b) {
                    Constant(x * y)
                } else {
                    Mul(Box::new(a), Box::new(b))
                }
            }
            Div(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if matches!(&b,Constant(x) if *x==1.) {
                    a
                } else if let (Constant(x), Constant(y)) = (&a, &b) {
                    if *y != 0. {
                        Constant(x / y)
                    } else {
                        Div(Box::new(a), Box::new(b))
                    }
                } else {
                    Div(Box::new(a), Box::new(b))
                }
            }
            Pow(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if matches!(&b,Constant(x) if *x==0.) {
                    Constant(1.)
                } else if matches!(&b,Constant(x) if *x==1.) {
                    a
                } else if let (Constant(x), Constant(y)) = (&a, &b) {
                    Constant(x.powf(*y))
                } else {
                    Pow(Box::new(a), Box::new(b))
                }
            }
            Neg(a) => match a.simplify() {
                Constant(x) => Constant(-x),
                Neg(x) => *x,
                x => Neg(Box::new(x)),
            },
            Function(n, a) => Function(n, Box::new(a.simplify())),
            x => x,
        }
    }
    pub fn evaluate(&self, vars: &HashMap<String, f64>) -> Result<f64, MathError> {
        let x = match self {
            Constant(x) => *x,
            Variable(n) => *vars
                .get(n)
                .ok_or_else(|| MathError::UnknownVariable(n.clone()))?,
            Add(a, b) => a.evaluate(vars)? + b.evaluate(vars)?,
            Sub(a, b) => a.evaluate(vars)? - b.evaluate(vars)?,
            Mul(a, b) => a.evaluate(vars)? * b.evaluate(vars)?,
            Div(a, b) => {
                let d = b.evaluate(vars)?;
                if d == 0. {
                    return Err(MathError::DivisionByZero);
                }
                a.evaluate(vars)? / d
            }
            Pow(a, b) => a.evaluate(vars)?.powf(b.evaluate(vars)?),
            Neg(a) => -a.evaluate(vars)?,
            Function(n, a) => {
                let x = a.evaluate(vars)?;
                match n.as_str() {
                    "sin" => x.sin(),
                    "cos" => x.cos(),
                    "tan" => x.tan(),
                    "exp" => x.exp(),
                    "ln" => x.ln(),
                    "sqrt" => x.sqrt(),
                    "abs" => x.abs(),
                    _ => return Err(MathError::UnknownFunction(n.clone())),
                }
            }
        };
        if x.is_finite() {
            Ok(x)
        } else {
            Err(MathError::NonFiniteResult)
        }
    }
    fn polynomial(&self, v: &str) -> Result<Vec<Complex64>, MathError> {
        let trim = |mut a: Vec<Complex64>| {
            while a.len() > 1 && a.last().unwrap().norm() < 1e-13 {
                a.pop();
            }
            a
        };
        match self {
            Constant(x) => Ok(vec![Complex64::new(*x, 0.)]),
            Variable(n) if n == v => Ok(vec![Complex64::new(0., 0.), Complex64::new(1., 0.)]),
            Variable(n) => Err(MathError::UnknownVariable(n.clone())),
            Add(a, b) | Sub(a, b) => {
                let mut x = a.polynomial(v)?;
                let y = b.polynomial(v)?;
                x.resize(x.len().max(y.len()), Complex64::new(0., 0.));
                let s = if matches!(self, Add(..)) { 1. } else { -1. };
                for (i, z) in y.iter().enumerate() {
                    x[i] += *z * s;
                }
                Ok(trim(x))
            }
            Neg(a) => Ok(a.polynomial(v)?.into_iter().map(|x| -x).collect()),
            Mul(a, b) => {
                let (a, b) = (a.polynomial(v)?, b.polynomial(v)?);
                let mut o = vec![Complex64::new(0., 0.); a.len() + b.len() - 1];
                for (i, x) in a.iter().enumerate() {
                    for (j, y) in b.iter().enumerate() {
                        o[i + j] += *x * *y;
                    }
                }
                Ok(trim(o))
            }
            Div(a, b) => {
                let d = b.polynomial(v)?;
                if d.len() != 1 || d[0].norm() == 0. {
                    return Err(MathError::NotPolynomial);
                }
                Ok(a.polynomial(v)?.into_iter().map(|x| x / d[0]).collect())
            }
            Pow(a, b) => {
                let p = b.polynomial(v)?;
                if p.len() != 1
                    || p[0].im != 0.
                    || p[0].re < 0.
                    || p[0].re.fract() != 0.
                    || p[0].re > 64.
                {
                    return Err(MathError::NotPolynomial);
                }
                let base = a.polynomial(v)?;
                let mut o = vec![Complex64::new(1., 0.)];
                for _ in 0..p[0].re as usize {
                    let mut n = vec![Complex64::new(0., 0.); o.len() + base.len() - 1];
                    for (i, x) in o.iter().enumerate() {
                        for (j, y) in base.iter().enumerate() {
                            n[i + j] += *x * *y;
                        }
                    }
                    o = n;
                }
                Ok(trim(o))
            }
            _ => Err(MathError::NotPolynomial),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Id(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    L,
    R,
    End,
}
fn lex(s: &str) -> Result<Vec<Tok>, MathError> {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut t) = (0, vec![]);
    while i < c.len() {
        let x = c[i];
        if x.is_whitespace() {
            i += 1;
            continue;
        }
        let z = match x {
            '+' => {
                i += 1;
                Tok::Plus
            }
            '-' => {
                i += 1;
                Tok::Minus
            }
            '*' => {
                i += 1;
                Tok::Star
            }
            '/' => {
                i += 1;
                Tok::Slash
            }
            '^' => {
                i += 1;
                Tok::Caret
            }
            '(' => {
                i += 1;
                Tok::L
            }
            ')' => {
                i += 1;
                Tok::R
            }
            '0'..='9' | '.' => {
                let st = i;
                i += 1;
                while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                    i += 1
                }
                if i < c.len() && (c[i] == 'e' || c[i] == 'E') {
                    i += 1;
                    if i < c.len() && (c[i] == '+' || c[i] == '-') {
                        i += 1
                    }
                    while i < c.len() && c[i].is_ascii_digit() {
                        i += 1
                    }
                }
                Tok::Num(
                    c[st..i]
                        .iter()
                        .collect::<String>()
                        .parse()
                        .map_err(|_| MathError::Parse("invalid number".into()))?,
                )
            }
            q if q.is_alphabetic() || q == '_' => {
                let st = i;
                i += 1;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1
                }
                Tok::Id(c[st..i].iter().collect())
            }
            _ => return Err(MathError::Parse(format!("unexpected character {x}"))),
        };
        t.push(z)
    }
    t.push(Tok::End);
    Ok(t)
}
struct P {
    t: Vec<Tok>,
    i: usize,
}
impl P {
    fn take(&mut self) -> Tok {
        let x = self.t[self.i].clone();
        self.i += 1;
        x
    }
    fn expr(&mut self, min: u8) -> Result<Expr, MathError> {
        let mut a = match self.take() {
            Tok::Num(x) => Constant(x),
            Tok::Id(n) => {
                if self.t[self.i] == Tok::L {
                    self.take();
                    let e = self.expr(0)?;
                    if self.take() != Tok::R {
                        return Err(MathError::Parse("expected )".into()));
                    }
                    Function(n, Box::new(e))
                } else if n == "pi" {
                    Constant(std::f64::consts::PI)
                } else if n == "e" {
                    Constant(std::f64::consts::E)
                } else {
                    Variable(n)
                }
            }
            Tok::Minus => Neg(Box::new(self.expr(5)?)),
            Tok::Plus => self.expr(7)?,
            Tok::L => {
                let e = self.expr(0)?;
                if self.take() != Tok::R {
                    return Err(MathError::Parse("expected )".into()));
                }
                e
            }
            x => return Err(MathError::Parse(format!("unexpected token {x:?}"))),
        };
        loop {
            let (l, r, k) = match self.t[self.i] {
                Tok::Plus => (1, 2, 0),
                Tok::Minus => (1, 2, 1),
                Tok::Star => (3, 4, 2),
                Tok::Slash => (3, 4, 3),
                Tok::Caret => (6, 5, 4),
                _ => (0, 0, 9),
            };
            if k == 9 || l < min {
                break;
            }
            self.take();
            let b = self.expr(r)?;
            a = match k {
                0 => Add(Box::new(a), Box::new(b)),
                1 => Sub(Box::new(a), Box::new(b)),
                2 => Mul(Box::new(a), Box::new(b)),
                3 => Div(Box::new(a), Box::new(b)),
                _ => Pow(Box::new(a), Box::new(b)),
            }
        }
        Ok(a)
    }
}
pub fn parse_expression(s: &str) -> Result<Expr, MathError> {
    let mut p = P { t: lex(s)?, i: 0 };
    let e = p.expr(0)?;
    if p.t[p.i] != Tok::End {
        return Err(MathError::Parse("trailing input".into()));
    }
    Ok(e)
}
pub fn parse_equation(s: &str) -> Result<(Expr, Expr), MathError> {
    let mut p = s.split('=');
    let a = p.next().unwrap_or("").trim();
    let b = p
        .next()
        .ok_or_else(|| MathError::Parse("missing =".into()))?
        .trim();
    if p.next().is_some() || a.is_empty() || b.is_empty() {
        return Err(MathError::Parse("expected exactly one =".into()));
    }
    Ok((parse_expression(a)?, parse_expression(b)?))
}
pub fn differentiate(e: &Expr, v: &str) -> Expr {
    e.derivative(v).simplify()
}
pub fn evaluate(e: &Expr, v: &str, x: f64) -> Result<f64, MathError> {
    e.evaluate(&[(v.to_string(), x)].into_iter().collect())
}
#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub value: Complex64,
    pub residual: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct EquationSolution {
    pub variable: String,
    pub degree: usize,
    pub roots: Vec<Root>,
}
/// Numerically solve polynomial equations (degree 1+) with Durand–Kerner.
pub fn solve_equation(s: &str, v: &str) -> Result<EquationSolution, MathError> {
    let (a, b) = parse_equation(s)?;
    let mut c = Sub(Box::new(a), Box::new(b)).simplify().polynomial(v)?;
    while c.len() > 1 && c.last().unwrap().norm() < 1e-13 {
        c.pop();
    }
    let n = c.len() - 1;
    if n == 0 {
        return Err(MathError::NoRoots);
    }
    let lead = *c.last().unwrap();
    for x in &mut c {
        *x /= lead
    }
    let roots = if n == 1 {
        vec![-c[0]]
    } else {
        let radius = 1. + c[..n].iter().map(|x| x.norm()).fold(0., f64::max);
        let mut z: Vec<Complex64> = (0..n)
            .map(|i| {
                Complex64::from_polar(
                    radius,
                    2. * std::f64::consts::PI * (i as f64 + 0.25) / n as f64,
                )
            })
            .collect();
        let mut ok = false;
        for _ in 0..3000 {
            let mut delta: f64 = 0.;
            for i in 0..n {
                let x = z[i];
                let val = c[..n]
                    .iter()
                    .rev()
                    .fold(Complex64::new(1., 0.), |a, b| a * x + *b);
                let mut den = Complex64::new(1., 0.);
                for (j, other) in z.iter().enumerate() {
                    if i != j {
                        den *= x - *other
                    }
                }
                if den.norm() > 1e-28 {
                    let d = val / den;
                    z[i] -= d;
                    delta = delta.max(d.norm())
                }
            }
            if delta < 1e-12 {
                ok = true;
                break;
            }
        }
        if !ok {
            return Err(MathError::DidNotConverge);
        }
        z
    };
    let roots = roots
        .into_iter()
        .map(|x| Root {
            value: x,
            residual: c
                .iter()
                .rev()
                .fold(Complex64::new(0., 0.), |a, b| a * x + *b)
                .norm(),
        })
        .collect();
    Ok(EquationSolution {
        variable: v.into(),
        degree: n,
        roots,
    })
}
impl fmt::Display for Expr {
    /// Formats the expression using the fewest parentheses that preserve the tree.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_prec(f, 0)
    }
}

impl Expr {
    fn precedence(&self) -> u8 {
        match self {
            Constant(_) | Variable(_) | Function(..) => 6,
            Pow(..) => 4,
            Neg(..) => 3,
            Mul(..) | Div(..) => 2,
            Add(..) | Sub(..) => 1,
        }
    }

    fn fmt_prec(&self, f: &mut fmt::Formatter<'_>, parent: u8) -> fmt::Result {
        let parenthesize = self.precedence() < parent
            || (parent >= 3 && matches!(self, Constant(v) if v.is_sign_negative()));
        if parenthesize {
            f.write_str("(")?;
        }
        match self {
            Constant(x) => write!(f, "{x}")?,
            Variable(name) => f.write_str(name)?,
            Add(a, b) => {
                a.fmt_prec(f, self.precedence())?;
                f.write_str(" + ")?;
                b.fmt_prec(f, self.precedence())?;
            }
            Sub(a, b) => {
                a.fmt_prec(f, self.precedence())?;
                f.write_str(" - ")?;
                b.fmt_prec(f, self.precedence() + 1)?;
            }
            Mul(a, b) => {
                a.fmt_prec(f, self.precedence())?;
                f.write_str("*")?;
                b.fmt_prec(f, self.precedence())?;
            }
            Div(a, b) => {
                a.fmt_prec(f, self.precedence())?;
                f.write_str("/")?;
                b.fmt_prec(f, self.precedence() + 1)?;
            }
            Pow(a, b) => {
                a.fmt_prec(f, self.precedence() + 1)?;
                f.write_str("^")?;
                b.fmt_prec(f, self.precedence())?;
            }
            Neg(a) => {
                f.write_str("-")?;
                a.fmt_prec(f, self.precedence() + 1)?;
            }
            Function(name, a) => {
                f.write_str(name)?;
                f.write_str("(")?;
                a.fmt_prec(f, 0)?;
                f.write_str(")")?;
            }
        }
        if parenthesize {
            f.write_str(")")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eval() {
        let e = parse_expression("2+3*x^2").unwrap();
        assert!((evaluate(&e, "x", 2.).unwrap() - 14.).abs() < 1e-10)
    }
    #[test]
    fn diff() {
        let e = parse_expression("x^3+2*x").unwrap();
        assert!((evaluate(&differentiate(&e, "x"), "x", 2.).unwrap() - 14.).abs() < 1e-10)
    }
    #[test]
    fn quadratic() {
        let s = solve_equation("x^2-5*x+6=0", "x").unwrap();
        assert_eq!(s.roots.len(), 2);
        assert!(s.roots.iter().any(|r| (r.value.re - 2.).abs() < 1e-7));
        assert!(s.roots.iter().any(|r| (r.value.re - 3.).abs() < 1e-7))
    }
}
