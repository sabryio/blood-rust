use calculator_application::calculate;
use calculator_infrastructure::{parse_number, parse_op};
use calculator_presentation::format_calculation;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        eprintln!("Usage: calculator <number> <op> <number>");
        eprintln!("Ops: + - * /");
        eprintln!("Example: calculator 10 / 3");
        std::process::exit(1);
    }
    let a = match parse_number(&args[0]) {
        Ok(n)  => n,
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };
    let op = match parse_op(&args[1]) {
        Ok(o)  => o,
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };
    let b = match parse_number(&args[2]) {
        Ok(n)  => n,
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };
    let calc = match calculate(a, op, b) {
        Ok(c)  => c,
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };
    println!("{}", format_calculation(&calc));
}
