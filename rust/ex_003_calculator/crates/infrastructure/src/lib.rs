use calculator_domain::{CalcError, Op};

pub fn parse_op(s: &str) -> Result<Op, CalcError> {
    match s {
        "+" => Ok(Op::Add),
        "-" => Ok(Op::Sub),
        "*" | "x" | "X" => Ok(Op::Mul),
        "/" => Ok(Op::Div),
        other => Err(CalcError::UnknownOp(other.to_owned())),
    }
}

pub fn parse_number(s: &str) -> Result<f64, CalcError> {
    s.trim()
        .parse::<f64>()
        .map_err(|_| CalcError::InvalidNumber(s.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_op_symbols() {
        assert_eq!(parse_op("+").unwrap(), Op::Add);
        assert_eq!(parse_op("-").unwrap(), Op::Sub);
        assert_eq!(parse_op("*").unwrap(), Op::Mul);
        assert_eq!(parse_op("/").unwrap(), Op::Div);
        assert_eq!(parse_op("x").unwrap(), Op::Mul);
    }

    #[test]
    fn parse_op_unknown() {
        assert_eq!(
            parse_op("%"),
            Err(CalcError::UnknownOp("%".to_owned()))
        );
    }

    #[test]
    fn parse_number_valid() {
        assert_eq!(parse_number("42").unwrap(),   42.0);
        assert_eq!(parse_number("3.14").unwrap(), 3.14);
        assert_eq!(parse_number(" 7 ").unwrap(),  7.0);
    }
}
