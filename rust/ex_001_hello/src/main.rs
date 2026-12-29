#![cfg_attr(test, feature(test))]

fn greet() -> &'static str {
    "Hello, Bloodlings! 🩸\n"
}

fn main() {
    print!("{}", greet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(greet(), "Hello, Bloodlings! 🩸\n");
    }
}

#[cfg(test)]
mod benches {
    extern crate test;
    use super::*;
    use test::Bencher;

    #[bench]
    fn bench_greet(b: &mut Bencher) {
        b.iter(|| test::black_box(greet().len()));
    }
}
