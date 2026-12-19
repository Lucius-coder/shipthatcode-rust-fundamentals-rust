use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let first = lines.next().unwrap().unwrap();
    let second = lines.next().unwrap().unwrap();

    // Convert text to i64 after removing extra spaces
    let first: i64 = first.trim().parse().unwrap();
    let second: i64 = second.trim().parse().unwrap();

    // Start the running total at 0
    let mut total = 0;

    total += first;
    println!("{}", total);

    total += second;
    println!("{}", total);
}
