//! Now with concatenation done. lets move on to character replacement in a continous string.
//!
//! Question -> Given a String of 'H's and '.'s. Surround the H's with B's, if possible. If not then simply output NO.
//!
//! Input ->
//! H...H         | Output -> Yes , HB.BH
//! 			  |
//! HH...H        | Output -> No
//!

use std::io::{self};
use std::process::exit;

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();

    if stdin.read_line(&mut input).is_ok() {
        let result = input.trim();
        if result.contains("HH") {
            println!("No");
            exit(0);
        } else {
            let result = result.replace(".H.", "BHB");
            let result = result.replace("H.", "HB");
            let result = result.replace(".H", "BH");
            println!("Yes, {}", result);
        }
    }
}
