use calculator_domain::{CalcError, Op};

#[derive(Debug, Clone, Copy)]
pub struct Calculation {
    pub a:      f64,
    pub op:     Op,
    pub b:      f64,
    pub result: f64,
}

pub fn calculate(a: f64, op: Op, b: f64) -> Result<Calculation, CalcError> {
    let result = op.apply(a, b)?;
    Ok(Calculation { a, op, b, result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_add() {
        let c = calculate(1.0, Op::Add, 2.0).unwrap();
        assert_eq!(c.result, 3.0);
        assert_eq!(c.a, 1.0);
        assert_eq!(c.b, 2.0);
    }

    #[test]
    fn calculate_div() {
        let c = calculate(10.0, Op::Div, 4.0).unwrap();
        assert_eq!(c.result, 2.5);
    }
}
