// Entry point — CLI wiring only.
// Reads arguments, calls infrastructure to load the file,
// calls presentation to format output, writes to stdout.
// No business logic lives here.

use csv_application::column_values;
use csv_infrastructure::read_csv;
use csv_presentation::{format_summary, format_table};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("Usage: csv_reader <file.csv> [column]");
        std::process::exit(1);
    }

    let doc = match read_csv(&args[0]) {
        Ok(d)  => d,
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };

    if args.len() >= 2 {
        // Column mode: print every value in the named column.
        match column_values(&doc, &args[1]) {
            Some(values) => {
                for v in values {
                    println!("{v}");
                }
            }
            None => {
                eprintln!("column not found: {}", args[1]);
                std::process::exit(1);
            }
        }
    } else {
        // Table mode: print the full aligned table then a summary.
        print!("{}", format_table(&doc));
        println!("{}", format_summary(&doc));
    }
}
