use std::io::{self, Write};

pub fn print_result(result: &str) {
    print!("{}", result);
    let _ = io::stdout().flush();
}

pub fn print_resultln(result: &str) {
    println!("{}", result);
}

pub fn print_results(results: &[String]) {
    for result in results {
        println!("{}", result);
    }
}
