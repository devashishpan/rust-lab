// In this one we will to a case swap. As you know there are 2 cases in alphbet, and sometmes programs are case sensitive.
// I.e they treat lower case characters and uppercase character as distint items.
//
// Question -> Sawp the cases of a given string and print it.
// Example ->
//
// Input -> AdGhy
// Output -> aDgHY

use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let s: Vec<&str> = input.trim().split("").collect();
        let strs: String = s
            .into_iter()
            .map(|st| {
                st.chars()
                    .map(|c| {
                        if c.is_uppercase() {
                            c.to_lowercase().to_string()
                        } else if c.is_lowercase() {
                            c.to_uppercase().to_string()
                        } else {
                            c.to_string()
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<String>>()
            .join("");
        println!("{strs}");
    }
}
