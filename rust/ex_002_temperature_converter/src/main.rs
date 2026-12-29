#![cfg_attr(test, feature(test))]

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unit::Celsius => write!(f, "°C"),
            Unit::Fahrenheit => write!(f, "°F"),
            Unit::Kelvin => write!(f, "K"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Temperature {
    pub value: f64,
    pub unit: Unit,
}

impl Temperature {
    pub fn convert(self, to: Unit) -> Temperature {
        if self.unit == to {
            return self;
        }
        let celsius = match self.unit {
            Unit::Celsius => self.value,
            Unit::Fahrenheit => (self.value - 32.0) * 5.0 / 9.0,
            Unit::Kelvin => self.value - 273.15,
        };
        let converted = match to {
            Unit::Celsius => celsius,
            Unit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
            Unit::Kelvin => celsius + 273.15,
        };
        Temperature {
            value: converted,
            unit: to,
        }
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        let rounded = (self.value * 100.0).round() / 100.0;
        let mut buf = StackBuf::<32>::new();
        write!(buf, "{rounded}").unwrap();
        let s = buf.as_str();
        let display = s.strip_suffix(".0").unwrap_or(s);
        write!(f, "{display}{}", self.unit)
    }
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

#[derive(Debug)]
pub enum ParseError {
    UnknownUnit(String),
    MissingUnit,
    InvalidValue(std::num::ParseFloatError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnknownUnit(s) => write!(f, "unknown unit: {s:?}"),
            ParseError::MissingUnit => write!(f, "input too short, expected <value><unit>"),
            ParseError::InvalidValue(e) => write!(f, "invalid numeric value: {e}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<std::num::ParseFloatError> for ParseError {
    fn from(e: std::num::ParseFloatError) -> Self {
        ParseError::InvalidValue(e)
    }
}

pub fn parse_unit(s: &str) -> Result<Unit, ParseError> {
    match s {
        "C" | "c" | "celsius" => Ok(Unit::Celsius),
        "F" | "f" | "fahrenheit" => Ok(Unit::Fahrenheit),
        "K" | "k" | "kelvin" => Ok(Unit::Kelvin),
        other => Err(ParseError::UnknownUnit(other.to_owned())),
    }
}

pub fn parse_temperature(s: &str) -> Result<Temperature, ParseError> {
    if s.len() < 2 {
        return Err(ParseError::MissingUnit);
    }
    let (value_str, unit_char) = s.split_at(s.len() - 1);
    let value = value_str.trim().parse::<f64>()?;
    let unit = parse_unit(unit_char)?;
    Ok(Temperature { value, unit })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("Usage: temperature_converter <value><unit> <target_unit>");
        eprintln!("Example: temperature_converter 100C F");
        std::process::exit(1);
    }
    let from = match parse_temperature(&args[0]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let to = match parse_unit(&args[1]) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let result = from.convert(to);
    println!("{from} = {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_to_fahrenheit() {
        let t = Temperature {
            value: 100.0,
            unit: Unit::Celsius,
        };
        let result = t.convert(Unit::Fahrenheit);
        assert_eq!(result.value, 212.0);
        assert_eq!(result.unit, Unit::Fahrenheit);
    }

    #[test]
    fn fahrenheit_to_celsius() {
        let t = Temperature {
            value: 32.0,
            unit: Unit::Fahrenheit,
        };
        let result = t.convert(Unit::Celsius);
        assert_eq!(result.value, 0.0);
        assert_eq!(result.unit, Unit::Celsius);
    }

    #[test]
    fn celsius_to_kelvin() {
        let t = Temperature {
            value: 0.0,
            unit: Unit::Celsius,
        };
        let result = t.convert(Unit::Kelvin);
        assert_eq!(result.value, 273.15);
        assert_eq!(result.unit, Unit::Kelvin);
    }

    #[test]
    fn kelvin_to_fahrenheit() {
        let t = Temperature {
            value: 373.15,
            unit: Unit::Kelvin,
        };
        let result = t.convert(Unit::Fahrenheit);
        assert_eq!((result.value * 100.0).round(), 21200.0);
        assert_eq!(result.unit, Unit::Fahrenheit);
    }

    #[test]
    fn same_unit_is_identity() {
        let t = Temperature {
            value: 42.0,
            unit: Unit::Celsius,
        };
        let r = t.convert(Unit::Celsius);
        assert_eq!(r.value, 42.0);
    }

    #[test]
    fn parse_temperature_celsius() {
        let t = parse_temperature("100C").unwrap();
        assert_eq!(t.value, 100.0);
        assert_eq!(t.unit, Unit::Celsius);
    }

    #[test]
    fn parse_unit_variants() {
        assert_eq!(parse_unit("C").unwrap(), Unit::Celsius);
        assert_eq!(parse_unit("f").unwrap(), Unit::Fahrenheit);
        assert_eq!(parse_unit("kelvin").unwrap(), Unit::Kelvin);
    }

    #[test]
    fn format_temperature_whole() {
        let t = Temperature {
            value: 100.0,
            unit: Unit::Celsius,
        };
        assert_eq!(t.to_string(), "100°C");
    }
}

#[cfg(test)]
mod benches {
    extern crate test;
    use super::*;
    use test::Bencher;

    #[bench]
    fn bench_convert_chain(b: &mut Bencher) {
        b.iter(|| {
            let t = Temperature {
                value: 100.0,
                unit: Unit::Celsius,
            };
            let f = t.convert(Unit::Fahrenheit);
            let k = f.convert(Unit::Kelvin);
            let c = k.convert(Unit::Celsius);
            test::black_box(c.value as u64)
        });
    }

    #[bench]
    fn bench_parse_temperature(b: &mut Bencher) {
        b.iter(|| {
            let t = parse_temperature("100C").unwrap();
            test::black_box(t.value as u64)
        });
    }

    #[bench]
    fn bench_format_temperature(b: &mut Bencher) {
        let t = Temperature {
            value: 36.6,
            unit: Unit::Celsius,
        };
        b.iter(|| test::black_box(t.to_string().len()));
    }
}
