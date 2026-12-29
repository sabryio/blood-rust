use std::fmt::{self, Write};

use calculator_application::Calculation;

pub fn format_calculation(c: &Calculation) -> String {
    format!(
        "{} {} {} = {}",
        format_number(c.a),
        c.op.symbol(),
        format_number(c.b),
        format_number(c.result),
    )
}

pub fn format_number(n: f64) -> String {
    let rounded = (n * 100.0).round() / 100.0;
    let mut buf = StackBuf::<32>::new();
    write!(buf, "{rounded}").unwrap();
    let s = buf.as_str();
    s.strip_suffix(".0").unwrap_or(s).to_owned()
}

struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> StackBuf<N> {
    fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len]).unwrap()
    }
}

impl<const N: usize> fmt::Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let end = self.len + bytes.len();
        if end > N {
            return Err(fmt::Error);
        }
        self.buf[self.len..end].copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use calculator_application::calculate;
    use calculator_domain::Op;

    #[test]
    fn format_number_whole() {
        assert_eq!(format_number(100.0), "100");
        assert_eq!(format_number(3.14), "3.14");
    }

    #[test]
    fn format_calculation_div() {
        let c = calculate(10.0, Op::Div, 4.0).unwrap();
        assert_eq!(format_calculation(&c), "10 / 4 = 2.5");
    }
}
