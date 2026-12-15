//! Now lets get on with String manipulation.
//! Starting with something easy.
//!
//! Question -> Find if the string is valid. The relation between the count of 2 continous elements of the array is
//! 2x = y.
//! Where x = count of first element and y = count of the seconf element.
//!
//! Input -> zzoooo     | Output -> Yes
//! Input -> zoo        | Output -> No
//!

use std::collections::HashMap;
use std::io::{self, Write};
use std::process::exit;

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    let mut unique_counts: HashMap<&str, usize> = HashMap::new();

    if stdin.read_line(&mut input).is_ok() {
        for i in input.trim().split("").filter(|s| !s.trim().is_empty()) {
            // println!("{i}");
            *unique_counts.entry(i.trim()).or_insert(0) += 1;
            if unique_counts.len() > 2 {
                println!(
                    "Error : {} has more than 2 alphabetical elements.!!!",
                    input.trim()
                );
                exit(0);
            }
        }
        //println!("{:?}", unique_counts["z"]);
        let mut counts: Vec<&usize> = unique_counts.values().collect();
        counts.sort();
        if counts[1].eq(&(counts[0] * 2)) {
            println!("Yes");
        } else {
            println!("No");
        }
        //println!("{:?}", counts);
    }
}
