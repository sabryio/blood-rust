use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
        }
    }

    pub fn apply(self, a: f64, b: f64) -> Result<f64, CalcError> {
        match self {
            Op::Add => Ok(a + b),
            Op::Sub => Ok(a - b),
            Op::Mul => Ok(a * b),
            Op::Div => {
                if b == 0.0 {
                    Err(CalcError::DivisionByZero)
                } else {
                    Ok(a / b)
                }
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CalcError {
    DivisionByZero,
    UnknownOp(String),
    InvalidNumber(String),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero      => write!(f, "division by zero"),
            CalcError::UnknownOp(s)        => write!(f, "unknown operator: {s:?}"),
            CalcError::InvalidNumber(s)    => write!(f, "invalid number: {s:?}"),
        }
    }
}

impl std::error::Error for CalcError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() { assert_eq!(Op::Add.apply(1.0, 2.0).unwrap(), 3.0); }

    #[test]
    fn sub() { assert_eq!(Op::Sub.apply(10.0, 4.0).unwrap(), 6.0); }

    #[test]
    fn mul() { assert_eq!(Op::Mul.apply(3.0, 4.0).unwrap(), 12.0); }

    #[test]
    fn div() { assert_eq!(Op::Div.apply(10.0, 4.0).unwrap(), 2.5); }

    #[test]
    fn div_by_zero() {
        assert_eq!(Op::Div.apply(1.0, 0.0), Err(CalcError::DivisionByZero));
    }
}
