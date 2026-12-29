fn greet() -> &'static str {
    "Hello, Rustaceans! 🩸\n"
}

fn main() {
    print!("{}", greet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(greet(), "Hello, Rustaceans! 🩸\n");
    }
}
